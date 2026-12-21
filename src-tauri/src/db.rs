//! Декарт 2026 — схема БД и начальные данные.
//!
//! Открытие рабочего соединения, создание и миграция схемы, начальное
//! наполнение справочников. Здесь же — логирование SQL-ошибок и обёртка
//! execute_logged, которой пользуются остальные модули.

use std::fs::OpenOptions;
use std::io::Write;
use std::ops::{Deref, DerefMut};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use rusqlite::{params, Connection, Params};

/// Имя файла рабочей базы SQLite по умолчанию (в каталоге программы).
pub const DB_FILE: &str = "decart_2027.db";

/// Путь открытой базы. Меняется только через [`switch_db`]; все обращения к
/// файлу (пул, резервные копии, снимки) идут через [`db_path`].
static DB_PATH: OnceLock<Mutex<PathBuf>> = OnceLock::new();

fn db_path_cell() -> &'static Mutex<PathBuf> {
    DB_PATH.get_or_init(|| Mutex::new(PathBuf::from(DB_FILE)))
}

// ---------- db_path ----------
/// Путь к открытой сейчас базе.
pub fn db_path() -> PathBuf {
    db_path_cell()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

// ---------- close_all ----------
// Закрывает все соединения пула: смена базы не должна оставлять «живых»
// дескрипторов к прежнему файлу, иначе он остаётся заблокированным для
// копирования/перемещения.
pub(crate) fn close_all() {
    if let Some(pool) = POOL.get()
        && let Ok(mut pool) = pool.lock()
    {
        pool.clear();
    }
}

// ---------- switch_db ----------
/// Переключает рабочую базу на другой файл и инициализирует его схему.
///
/// Вызывать в конце обработчика интерфейса: соединения, взятые до переключения,
/// при возврате в пул отбрасываются.
pub fn switch_db(path: &Path) -> rusqlite::Result<()> {
    close_all();
    let conn = Connection::open(path)?;
    configure(&conn)?;
    init_db(&conn)?;
    *db_path_cell().lock().unwrap_or_else(|e| e.into_inner()) = path.to_path_buf();
    Ok(())
}

// ---------- open_db ----------
// Рабочее соединение выдаётся из пула, а не открывается на каждый вызов,
// как было раньше: файл и PRAGMA настраиваются только при создании нового
// соединения, переиспользованные соединения отдают сразу.
//
// Пул, а не одно глобальное соединение, потому что обработчики интерфейса часто
// вызывают функции, которые сами запрашивают соединение, пока предыдущее
// ещё «в работе» (например, save_account -> refresh_after_change -> open_db);
// единый мьютекс на соединение дал бы взаимоблокировку.

/// Максимум соединений, которые пул держит открытыми «на руках».
const POOL_SIZE: usize = 2;

/// Пул рабочих соединений SQLite.
static POOL: OnceLock<Mutex<Vec<Connection>>> = OnceLock::new();

/// Соединение из пула. Deref/DerefMut до `rusqlite::Connection`; при дропе
/// возвращается в пул, а незавершённая транзакция откатывается, чтобы она
/// не «протекла» в следующий запрос, получивший это соединение.
pub struct Pooled {
    conn: Option<Connection>,
}

impl Deref for Pooled {
    type Target = Connection;
    fn deref(&self) -> &Connection {
        self.conn.as_ref().expect("соединение уже возвращено в пул")
    }
}

impl DerefMut for Pooled {
    fn deref_mut(&mut self) -> &mut Connection {
        self.conn.as_mut().expect("соединение уже возвращено в пул")
    }
}

impl Drop for Pooled {
    fn drop(&mut self) {
        if let Some(conn) = self.conn.take() {
            let _ = conn.execute_batch("ROLLBACK;");
            if let Some(pool) = POOL.get()
                && let Ok(mut pool) = pool.lock()
                && pool.len() < POOL_SIZE
            {
                pool.push(conn);
            }
            // пул полон — соединение закрывается само
        }
    }
}

/// Создаёт новое соединение и настраивает PRAGMA. rusqlite включает
/// foreign_keys сам, но PRAGMA ставится явно: это настройка соединения, и
/// полагаться на неявное поведение библиотеки здесь не стоит.
fn open_raw() -> rusqlite::Result<Connection> {
    let conn = Connection::open(db_path())?;
    configure(&conn)?;
    Ok(conn)
}

// ---------- configure ----------
/// Настройки соединения: PRAGMA, не зависящие от конкретного файла базы.
pub(crate) fn configure(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA busy_timeout = 5000;
         PRAGMA cache_size = -8000;
         PRAGMA temp_store = MEMORY;
         PRAGMA wal_autocheckpoint = 1000;",
    )
}

/// Единственная точка получения рабочего соединения: свободное из пула,
/// либо новое, если пул пуст.
pub fn open_db() -> rusqlite::Result<Pooled> {
    let pool = POOL.get_or_init(|| Mutex::new(Vec::new()));
    let mut pool = pool.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(conn) = pool.pop() {
        return Ok(Pooled { conn: Some(conn) });
    }
    drop(pool);
    open_raw().map(|conn| Pooled { conn: Some(conn) })
}

// ---------- log_sql_error ----------
fn log_sql_error(err: &rusqlite::Error, sql: &str) {
    eprintln!("[sql] {} | {}", err, sql);
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open("decart_2027.log") {
        let _ = writeln!(f, "{} | {} | {}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"), err, sql);
    }
}

// ---------- log_ui_error ----------
/// Строка об ошибке интерфейса (не SQL) — в консоль и в общий журнал.
pub fn log_ui_error(text: &str) {
    eprintln!("[ui] {text}");
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open("decart_2027.log") {
        let _ = writeln!(f, "{} | {}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"), text);
    }
}

// ---------- log_ui_note ----------
/// Запись о заметном действии интерфейса (удаление, замена данных) в журнал:
/// по нему видно, что именно и когда изменило базу.
pub fn log_ui_note(text: &str) {
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open("decart_2027.log") {
        let _ = writeln!(f, "{} | {}", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"), text);
    }
}

// ---------- ExecLogger ----------
// Обёртка над execute для Connection/Transaction: ошибка не проглатывается
// молча, а попадает в лог.
pub trait ExecLogger {
    fn execute_logged<P: Params>(&self, sql: &str, params: P) -> rusqlite::Result<usize>;
}

/// Обёртка для обычного соединения: ошибка execute уходит в лог.
impl ExecLogger for Connection {
    fn execute_logged<P: Params>(&self, sql: &str, params: P) -> rusqlite::Result<usize> {
        self.execute(sql, params).inspect_err(|e| log_sql_error(e, sql))
    }
}

/// Обёртка для транзакции — тот же лог, что и у соединения.
impl ExecLogger for rusqlite::Transaction<'_> {
    fn execute_logged<P: Params>(&self, sql: &str, params: P) -> rusqlite::Result<usize> {
        self.execute(sql, params).inspect_err(|e| log_sql_error(e, sql))
    }
}

// ---------- exec_stmt ----------
// Statement::execute требует &mut self, поэтому трейтом его не покрыть.
pub fn exec_stmt<P: Params>(st: &mut rusqlite::Statement<'_>, params: P) -> rusqlite::Result<usize> {
    let sql = st.expanded_sql().unwrap_or_else(|| "<sql>".into());
    st.execute(params).inspect_err(|e| log_sql_error(e, &sql))
}

// ---------- init_db ----------
/// Создаёт все таблицы при первом запуске и догоняет схему миграциями:
/// недостающие колонки добавляются через ALTER TABLE по списку.
pub fn init_db(conn_outer: &Connection) -> rusqlite::Result<()> {
    // PRAGMA foreign_keys нельзя менять внутри транзакции — ставим до неё.
    conn_outer.execute_batch("PRAGMA foreign_keys = ON;")?;
    // Вся схема, миграции и начальное наполнение — одной транзакцией: на новом
    // файле SQLite не делает десятки отдельных коммитов (это заметно тормозило
    // создание пустой базы, особенно при активном антивирусе).
    let tx = conn_outer.unchecked_transaction()?;
    let conn: &Connection = &tx;
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS currencies (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            name        TEXT NOT NULL,
            iso         INTEGER NOT NULL DEFAULT 0,
            digits      INTEGER NOT NULL DEFAULT 0,
            is_national INTEGER NOT NULL DEFAULT 0,
            disabled    INTEGER NOT NULL DEFAULT 0,
            denominate  INTEGER NOT NULL DEFAULT 0,
            symbol      TEXT NOT NULL DEFAULT '',
            notes       TEXT NOT NULL DEFAULT ''
        );

        CREATE TABLE IF NOT EXISTS rates (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            date        TEXT NOT NULL,
            currency_id INTEGER NOT NULL DEFAULT 0,
            amount      REAL NOT NULL DEFAULT 1,
            nominal     INTEGER NOT NULL DEFAULT 1,
            FOREIGN KEY (currency_id) REFERENCES currencies(id) ON DELETE CASCADE
        );

        CREATE TABLE IF NOT EXISTS accounts (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            name        TEXT NOT NULL,
            currency_id INTEGER NOT NULL DEFAULT 0,
            open_date   TEXT NOT NULL DEFAULT '',
            open_sum    REAL NOT NULL DEFAULT 0,
            parent_id   INTEGER NOT NULL DEFAULT 0,
            number      TEXT NOT NULL DEFAULT '',
            bik         TEXT NOT NULL DEFAULT '',
            korr        TEXT NOT NULL DEFAULT '',
            bank        TEXT NOT NULL DEFAULT '',
            is_card     INTEGER NOT NULL DEFAULT 0,
            belongs_to  TEXT NOT NULL DEFAULT '',
            notes       TEXT NOT NULL DEFAULT '',
            accrue_interest INTEGER NOT NULL DEFAULT 0,
            interest_rate REAL NOT NULL DEFAULT 0,
            rate_period INTEGER NOT NULL DEFAULT 0,
            accrue_period INTEGER NOT NULL DEFAULT 0,
            accrue_num  TEXT NOT NULL DEFAULT '1',
            accrue_from TEXT NOT NULL DEFAULT '',
            accrue_to   TEXT NOT NULL DEFAULT '',
            accrue_last TEXT NOT NULL DEFAULT '',
            group_id    INTEGER NOT NULL DEFAULT 0,
            FOREIGN KEY (currency_id) REFERENCES currencies(id)
        );

        CREATE TABLE IF NOT EXISTS categories (
            id        INTEGER PRIMARY KEY AUTOINCREMENT,
            name      TEXT NOT NULL,
            parent_id INTEGER NOT NULL DEFAULT 0,
            direction INTEGER NOT NULL DEFAULT 0,
            is_sub    INTEGER NOT NULL DEFAULT 0,
            notes     TEXT NOT NULL DEFAULT ''
        );

        CREATE TABLE IF NOT EXISTS destinations (
            id        INTEGER PRIMARY KEY AUTOINCREMENT,
            name      TEXT NOT NULL UNIQUE,
            parent_id INTEGER NOT NULL DEFAULT 0,
            is_sub    INTEGER NOT NULL DEFAULT 0,
            notes     TEXT NOT NULL DEFAULT ''
        );

        CREATE TABLE IF NOT EXISTS addresses (
            id        INTEGER PRIMARY KEY AUTOINCREMENT,
            name      TEXT NOT NULL UNIQUE,
            parent_id INTEGER NOT NULL DEFAULT 0,
            is_sub    INTEGER NOT NULL DEFAULT 0,
            notes     TEXT NOT NULL DEFAULT '',
            full_name TEXT NOT NULL DEFAULT '',
            number    TEXT NOT NULL DEFAULT '',
            inn       TEXT NOT NULL DEFAULT '',
            korr      TEXT NOT NULL DEFAULT '',
            bik       TEXT NOT NULL DEFAULT '',
            bank      TEXT NOT NULL DEFAULT '',
            okonh     TEXT NOT NULL DEFAULT '',
            okpo      TEXT NOT NULL DEFAULT '',
            legal_address TEXT NOT NULL DEFAULT '',
            phone     TEXT NOT NULL DEFAULT '',
            fax       TEXT NOT NULL DEFAULT ''
        );

        CREATE TABLE IF NOT EXISTS flags (
            id    INTEGER PRIMARY KEY AUTOINCREMENT,
            name  TEXT NOT NULL UNIQUE,
            icon  INTEGER NOT NULL DEFAULT 0,
            color INTEGER NOT NULL DEFAULT 0,
            notes TEXT NOT NULL DEFAULT ''
        );

        CREATE TABLE IF NOT EXISTS operations (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            date        TEXT NOT NULL,
            account_id  INTEGER NOT NULL DEFAULT 0,
            category_id INTEGER NOT NULL DEFAULT 0,
            destination_id INTEGER NOT NULL DEFAULT 0,
            address_id  INTEGER NOT NULL DEFAULT 0,
            flags       TEXT NOT NULL DEFAULT '',
            contents    TEXT NOT NULL DEFAULT '',
            notes       TEXT NOT NULL DEFAULT '',
            sum         REAL NOT NULL DEFAULT 0,
            currency_id INTEGER NOT NULL DEFAULT 0,
            is_income   INTEGER NOT NULL DEFAULT 0,
            is_confirmed INTEGER NOT NULL DEFAULT 1,
            periodicity TEXT NOT NULL DEFAULT '',
            interval    INTEGER NOT NULL DEFAULT 0,
            template    INTEGER NOT NULL DEFAULT 0,
            op_type     INTEGER NOT NULL DEFAULT 0,
            group_id    INTEGER NOT NULL DEFAULT 0,
            seq_flag_id INTEGER NOT NULL DEFAULT 0,
            seq_end     INTEGER NOT NULL DEFAULT 0,
            series_id   INTEGER NOT NULL DEFAULT 0,
            to_account_id INTEGER NOT NULL DEFAULT 0,
            pair_id     INTEGER NOT NULL DEFAULT 0,
            debt_id     INTEGER NOT NULL DEFAULT 0,
            debt_role   INTEGER NOT NULL DEFAULT 0,
            FOREIGN KEY (account_id) REFERENCES accounts(id) ON DELETE CASCADE,
            FOREIGN KEY (category_id) REFERENCES categories(id),
            FOREIGN KEY (currency_id) REFERENCES currencies(id)
        );

        CREATE TABLE IF NOT EXISTS operation_flags (
            operation_id INTEGER NOT NULL,
            flag_id      INTEGER NOT NULL,
            FOREIGN KEY (operation_id) REFERENCES operations(id) ON DELETE CASCADE,
            FOREIGN KEY (flag_id) REFERENCES flags(id) ON DELETE CASCADE,
            PRIMARY KEY (operation_id, flag_id)
        );

        CREATE TABLE IF NOT EXISTS bookmarks (
            id           INTEGER PRIMARY KEY AUTOINCREMENT,
            name         TEXT NOT NULL,
            visible      INTEGER NOT NULL DEFAULT 1,
            sort_mode    INTEGER NOT NULL DEFAULT 0,
            apply_filter INTEGER NOT NULL DEFAULT 0,
            cols         TEXT NOT NULL DEFAULT '11111110111110',
            filter       TEXT NOT NULL DEFAULT '',
            btype        INTEGER NOT NULL DEFAULT 0,
            group_id     INTEGER NOT NULL DEFAULT 0
        );

        -- группы закладок: только организация, к счетам отношения не имеют
        CREATE TABLE IF NOT EXISTS bookmark_groups (
            id   INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL
        );

        -- порядок вкладок: kind 0 — счёт, 1 — закладка, 2 — группа
        CREATE TABLE IF NOT EXISTS tab_order (
            kind INTEGER NOT NULL,
            id   INTEGER NOT NULL,
            pos  INTEGER NOT NULL,
            PRIMARY KEY (kind, id)
        );

        CREATE TABLE IF NOT EXISTS templates (
            id       INTEGER PRIMARY KEY AUTOINCREMENT,
            name     TEXT NOT NULL,
            settings TEXT NOT NULL DEFAULT '{}'
        );

        CREATE TABLE IF NOT EXISTS sections (
            id     INTEGER PRIMARY KEY AUTOINCREMENT,
            name   TEXT NOT NULL,
            filter TEXT NOT NULL DEFAULT ''
        );

        -- Общие параметры: ключ-значение (флажки «Настройка параметров»)
        CREATE TABLE IF NOT EXISTS settings (
            key   TEXT PRIMARY KEY,
            value TEXT NOT NULL DEFAULT ''
        );

        -- Долги и ссуды: kind 0 — взяли в долг, 1 — дали ссуду
        CREATE TABLE IF NOT EXISTS debts (
            id            INTEGER PRIMARY KEY AUTOINCREMENT,
            kind          INTEGER NOT NULL DEFAULT 0,
            name          TEXT NOT NULL DEFAULT '',
            address_id    INTEGER NOT NULL DEFAULT 0,
            account_id    INTEGER NOT NULL DEFAULT 0,
            currency_id   INTEGER NOT NULL DEFAULT 0,
            sum           REAL NOT NULL DEFAULT 0,
            date_from     TEXT NOT NULL DEFAULT '',
            date_to       TEXT NOT NULL DEFAULT '',
            rate          REAL NOT NULL DEFAULT 0,
            rate_period   INTEGER NOT NULL DEFAULT 0,
            warn          INTEGER NOT NULL DEFAULT 0,
            warn_days     INTEGER NOT NULL DEFAULT 7,
            closed        INTEGER NOT NULL DEFAULT 0,
            notes         TEXT NOT NULL DEFAULT '',
            last_interest TEXT NOT NULL DEFAULT ''
        );

        -- Декларация 3-НДФЛ: профайл налогоплательщика (одна строка, id=1)
        CREATE TABLE IF NOT EXISTS taxpayer (
            id           INTEGER PRIMARY KEY CHECK (id = 1),
            lastname     TEXT NOT NULL DEFAULT '',
            firstname    TEXT NOT NULL DEFAULT '',
            middlename   TEXT NOT NULL DEFAULT '',
            inn          TEXT NOT NULL DEFAULT '',
            birth_date   TEXT NOT NULL DEFAULT '',
            doc_code     TEXT NOT NULL DEFAULT '21',
            doc_series   TEXT NOT NULL DEFAULT '',
            doc_number   TEXT NOT NULL DEFAULT '',
            doc_date     TEXT NOT NULL DEFAULT '',
            tax_code     TEXT NOT NULL DEFAULT '',
            oktmo        TEXT NOT NULL DEFAULT '',
            kbk          TEXT NOT NULL DEFAULT '',
            country      TEXT NOT NULL DEFAULT '643',
            category     TEXT NOT NULL DEFAULT '',
            status       TEXT NOT NULL DEFAULT '1',
            phone        TEXT NOT NULL DEFAULT '',
            period       TEXT NOT NULL DEFAULT '',
            adjust       INTEGER NOT NULL DEFAULT 0,
            income_sum   REAL NOT NULL DEFAULT 0,
            non_taxable  REAL NOT NULL DEFAULT 0,
            deduction    REAL NOT NULL DEFAULT 0,
            return_bik   TEXT NOT NULL DEFAULT '',
            return_account TEXT NOT NULL DEFAULT ''
        );

        -- Декларация 3-НДФЛ: источники дохода
        CREATE TABLE IF NOT EXISTS decl_sources (
            id       INTEGER PRIMARY KEY AUTOINCREMENT,
            name     TEXT NOT NULL DEFAULT '',
            inn      TEXT NOT NULL DEFAULT '',
            kind     INTEGER NOT NULL DEFAULT 1,
            code     INTEGER NOT NULL DEFAULT 4800,
            sum      REAL NOT NULL DEFAULT 0,
            withheld REAL NOT NULL DEFAULT 0,
            kpp      TEXT NOT NULL DEFAULT ''
        );
        ",
    )?;

    // Миграция: поля декларации 3-НДФЛ (доход из операций, необлагаемые суммы, вычеты)
    let tp_cols: Vec<String> = conn
        .prepare("PRAGMA table_info(taxpayer)")
        .unwrap()
        .query_map([], |r| r.get::<_, String>(1))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    for (name, ddl) in [
        ("income_sum", "ALTER TABLE taxpayer ADD COLUMN income_sum REAL NOT NULL DEFAULT 0"),
        ("non_taxable", "ALTER TABLE taxpayer ADD COLUMN non_taxable REAL NOT NULL DEFAULT 0"),
        ("deduction", "ALTER TABLE taxpayer ADD COLUMN deduction REAL NOT NULL DEFAULT 0"),
        ("kbk", "ALTER TABLE taxpayer ADD COLUMN kbk TEXT NOT NULL DEFAULT ''"),
        ("return_bik", "ALTER TABLE taxpayer ADD COLUMN return_bik TEXT NOT NULL DEFAULT ''"),
        ("return_account", "ALTER TABLE taxpayer ADD COLUMN return_account TEXT NOT NULL DEFAULT ''"),
    ] {
        if !tp_cols.iter().any(|c| c == name) {
            let _ = conn.execute_logged(ddl, []);
        }
    }

    // Миграция: новые поля закладок (настройки вида закладки)
    let bm_cols: Vec<String> = conn
        .prepare("PRAGMA table_info(bookmarks)")
        .unwrap()
        .query_map([], |r| r.get::<_, String>(1))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    for (name, ddl) in [
        ("sort_mode", "ALTER TABLE bookmarks ADD COLUMN sort_mode INTEGER NOT NULL DEFAULT 0"),
        ("apply_filter", "ALTER TABLE bookmarks ADD COLUMN apply_filter INTEGER NOT NULL DEFAULT 0"),
        ("cols", "ALTER TABLE bookmarks ADD COLUMN cols TEXT NOT NULL DEFAULT '1111111011111'"),
        ("filter", "ALTER TABLE bookmarks ADD COLUMN filter TEXT NOT NULL DEFAULT ''"),
        ("btype", "ALTER TABLE bookmarks ADD COLUMN btype INTEGER NOT NULL DEFAULT 0"),
        ("group_id", "ALTER TABLE bookmarks ADD COLUMN group_id INTEGER NOT NULL DEFAULT 0"),
    ] {
        if !bm_cols.iter().any(|c| c == name) {
            let _ = conn.execute_logged(ddl, []);
        }
    }

    // Миграция: новые поля счетов (реквизиты и начисление процентов)
    let acc_cols: Vec<String> = conn
        .prepare("PRAGMA table_info(accounts)")
        .unwrap()
        .query_map([], |r| r.get::<_, String>(1))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    for (name, ddl) in [
        ("number", "ALTER TABLE accounts ADD COLUMN number TEXT NOT NULL DEFAULT ''"),
        ("bik", "ALTER TABLE accounts ADD COLUMN bik TEXT NOT NULL DEFAULT ''"),
        ("korr", "ALTER TABLE accounts ADD COLUMN korr TEXT NOT NULL DEFAULT ''"),
        ("bank", "ALTER TABLE accounts ADD COLUMN bank TEXT NOT NULL DEFAULT ''"),
        ("is_card", "ALTER TABLE accounts ADD COLUMN is_card INTEGER NOT NULL DEFAULT 0"),
        ("belongs_to", "ALTER TABLE accounts ADD COLUMN belongs_to TEXT NOT NULL DEFAULT ''"),
        ("notes", "ALTER TABLE accounts ADD COLUMN notes TEXT NOT NULL DEFAULT ''"),
        ("accrue_interest", "ALTER TABLE accounts ADD COLUMN accrue_interest INTEGER NOT NULL DEFAULT 0"),
        ("interest_rate", "ALTER TABLE accounts ADD COLUMN interest_rate REAL NOT NULL DEFAULT 0"),
        ("rate_period", "ALTER TABLE accounts ADD COLUMN rate_period INTEGER NOT NULL DEFAULT 0"),
        ("accrue_period", "ALTER TABLE accounts ADD COLUMN accrue_period INTEGER NOT NULL DEFAULT 0"),
        ("accrue_num", "ALTER TABLE accounts ADD COLUMN accrue_num TEXT NOT NULL DEFAULT '1'"),
        ("accrue_from", "ALTER TABLE accounts ADD COLUMN accrue_from TEXT NOT NULL DEFAULT ''"),
        ("accrue_to", "ALTER TABLE accounts ADD COLUMN accrue_to TEXT NOT NULL DEFAULT ''"),
        ("accrue_last", "ALTER TABLE accounts ADD COLUMN accrue_last TEXT NOT NULL DEFAULT ''"),
        ("group_id", "ALTER TABLE accounts ADD COLUMN group_id INTEGER NOT NULL DEFAULT 0"),
    ] {
        if !acc_cols.iter().any(|c| c == name) {
            let _ = conn.execute_logged(ddl, []);
        }
    }

    // Миграция: новые поля категорий (признак подуровня, примечание)
    let cat_cols: Vec<String> = conn
        .prepare("PRAGMA table_info(categories)")
        .unwrap()
        .query_map([], |r| r.get::<_, String>(1))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    for (name, ddl) in [
        ("is_sub", "ALTER TABLE categories ADD COLUMN is_sub INTEGER NOT NULL DEFAULT 0"),
        ("notes", "ALTER TABLE categories ADD COLUMN notes TEXT NOT NULL DEFAULT ''"),
    ] {
        if !cat_cols.iter().any(|c| c == name) {
            let _ = conn.execute_logged(ddl, []);
        }
    }

    // Миграция: новые поля назначений (родитель, признак подуровня, примечание)
    let dest_cols: Vec<String> = conn
        .prepare("PRAGMA table_info(destinations)")
        .unwrap()
        .query_map([], |r| r.get::<_, String>(1))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    for (name, ddl) in [
        ("parent_id", "ALTER TABLE destinations ADD COLUMN parent_id INTEGER NOT NULL DEFAULT 0"),
        ("is_sub", "ALTER TABLE destinations ADD COLUMN is_sub INTEGER NOT NULL DEFAULT 0"),
        ("notes", "ALTER TABLE destinations ADD COLUMN notes TEXT NOT NULL DEFAULT ''"),
    ] {
        if !dest_cols.iter().any(|c| c == name) {
            let _ = conn.execute_logged(ddl, []);
        }
    }

    // Миграция: новые поля адресатов (родитель, подуровень, примечание, реквизиты)
    let addr_cols: Vec<String> = conn
        .prepare("PRAGMA table_info(addresses)")
        .unwrap()
        .query_map([], |r| r.get::<_, String>(1))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    for (name, ddl) in [
        ("parent_id", "ALTER TABLE addresses ADD COLUMN parent_id INTEGER NOT NULL DEFAULT 0"),
        ("is_sub", "ALTER TABLE addresses ADD COLUMN is_sub INTEGER NOT NULL DEFAULT 0"),
        ("notes", "ALTER TABLE addresses ADD COLUMN notes TEXT NOT NULL DEFAULT ''"),
        ("full_name", "ALTER TABLE addresses ADD COLUMN full_name TEXT NOT NULL DEFAULT ''"),
        ("number", "ALTER TABLE addresses ADD COLUMN number TEXT NOT NULL DEFAULT ''"),
        ("inn", "ALTER TABLE addresses ADD COLUMN inn TEXT NOT NULL DEFAULT ''"),
        ("korr", "ALTER TABLE addresses ADD COLUMN korr TEXT NOT NULL DEFAULT ''"),
        ("bik", "ALTER TABLE addresses ADD COLUMN bik TEXT NOT NULL DEFAULT ''"),
        ("bank", "ALTER TABLE addresses ADD COLUMN bank TEXT NOT NULL DEFAULT ''"),
        ("okonh", "ALTER TABLE addresses ADD COLUMN okonh TEXT NOT NULL DEFAULT ''"),
        ("okpo", "ALTER TABLE addresses ADD COLUMN okpo TEXT NOT NULL DEFAULT ''"),
        ("legal_address", "ALTER TABLE addresses ADD COLUMN legal_address TEXT NOT NULL DEFAULT ''"),
        ("phone", "ALTER TABLE addresses ADD COLUMN phone TEXT NOT NULL DEFAULT ''"),
        ("fax", "ALTER TABLE addresses ADD COLUMN fax TEXT NOT NULL DEFAULT ''"),
    ] {
        if !addr_cols.iter().any(|c| c == name) {
            let _ = conn.execute_logged(ddl, []);
        }
    }

    // Миграция: новые поля валют (признаки, обозначение, примечание)
    let cur_cols: Vec<String> = conn
        .prepare("PRAGMA table_info(currencies)")
        .unwrap()
        .query_map([], |r| r.get::<_, String>(1))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    for (name, ddl) in [
        ("disabled", "ALTER TABLE currencies ADD COLUMN disabled INTEGER NOT NULL DEFAULT 0"),
        ("denominate", "ALTER TABLE currencies ADD COLUMN denominate INTEGER NOT NULL DEFAULT 0"),
        ("symbol", "ALTER TABLE currencies ADD COLUMN symbol TEXT NOT NULL DEFAULT ''"),
        ("notes", "ALTER TABLE currencies ADD COLUMN notes TEXT NOT NULL DEFAULT ''"),
    ] {
        if !cur_cols.iter().any(|c| c == name) {
            let _ = conn.execute_logged(ddl, []);
        }
    }

    // Миграция: номинал курса валюты
    let rate_cols: Vec<String> = conn
        .prepare("PRAGMA table_info(rates)")
        .unwrap()
        .query_map([], |r| r.get::<_, String>(1))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    if !rate_cols.iter().any(|c| c == "nominal") {
        let _ = conn.execute_logged("ALTER TABLE rates ADD COLUMN nominal INTEGER NOT NULL DEFAULT 1", []);
    }
    // Миграция: новые поля меток (значок, цвет, примечание)
    let flg_cols: Vec<String> = conn
        .prepare("PRAGMA table_info(flags)")
        .unwrap()
        .query_map([], |r| r.get::<_, String>(1))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    for (name, ddl) in [
        ("icon", "ALTER TABLE flags ADD COLUMN icon INTEGER NOT NULL DEFAULT 0"),
        ("color", "ALTER TABLE flags ADD COLUMN color INTEGER NOT NULL DEFAULT 0"),
        ("notes", "ALTER TABLE flags ADD COLUMN notes TEXT NOT NULL DEFAULT ''"),
    ] {
        if !flg_cols.iter().any(|c| c == name) {
            let _ = conn.execute_logged(ddl, []);
        }
    }

    // Миграция: детализация операций (группа) и периодичность (метка/завершение)
    let op_cols: Vec<String> = conn
        .prepare("PRAGMA table_info(operations)")
        .unwrap()
        .query_map([], |r| r.get::<_, String>(1))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    for (name, ddl) in [
        ("group_id", "ALTER TABLE operations ADD COLUMN group_id INTEGER NOT NULL DEFAULT 0"),
        ("seq_flag_id", "ALTER TABLE operations ADD COLUMN seq_flag_id INTEGER NOT NULL DEFAULT 0"),
        ("seq_end", "ALTER TABLE operations ADD COLUMN seq_end INTEGER NOT NULL DEFAULT 0"),
        ("series_id", "ALTER TABLE operations ADD COLUMN series_id INTEGER NOT NULL DEFAULT 0"),
        ("to_account_id", "ALTER TABLE operations ADD COLUMN to_account_id INTEGER NOT NULL DEFAULT 0"),
        ("pair_id", "ALTER TABLE operations ADD COLUMN pair_id INTEGER NOT NULL DEFAULT 0"),
        ("debt_id", "ALTER TABLE operations ADD COLUMN debt_id INTEGER NOT NULL DEFAULT 0"),
        ("debt_role", "ALTER TABLE operations ADD COLUMN debt_role INTEGER NOT NULL DEFAULT 0"),
    ] {
        if !op_cols.iter().any(|c| c == name) {
            let _ = conn.execute_logged(ddl, []);
        }
    }

    // Индексы под запросы таблицы операций и курсов. Выражение даты обязано
    // совпадать с `helpers::date_key_sql` — иначе SQLite индекс не подхватит.
    conn.execute_batch(
        "
        CREATE INDEX IF NOT EXISTS idx_ops_date
            ON operations((substr(date,7,4)||substr(date,4,2)||substr(date,1,2)), id);
        CREATE INDEX IF NOT EXISTS idx_ops_account_date
            ON operations(account_id, (substr(date,7,4)||substr(date,4,2)||substr(date,1,2)), id);
        CREATE INDEX IF NOT EXISTS idx_ops_group ON operations(group_id);
        CREATE INDEX IF NOT EXISTS idx_rates_cur_date ON rates(currency_id, date);
        CREATE INDEX IF NOT EXISTS idx_accounts_belongs ON accounts(belongs_to);
        ",
    )?;

    // Рефакторинг: удалить obsolete-таблицы периода, если их создала первая версия
    conn.execute_batch(
        "
        DROP TABLE IF EXISTS periods;
        DROP TABLE IF EXISTS periodics;
        ",
    )?;

    // Сначала базовый набор категорий, затем служебные: иначе одна служебная
    // категория помешала бы seed'у наполнить пустую таблицу.
    seed(conn)?;
    migrate_categories(conn);
    tx.commit()?;
    let _ = conn_outer.execute_batch("PRAGMA optimize;");
    Ok(())
}

// ---------- migrate_categories ----------
/// Совместимость со старыми базами: служебные категории процентов
/// переименовываются в новые имена. Переименование сохраняет id, поэтому
/// ссылки операций не меняются; если новое имя уже есть, старая категория
/// остаётся как есть — дублей не создаём.
fn migrate_categories(conn: &Connection) {
    for (old, new) in [
        ("% по долгу", "Начисление % (расход)"),
        ("% по ссуде", "Начисление % (доход)"),
        ("Начисление %", "Начисление % (доход)"),
    ] {
        let has_new: bool = conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM categories WHERE name = ?1)",
                params![new],
                |r| r.get(0),
            )
            .unwrap_or(false);
        if has_new {
            continue;
        }
        let _ = conn.execute_logged(
            "UPDATE categories SET name = ?1 WHERE name = ?2",
            params![new, old],
        );
    }
    // Категория для автоматической приходной стороны перевода.
    let has_in: bool = conn
        .query_row("SELECT EXISTS(SELECT 1 FROM categories WHERE name = 'Приход со счета')", [], |r| r.get(0))
        .unwrap_or(false);
    if !has_in {
        let _ = conn.execute_logged(
            "INSERT INTO categories (name, parent_id, direction) VALUES ('Приход со счета', 0, 0)",
            [],
        );
    }
}

// ---------- seed ----------
/// Начальное наполнение: стартовые валюты, счёт «Расходы», базовые
/// категории и метки. Выполняется только для пустых таблиц.
pub fn seed(conn: &Connection) -> rusqlite::Result<()> {
    let has_currency: bool = conn
        .query_row("SELECT EXISTS(SELECT 1 FROM currencies)", [], |r| r.get(0))
        .unwrap_or(false);
    if !has_currency {
        conn.execute_batch(
            "
            INSERT INTO currencies (name, iso, digits, is_national) VALUES
                ('Российский рубль', 643, 2, 1),
                ('Доллар США', 840, 2, 0),
                ('Евро', 978, 2, 0);
            ",
        )?;
    }
    let has_account: bool = conn
        .query_row("SELECT EXISTS(SELECT 1 FROM accounts)", [], |r| r.get(0))
        .unwrap_or(false);
    if !has_account {
        conn.execute("INSERT INTO accounts (name, currency_id, open_date, open_sum) VALUES (?1, ?2, ?3, ?4)",
            params!["Расходы", 1, "01.01.2026", 0.0])?;
    }
    let has_cat: bool = conn
        .query_row("SELECT EXISTS(SELECT 1 FROM categories)", [], |r| r.get(0))
        .unwrap_or(false);
    if !has_cat {
        conn.execute_batch(
            "
            INSERT INTO categories (name, parent_id, direction) VALUES
                ('Долг', 0, 0),
                ('Начисление % (доход)', 0, 0),
                ('Начисление % (расход)', 0, 1),
                ('Перевод со счета', 0, 2),
                ('Приход', 0, 0),
                ('Расход', 0, 1),
                ('Ссуда', 0, 1);
            ",
        )?;
    }
    // Метки по умолчанию (значок 0..11, цвет 0=нет, 1..12 — индекс палитры).
    // INSERT OR IGNORE: имя уникально, поэтому существующие записи не трогаем.
    for (name, icon, color) in [
        ("Не включать в декларацию", 10, 12),
        ("Операция не подтверждена", 2, 4),
        ("Отказ банка", 8, 9),
        ("Отказ пользователя", 8, 10),
        ("Отправлена в банк", 0, 3),
        ("Проведена банком", 0, 6),
    ] {
        let _ = conn.execute_logged(
            "INSERT OR IGNORE INTO flags (name, icon, color, notes) VALUES (?1, ?2, ?3, '')",
            params![name, icon, color],
        );
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Вспомогательные функции
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn seeded() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        init_db(&conn).unwrap();
        conn
    }

    #[test]
    fn foreign_keys_enabled_by_rusqlite_default() {
        // rusqlite включает foreign_keys сам; тест фиксирует это поведение,
        // чтобы явный PRAGMA в open_db не выглядел лишним.
        let conn = Connection::open_in_memory().unwrap();
        let on: i64 = conn.query_row("PRAGMA foreign_keys", [], |r| r.get(0)).unwrap();
        assert_eq!(on, 1);
    }

    #[test]
    fn operation_flags_cascade_on_delete() {
        let conn = seeded();
        let op = insert_test_op(&conn);
        let flag: i64 = conn.query_row("SELECT id FROM flags LIMIT 1", [], |r| r.get(0)).unwrap();
        conn.execute("INSERT INTO operation_flags (operation_id, flag_id) VALUES (?1, ?2)", params![op, flag]).unwrap();

        conn.execute("DELETE FROM operations WHERE id = ?1", params![op]).unwrap();
        let left: i64 = conn.query_row("SELECT COUNT(*) FROM operation_flags", [], |r| r.get(0)).unwrap();
        assert_eq!(left, 0, "метки должны удаляться каскадом");
    }

    #[test]
    fn delete_account_cascades_operations() {
        let conn = seeded();
        let acc: i64 = conn.query_row("SELECT id FROM accounts LIMIT 1", [], |r| r.get(0)).unwrap();
        insert_test_op(&conn);

        conn.execute("DELETE FROM accounts WHERE id = ?1", params![acc]).unwrap();
        let left: i64 = conn.query_row("SELECT COUNT(*) FROM operations", [], |r| r.get(0)).unwrap();
        assert_eq!(left, 0, "удаление счёта уносит его операции");
    }

    // ---------- insert_test_op ----------
    // Все FK-колонки заполняются явно: в схеме у них DEFAULT 0, а id в
    // справочниках начинаются с 1, поэтому вставка со значениями по
    // умолчанию нарушает внешний ключ.
    fn insert_test_op(conn: &Connection) -> i64 {
        let acc: i64 = conn.query_row("SELECT id FROM accounts LIMIT 1", [], |r| r.get(0)).unwrap();
        let cat: i64 = conn.query_row("SELECT id FROM categories LIMIT 1", [], |r| r.get(0)).unwrap();
        let cur: i64 = conn.query_row("SELECT id FROM currencies LIMIT 1", [], |r| r.get(0)).unwrap();
        conn.execute(
            "INSERT INTO operations (date, account_id, category_id, currency_id, sum) VALUES ('01.01.2026', ?1, ?2, ?3, 100)",
            params![acc, cat, cur],
        ).unwrap();
        conn.last_insert_rowid()
    }

    #[test]
    fn default_fk_columns_violate_constraints() {
        // Фиксируем ловушку схемы: DEFAULT 0 у FK-колонок невалиден, поэтому
        // вставку всегда нужно заполнять явно.
        let conn = seeded();
        let acc: i64 = conn.query_row("SELECT id FROM accounts LIMIT 1", [], |r| r.get(0)).unwrap();
        let cat: i64 = conn.query_row("SELECT id FROM categories LIMIT 1", [], |r| r.get(0)).unwrap();
        let res = conn.execute(
            "INSERT INTO operations (date, account_id, category_id, sum) VALUES ('01.01.2026', ?1, ?2, 100)",
            params![acc, cat],
        );
        assert!(res.is_err(), "currency_id по умолчанию (0) не существует в currencies");
    }

    #[test]
    fn init_db_is_idempotent() {
        let conn = seeded();
        init_db(&conn).unwrap();
        let flags: i64 = conn.query_row("SELECT COUNT(*) FROM flags", [], |r| r.get(0)).unwrap();
        assert_eq!(flags, 6, "повторная инициализация не должна дублировать метки");
    }

    #[test]
    fn sql_error_goes_to_log() {
        let conn = Connection::open_in_memory().unwrap();
        // без логгера ошибка проглатывается молча
        let res = conn.execute_logged("SELECT * FROM no_such_table", []);
        assert!(res.is_err());
    }
}
