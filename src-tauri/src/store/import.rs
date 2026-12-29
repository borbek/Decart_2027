//! Слой хранения — импорт данных из «Декарт 98» (форматы `.DXT` и `.DX`):
//! очистка таблиц, служебные записи, массовая вставка справочников и операций.

use std::collections::HashMap;
use rusqlite::{ params, Connection };
use crate::db::ExecLogger;

// ---------- clear_data ----------
/// Чистит всё, что приходит из файла импорта. Порядок — от зависимых таблиц
/// к справочникам, чтобы не нарушать внешние ключи.
pub fn clear_data(conn: &Connection) -> Result<(), String> {
    for sql in [
        "DELETE FROM operation_flags",
        "DELETE FROM operations",
        "DELETE FROM rates",
        "DELETE FROM accounts",
        "DELETE FROM categories",
        "DELETE FROM destinations",
        "DELETE FROM addresses",
        "DELETE FROM flags",
        "DELETE FROM currencies",
    ] {
        conn.execute_logged(sql, []).map_err(|e| e.to_string())?;
    }
    Ok(())
}

// ---------- clear_data_silent ----------
/// Та же очистка без возврата ошибки (импорт `.DX`).
pub fn clear_data_silent(conn: &Connection) {
    for sql in [
        "DELETE FROM operation_flags",
        "DELETE FROM operations",
        "DELETE FROM rates",
        "DELETE FROM accounts",
        "DELETE FROM categories",
        "DELETE FROM destinations",
        "DELETE FROM addresses",
        "DELETE FROM flags",
        "DELETE FROM currencies",
    ] {
        let _ = conn.execute(sql, []);
    }
}

// ---------- count_operations ----------
/// Текущее число операций в базе.
pub fn count_operations(conn: &Connection) -> i64 {
    conn.query_row("SELECT COUNT(*) FROM operations", [], |r| r.get(0)).unwrap_or(0)
}

// ---------- national_currency ----------
/// Национальная валюта (при отсутствии — первая по id, при пустой таблице 0).
pub fn national_currency(conn: &Connection) -> i64 {
    conn.query_row(
        "SELECT id FROM currencies WHERE is_national = 1 ORDER BY id LIMIT 1",
        [],
        |r| r.get(0),
    )
    .or_else(|_| conn.query_row("SELECT id FROM currencies ORDER BY id LIMIT 1", [], |r| r.get(0)))
    .unwrap_or(0)
}

// ---------- first_currency_id ----------
/// id первой валюты (None — валют нет).
pub fn first_currency_id(conn: &Connection) -> Option<i64> {
    conn.query_row("SELECT id FROM currencies ORDER BY id LIMIT 1", [], |r| r.get(0)).ok()
}

// ---------- insert_currency ----------
/// Вставляет валюту; возвращает id.
pub fn insert_currency(conn: &Connection, name: &str, iso: i64, digits: i64, national: bool) -> Result<i64, String> {
    conn.execute_logged(
        "INSERT INTO currencies (name, iso, digits, is_national) VALUES (?1, ?2, ?3, ?4)",
        params![name, iso, digits, national],
    )
    .map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

// ---------- insert_default_rubles ----------
/// Служебные «Рубли» (когда в файле нет валюты); возвращает id.
pub fn insert_default_rubles(conn: &Connection) -> i64 {
    let _ = conn.execute(
        "INSERT INTO currencies (name, iso, digits, is_national) VALUES ('Рубли', 643, 2, 1)",
        [],
    );
    conn.last_insert_rowid()
}

// ---------- mark_national_currency ----------
/// Делает выбранную валюту национальной (единственной с is_national = 1).
pub fn mark_national_currency(conn: &Connection, id: i64) {
    let _ = conn.execute_logged(
        "UPDATE currencies SET is_national = CASE WHEN id = ?1 THEN 1 ELSE 0 END",
        params![id],
    );
}

// ---------- ensure_placeholder_category ----------
/// Служебная категория «(не указана)»: берёт существующую или создаёт.
pub fn ensure_placeholder_category(conn: &Connection) -> i64 {
    if let Ok(id) = conn.query_row(
        "SELECT id FROM categories WHERE name = '(не указана)' LIMIT 1",
        [],
        |r| r.get::<_, i64>(0),
    ) {
        return id;
    }
    let _ = conn.execute_logged(
        "INSERT INTO categories (name, parent_id, direction) VALUES ('(не указана)', 0, 0)",
        [],
    );
    conn.last_insert_rowid()
}

// ---------- insert_placeholder_category ----------
/// Безусловно вставляет служебную категорию «(не указана)»; возвращает id.
pub fn insert_placeholder_category(conn: &Connection) -> i64 {
    let _ = conn.execute(
        "INSERT INTO categories (name, parent_id, direction) VALUES ('(не указана)', 0, 0)",
        [],
    );
    conn.last_insert_rowid()
}

// ---------- ensure_placeholder_account ----------
/// Служебный счёт «(не указан)»; возвращает id.
pub fn ensure_placeholder_account(conn: &Connection, currency_id: i64) -> i64 {
    conn.execute_logged(
        "INSERT INTO accounts (name, currency_id, open_date, open_sum) VALUES ('(не указан)', ?1, '', 0)",
        params![currency_id],
    )
    .ok();
    conn.last_insert_rowid()
}

// ---------- allowed_named_table ----------
// Имя таблицы подставляется в SQL через format! — только известные справочники.
fn allowed_named_table(table: &str) -> Option<&str> {
    match table {
        "destinations" | "addresses" => Some(table),
        _ => None,
    }
}

// ---------- get_or_create_named ----------
/// Возвращает id записи справочника по имени, создавая её при отсутствии.
pub fn get_or_create_named(conn: &Connection, table: &str, name: &str) -> Result<i64, String> {
    let table = allowed_named_table(table).ok_or_else(|| "Неизвестный справочник.".to_string())?;
    let select = format!("SELECT id FROM {table} WHERE name = ?1 LIMIT 1");
    if let Ok(id) = conn.query_row(&select, params![name], |r| r.get::<_, i64>(0)) {
        return Ok(id);
    }
    let insert = format!("INSERT INTO {table} (name) VALUES (?1)");
    conn.execute_logged(&insert, params![name]).map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

// ---------- apply_parents ----------
/// Проставляет parent_id по карте «старый id → новый id».
pub fn apply_parents(
    conn: &Connection,
    table: &str,
    pairs: &[(i64, i64)],
    map: &HashMap<i64, i64>,
) -> Result<(), String> {
    let table = match table {
        "accounts" | "categories" | "destinations" | "addresses" => table,
        _ => return Ok(()),
    };
    let sql = format!("UPDATE {table} SET parent_id = ?1 WHERE id = ?2");
    for (child, old_parent) in pairs {
        if let Some(p) = map.get(old_parent) {
            let _ = conn.execute_logged(&sql, params![p, child]);
        }
    }
    Ok(())
}

// ---------- insert_account_import ----------
/// Счёт из импорта `.DXT`; возвращает id.
pub fn insert_account_import(
    conn: &Connection,
    name: &str,
    currency_id: i64,
    open_date: &str,
    open_sum: f64,
) -> Result<i64, String> {
    conn.execute_logged(
        "INSERT INTO accounts (name, currency_id, open_date, open_sum) VALUES (?1, ?2, ?3, ?4)",
        params![name, currency_id, open_date, open_sum],
    )
    .map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

// ---------- insert_account_dx ----------
/// Счёт из импорта `.DX`; возвращает id.
pub fn insert_account_dx(conn: &Connection, name: &str, currency_id: i64) -> i64 {
    let _ = conn.execute(
        "INSERT INTO accounts (name, currency_id, open_date, open_sum, parent_id) VALUES (?1,?2,'',0,0)",
        params![name, currency_id],
    );
    conn.last_insert_rowid()
}

// ---------- insert_category_import ----------
/// Категория из импорта `.DXT`; возвращает id.
pub fn insert_category_import(conn: &Connection, name: &str, direction: i64) -> Result<i64, String> {
    conn.execute_logged(
        "INSERT INTO categories (name, parent_id, direction) VALUES (?1, 0, ?2)",
        params![name, direction],
    )
    .map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

// ---------- insert_category_simple ----------
/// Категория из импорта `.DX`; возвращает id.
pub fn insert_category_simple(conn: &Connection, name: &str) -> i64 {
    let _ = conn.execute(
        "INSERT INTO categories (name, parent_id, direction) VALUES (?1,0,0)",
        params![name],
    );
    conn.last_insert_rowid()
}

// ---------- insert_named_simple ----------
/// Вставка простого справочника (destinations/addresses/flags) только с именем.
pub fn insert_named_simple(conn: &Connection, table: &str, name: &str) -> i64 {
    let table = match table {
        "destinations" | "addresses" | "flags" => table,
        _ => return 0,
    };
    let sql = format!("INSERT INTO {table} (name) VALUES (?1)");
    let _ = conn.execute(&sql, params![name]);
    conn.last_insert_rowid()
}

// ---------- insert_flag_import ----------
/// Метка из импорта `.DXT` (существующая по имени не дублируется).
pub fn insert_flag_import(conn: &Connection, name: &str, icon: i64, color: i64) -> Result<i64, String> {
    let existing = conn
        .query_row("SELECT id FROM flags WHERE name = ?1", params![name], |r| r.get::<_, i64>(0))
        .ok();
    let new = match existing {
        Some(id) => id,
        None => {
            conn.execute_logged(
                "INSERT INTO flags (name, icon, color, notes) VALUES (?1, ?2, ?3, '')",
                params![name, icon, color],
            )
            .map_err(|e| e.to_string())?;
            conn.last_insert_rowid()
        }
    };
    Ok(new)
}

// ---------- insert_rate_import ----------
/// Курс из импорта `.DXT` (с номиналом).
pub fn insert_rate_import(conn: &Connection, date: &str, currency_id: i64, amount: f64, nominal: i64) -> Result<(), String> {
    conn.execute_logged(
        "INSERT INTO rates (date, currency_id, amount, nominal) VALUES (?1, ?2, ?3, ?4)",
        params![date, currency_id, amount, nominal],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

// ---------- insert_rate_simple ----------
/// Курс из импорта `.DX` (номинал по умолчанию 1).
pub fn insert_rate_simple(conn: &Connection, date: &str, currency_id: i64, amount: f64) {
    let _ = conn.execute(
        "INSERT INTO rates (date, currency_id, amount) VALUES (?1,?2,?3)",
        params![date, currency_id, amount],
    );
}

// ---------- insert_operation_import ----------
/// Операция из импорта `.DXT`; возвращает id.
#[allow(clippy::too_many_arguments)]
pub fn insert_operation_import(
    conn: &Connection,
    date: &str,
    account_id: i64,
    category_id: i64,
    destination_id: i64,
    address_id: i64,
    contents: &str,
    notes: &str,
    sum: f64,
    currency_id: i64,
    is_income: i64,
) -> Result<i64, String> {
    conn.execute_logged(
        "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income, is_confirmed, periodicity, interval, op_type, group_id) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 1, '', 0, 0, 0)",
        params![date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income],
    )
    .map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

// ---------- insert_operation_dx ----------
/// Операция из импорта `.DX`; возвращает id.
#[allow(clippy::too_many_arguments)]
pub fn insert_operation_dx(
    conn: &Connection,
    date: &str,
    account_id: i64,
    category_id: i64,
    destination_id: i64,
    address_id: i64,
    contents: &str,
    notes: &str,
    sum: f64,
    currency_id: i64,
    is_income: bool,
) -> i64 {
    let _ = conn.execute(
        "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income, is_confirmed, periodicity, interval, op_type, group_id) \
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,1,'',0,0,0)",
        params![date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income],
    );
    conn.last_insert_rowid()
}

// ---------- set_group_id ----------
/// Проставляет group_id операции.
pub fn set_group_id(conn: &Connection, group_id: i64, id: i64) {
    let _ = conn.execute_logged(
        "UPDATE operations SET group_id = ?1 WHERE id = ?2",
        params![group_id, id],
    );
}

// ---------- insert_op_flag ----------
/// Вставляет метку операции (дубликаты игнорируются); true — вставлено.
pub fn insert_op_flag(conn: &Connection, op_id: i64, flag_id: i64) -> bool {
    conn.execute_logged(
        "INSERT OR IGNORE INTO operation_flags (operation_id, flag_id) VALUES (?1, ?2)",
        params![op_id, flag_id],
    )
    .is_ok()
}

// ---------- unconfirm_flagged ----------
/// Снимает подтверждение у операций с меткой «Операция не подтверждена».
pub fn unconfirm_flagged(conn: &Connection) -> Result<(), String> {
    conn.execute_logged(
        "UPDATE operations SET is_confirmed = 0 WHERE id IN ( \
             SELECT of.operation_id FROM operation_flags of JOIN flags f ON f.id = of.flag_id \
             WHERE f.name = 'Операция не подтверждена')",
        [],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}
