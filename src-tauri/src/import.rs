//! Импорт данных из «Декарт 98»: родной текстовый экспорт `.DXT`.
//!
//! Формат — cp1251, поток блоков вида
//! `#TABLE_ИМЯ` → строки `   ПОЛЕ = значение` → `#/TABLE_ИМЯ`.
//! Один блок описывает одну запись, поэтому таблица повторяется столько раз,
//! сколько в ней записей; поля с пустым значением в блок не попадают.
//!
//! Импорт заменяет содержимое базы: справочники, курсы и операции очищаются
//! и заполняются данными файла. Закладки, разделы и профиль декларации
//! остаются как есть.

use std::collections::HashMap;
use std::path::Path;

use rusqlite::{params, Connection, Transaction};

use crate::db::{open_db, ExecLogger};
use crate::helpers::{parse_date_rus, parse_f64};
use crate::menus::info_dialog;
use crate::MainWindow;

// ---------- ImportStats ----------
/// Сколько записей каждого вида перенесено; показывается в итоговом окне.
#[derive(Debug, Default)]
pub struct ImportStats {
    pub currencies: usize,
    pub accounts: usize,
    pub categories: usize,
    pub destinations: usize,
    pub addresses: usize,
    pub flags: usize,
    pub rates: usize,
    pub operations: usize,
    pub op_flags: usize,
    pub groups: usize,
    pub skipped_ops: usize,
}

impl ImportStats {
    // ---------- report ----------
    /// Текст отчёта для диалога «Импорт завершён».
    pub fn report(&self, file: &str) -> String {
        let mut s = format!("Файл: {file}\n\n");
        for (label, n) in [
            ("Валюты", self.currencies),
            ("Счета", self.accounts),
            ("Категории", self.categories),
            ("Назначения", self.destinations),
            ("Адресаты", self.addresses),
            ("Метки", self.flags),
            ("Курсы валют", self.rates),
            ("Операции", self.operations),
            ("Метки операций", self.op_flags),
            ("Детализированных групп", self.groups),
        ] {
            s.push_str(&format!("{label}: {n}\n"));
        }
        if self.skipped_ops > 0 {
            s.push_str(&format!("\nПропущено операций без счёта: {}", self.skipped_ops));
        }
        s
    }
}

// ---------- Record ----------
/// Один блок экспорта: имя таблицы и пары «поле — значение».
struct Record {
    table: String,
    fields: Vec<(String, String)>,
}

impl Record {
    fn get(&self, key: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
            .filter(|v| !v.is_empty())
    }

    fn text(&self, key: &str) -> String {
        self.get(key).unwrap_or("").to_string()
    }

    fn num(&self, key: &str) -> f64 {
        parse_f64(self.get(key).unwrap_or("0"))
    }

    fn int(&self, key: &str) -> i64 {
        let Some(v) = self.get(key) else { return 0 };
        v.trim()
            .parse::<i64>()
            .or_else(|_| v.trim().parse::<f64>().map(|f| f as i64))
            .unwrap_or(0)
    }

    fn id(&self) -> i64 {
        self.int("ID")
    }
}

// ---------- parse_records ----------
/// Разбирает текст экспорта на блоки. Строки-разделители и заголовок
/// «Decart 2.0» игнорируются; повтор `ID` внутри блока трактуется как
/// начало следующей записи (на случай слитной выгрузки).
fn parse_records(text: &str) -> Vec<Record> {
    let mut out: Vec<Record> = Vec::new();
    let mut table: Option<String> = None;
    let mut fields: Vec<(String, String)> = Vec::new();

    for raw in text.lines() {
        let line = raw.trim_end_matches('\r');
        if line.trim().is_empty() {
            continue;
        }
        if let Some(name) = line.strip_prefix("#TABLE_") {
            flush_record(&table, &mut fields, &mut out);
            table = Some(name.trim().to_string());
            continue;
        }
        if line.starts_with("#/TABLE_") {
            flush_record(&table, &mut fields, &mut out);
            table = None;
            continue;
        }
        let Some(eq) = line.find('=') else { continue };
        let key = line[..eq].trim();
        if key.is_empty()
            || !key
                .chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
        {
            continue;
        }
        if key == "ID" && fields.iter().any(|(k, _)| k == "ID") {
            flush_record(&table, &mut fields, &mut out);
        }
        fields.push((key.to_string(), line[eq + 1..].trim().to_string()));
    }
    flush_record(&table, &mut fields, &mut out);
    out
}

// ---------- flush_record ----------
/// Закрывает текущий блок, если он относится к известной таблице.
fn flush_record(
    table: &Option<String>,
    fields: &mut Vec<(String, String)>,
    out: &mut Vec<Record>,
) {
    if let Some(t) = table
        && !fields.is_empty()
    {
        out.push(Record {
            table: t.clone(),
            fields: std::mem::take(fields),
        });
    }
    fields.clear();
}

// ---------- clear_data ----------
/// Чистит всё, что приходит из файла. Порядок — от зависимых таблиц к
/// справочникам, чтобы не нарушать внешние ключи.
fn clear_data(tx: &Transaction<'_>) -> Result<(), String> {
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
        tx.execute_logged(sql, []).map_err(|e| e.to_string())?;
    }
    Ok(())
}

// ---------- national_currency ----------
/// Национальная валюта (подставляется, когда у записи валюта не указана).
fn national_currency(tx: &Transaction<'_>) -> i64 {
    tx.query_row(
        "SELECT id FROM currencies WHERE is_national = 1 ORDER BY id LIMIT 1",
        [],
        |r| r.get(0),
    )
    .or_else(|_| {
        tx.query_row("SELECT id FROM currencies ORDER BY id LIMIT 1", [], |r| {
            r.get(0)
        })
    })
    .unwrap_or(0)
}

// ---------- ensure_category ----------
/// Служебная категория «(не указана)»: `operations.category_id` объявлен
/// внешним ключом, поэтому нулевой id недопустим.
fn ensure_category(tx: &Transaction<'_>, cache: &mut Option<i64>) -> i64 {
    if let Some(id) = *cache {
        return id;
    }
    let existing = tx
        .query_row(
            "SELECT id FROM categories WHERE name = '(не указана)' LIMIT 1",
            [],
            |r| r.get::<_, i64>(0),
        )
        .ok();
    let id = match existing {
        Some(id) => id,
        None => {
            tx.execute_logged(
                "INSERT INTO categories (name, parent_id, direction) VALUES ('(не указана)', 0, 0)",
                [],
            )
            .ok();
            tx.last_insert_rowid()
        }
    };
    *cache = Some(id);
    id
}

// ---------- ensure_account ----------
/// Служебный счёт «(не указан)»: операция без счёта не должна ронять импорт.
fn ensure_account(tx: &Transaction<'_>, cache: &mut Option<i64>) -> i64 {
    if let Some(id) = *cache {
        return id;
    }
    let cur = national_currency(tx);
    tx.execute_logged(
        "INSERT INTO accounts (name, currency_id, open_date, open_sum) VALUES ('(не указан)', ?1, '', 0)",
        params![cur],
    )
    .ok();
    let id = tx.last_insert_rowid();
    *cache = Some(id);
    id
}

// ---------- get_or_create_named ----------
/// Возвращает id записи справочника по имени, создавая её при отсутствии.
fn get_or_create_named(tx: &Transaction<'_>, table: &str, name: &str) -> Result<i64, String> {
    let select = format!("SELECT id FROM {table} WHERE name = ?1 LIMIT 1");
    if let Ok(id) = tx.query_row(&select, params![name], |r| r.get::<_, i64>(0)) {
        return Ok(id);
    }
    let insert = format!("INSERT INTO {table} (name) VALUES (?1)");
    tx.execute_logged(&insert, params![name])
        .map_err(|e| e.to_string())?;
    Ok(tx.last_insert_rowid())
}

// ---------- apply_parents ----------
/// Проставляет parent_id по карте «старый id → новый id».
fn apply_parents(
    tx: &Transaction<'_>,
    table: &str,
    pairs: &[(i64, i64)],
    map: &HashMap<i64, i64>,
) -> Result<(), String> {
    let sql = format!("UPDATE {table} SET parent_id = ?1 WHERE id = ?2");
    for (child, old_parent) in pairs {
        if let Some(p) = map.get(old_parent) {
            let _ = tx.execute_logged(&sql, params![p, child]);
        }
    }
    Ok(())
}

// ---------- import_dxt ----------
/// Переносит `.DXT` в текущую базу. Все вставки идут одной транзакцией:
/// при ошибке база остаётся прежней.
pub fn import_dxt(conn: &mut Connection, path: &Path) -> Result<ImportStats, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Не удалось прочитать файл: {e}"))?;
    let (text, _, _) = encoding_rs::WINDOWS_1251.decode(&bytes);
    let records = parse_records(&text);
    if records.is_empty() {
        return Err("В файле не найдено ни одной таблицы экспорта Декарта.".into());
    }

    let mut stats = ImportStats::default();
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    clear_data(&tx)?;

    let mut cur_by_id: HashMap<i64, i64> = HashMap::new();
    let mut cur_by_iso: HashMap<i64, i64> = HashMap::new();

    // ---------- валюты ----------
    for r in records.iter().filter(|r| r.table == "CURRENCIES") {
        let Some(name) = r.get("NAME") else { continue };
        let iso = r.int("CURRENCY_ISO");
        let digits = r.int("CURRENCY_DIGITS");
        let national = i64::from(r.int("CURRENCY_NATIONAL") != 0);
        tx.execute_logged(
            "INSERT INTO currencies (name, iso, digits, is_national) VALUES (?1, ?2, ?3, ?4)",
            params![name, iso, digits, national],
        )
        .map_err(|e| e.to_string())?;
        let new = tx.last_insert_rowid();
        cur_by_id.insert(r.id(), new);
        if iso > 0 {
            cur_by_iso.entry(iso).or_insert(new);
        }
        stats.currencies += 1;
    }

    // ---------- счета ----------
    // parent_id (карты на счёте) проставляется вторым проходом.
    let mut acc_map: HashMap<i64, i64> = HashMap::new();
    let mut acc_parents: Vec<(i64, i64)> = Vec::new();
    for r in records.iter().filter(|r| r.table == "ACCOUNTS") {
        let Some(name) = r.get("NAME") else { continue };
        let cur = cur_by_id
            .get(&r.int("ACCOUNT_CURRENCY_ID"))
            .copied()
            .or_else(|| cur_by_iso.get(&r.int("ACCOUNT_CURRENCY_ISO")).copied())
            .unwrap_or_else(|| national_currency(&tx));
        tx.execute_logged(
            "INSERT INTO accounts (name, currency_id, open_date, open_sum) VALUES (?1, ?2, ?3, ?4)",
            params![name, cur, r.text("ACCOUNT_OPEN_DATE"), r.num("ACCOUNT_OPEN_SUM")],
        )
        .map_err(|e| e.to_string())?;
        let new = tx.last_insert_rowid();
        acc_map.insert(r.id(), new);
        if r.int("PARENT_ID") > 0 {
            acc_parents.push((new, r.int("PARENT_ID")));
        }
        stats.accounts += 1;
    }

    // ---------- категории ----------
    let mut cat_map: HashMap<i64, i64> = HashMap::new();
    let mut cat_parents: Vec<(i64, i64)> = Vec::new();
    for r in records.iter().filter(|r| r.table == "CATEGORIES") {
        let Some(name) = r.get("NAME") else { continue };
        let direction = if r.get("CATEGORY_DIRECTION").is_some() {
            r.int("CATEGORY_DIRECTION")
        } else {
            r.int("TAG")
        };
        tx.execute_logged(
            "INSERT INTO categories (name, parent_id, direction) VALUES (?1, 0, ?2)",
            params![name, direction],
        )
        .map_err(|e| e.to_string())?;
        let new = tx.last_insert_rowid();
        cat_map.insert(r.id(), new);
        if r.int("PARENT_ID") > 0 {
            cat_parents.push((new, r.int("PARENT_ID")));
        }
        stats.categories += 1;
    }

    // ---------- назначения и адресаты ----------
    let mut dst_map: HashMap<i64, i64> = HashMap::new();
    let mut dst_parents: Vec<(i64, i64)> = Vec::new();
    for r in records.iter().filter(|r| r.table == "DESTINATIONS") {
        let Some(name) = r.get("NAME") else { continue };
        let new = get_or_create_named(&tx, "destinations", name)?;
        dst_map.insert(r.id(), new);
        if r.int("PARENT_ID") > 0 {
            dst_parents.push((new, r.int("PARENT_ID")));
        }
        stats.destinations += 1;
    }

    let mut adr_map: HashMap<i64, i64> = HashMap::new();
    let mut adr_parents: Vec<(i64, i64)> = Vec::new();
    for r in records.iter().filter(|r| r.table == "ADDRESSES") {
        let Some(name) = r.get("NAME") else { continue };
        let new = get_or_create_named(&tx, "addresses", name)?;
        adr_map.insert(r.id(), new);
        if r.int("PARENT_ID") > 0 {
            adr_parents.push((new, r.int("PARENT_ID")));
        }
        stats.addresses += 1;
    }

    // ---------- метки ----------
    let mut flag_map: HashMap<i64, i64> = HashMap::new();
    for r in records.iter().filter(|r| r.table == "FLAGS") {
        let Some(name) = r.get("NAME") else { continue };
        let icon = r.int("FLAG_CLASS").rem_euclid(12);
        let color = r.int("FLAG_COLOR").rem_euclid(13);
        let existing = tx
            .query_row("SELECT id FROM flags WHERE name = ?1", params![name], |r| {
                r.get::<_, i64>(0)
            })
            .ok();
        let new = match existing {
            Some(id) => id,
            None => {
                tx.execute_logged(
                    "INSERT INTO flags (name, icon, color, notes) VALUES (?1, ?2, ?3, '')",
                    params![name, icon, color],
                )
                .map_err(|e| e.to_string())?;
                tx.last_insert_rowid()
            }
        };
        flag_map.insert(r.id(), new);
        stats.flags += 1;
    }

    // ---------- курсы валют ----------
    for r in records.iter().filter(|r| r.table == "CURR_RATES") {
        let Some(cur) = cur_by_id.get(&r.int("RATE_CURRENCY_ID")).copied() else {
            continue;
        };
        let date = r.text("RATE_DATE");
        if parse_date_rus(&date).is_none() {
            continue;
        }
        let nominal = r.int("RATE_FOREIGN").max(1);
        tx.execute_logged(
            "INSERT INTO rates (date, currency_id, amount, nominal) VALUES (?1, ?2, ?3, ?4)",
            params![date, cur, r.num("RATE_NATIONAL"), nominal],
        )
        .map_err(|e| e.to_string())?;
        stats.rates += 1;
    }

    // ---------- операции ----------
    // PARENT_ID: 0 — обычная операция; PARENT_ID == ID — голова группы
    // детализации; иначе — ссылка на голову.
    let mut op_map: HashMap<i64, i64> = HashMap::new();
    let mut groups: HashMap<i64, Vec<i64>> = HashMap::new();
    let mut cat_placeholder: Option<i64> = None;
    let mut acc_placeholder: Option<i64> = None;

    for r in records.iter().filter(|r| r.table == "OPERATIONS") {
        let date = r.text("OPERATION_DATE");
        if parse_date_rus(&date).is_none() {
            stats.skipped_ops += 1;
            continue;
        }
        let acc = match acc_map.get(&r.int("OPERATION_ACCOUNT_ID")) {
            Some(id) => *id,
            None => ensure_account(&tx, &mut acc_placeholder),
        };
        let cat = match cat_map.get(&r.int("OPERATION_CATEGORY_ID")) {
            Some(id) => *id,
            None => ensure_category(&tx, &mut cat_placeholder),
        };
        let dst = dst_map
            .get(&r.int("OPERATION_DESTINATION_ID"))
            .copied()
            .unwrap_or(0);
        let adr = adr_map
            .get(&r.int("OPERATION_ADDRESS_ID"))
            .copied()
            .unwrap_or(0);
        let cur = cur_by_iso
            .get(&r.int("OPERATION_CURRENCY_ISO"))
            .copied()
            .unwrap_or_else(|| national_currency(&tx));
        let is_income = i64::from(r.int("OPERATION_CATEGORY_TYPE") == 1);

        tx.execute_logged(
            "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income, is_confirmed, periodicity, interval, op_type, group_id) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, 1, '', 0, 0, 0)",
            params![
                date,
                acc,
                cat,
                dst,
                adr,
                r.text("OPERATION_CONTENTS"),
                r.text("NOTES"),
                r.num("OPERATION_SUM").abs(),
                cur,
                is_income
            ],
        )
        .map_err(|e| e.to_string())?;
        let new_id = tx.last_insert_rowid();

        let old_id = r.id();
        op_map.insert(old_id, new_id);
        let parent = r.int("PARENT_ID");
        if parent != 0 {
            if parent == old_id {
                groups.entry(old_id).or_default().push(new_id);
            } else {
                groups.entry(parent).or_default().push(new_id);
            }
        }
        stats.operations += 1;
    }

    // Группа детализации: group_id = минимальный id внутри группы —
    // загрузка таблицы считает головой именно первого участника.
    for ids in groups.values() {
        if ids.len() < 2 {
            continue;
        }
        let g = *ids.iter().min().unwrap_or(&0);
        for id in ids {
            let _ = tx.execute_logged(
                "UPDATE operations SET group_id = ?1 WHERE id = ?2",
                params![g, id],
            );
        }
        stats.groups += 1;
    }

    // ---------- метки операций ----------
    for r in records.iter().filter(|r| r.table == "OPERTION_FLAGS") {
        let op = op_map.get(&r.int("OPERATION_FLAGS_OPER")).copied();
        let fl = flag_map.get(&r.int("OPERATION_FLAGS_FLAG")).copied();
        let (Some(op), Some(fl)) = (op, fl) else {
            continue;
        };
        if tx
            .execute_logged(
                "INSERT OR IGNORE INTO operation_flags (operation_id, flag_id) VALUES (?1, ?2)",
                params![op, fl],
            )
            .is_ok()
        {
            stats.op_flags += 1;
        }
    }

    // Метка «Операция не подтверждена» снимает подтверждение — так это
    // работало в оригинале (совет дня №63).
    tx.execute_logged(
        "UPDATE operations SET is_confirmed = 0 WHERE id IN ( \
             SELECT of.operation_id FROM operation_flags of JOIN flags f ON f.id = of.flag_id \
             WHERE f.name = 'Операция не подтверждена')",
        [],
    )
    .map_err(|e| e.to_string())?;

    // ---------- родители справочников ----------
    apply_parents(&tx, "accounts", &acc_parents, &acc_map)?;
    apply_parents(&tx, "categories", &cat_parents, &cat_map)?;
    apply_parents(&tx, "destinations", &dst_parents, &dst_map)?;
    apply_parents(&tx, "addresses", &adr_parents, &adr_map)?;

    tx.commit().map_err(|e| e.to_string())?;
    Ok(stats)
}

// ---------- import_dxt_dialog ----------
/// Пункт меню «Импорт из DECART 98 (DXT)…»: выбор файла, подтверждение
/// замены данных, импорт и отчёт.
pub fn import_dxt_dialog(ui: &MainWindow) {
    let Some(path) = rfd::FileDialog::new()
        .set_title("Импорт из Декарт 98 (DXT)")
        .add_filter("Экспорт Декарт 98", &["dxt", "DXT"])
        .pick_file()
    else {
        return;
    };

    let mut conn = match open_db() {
        Ok(c) => c,
        Err(e) => {
            info_dialog(ui, "Импорт", &format!("Не удалось открыть базу: {e}"));
            return;
        }
    };

    let existing: i64 = conn
        .query_row("SELECT COUNT(*) FROM operations", [], |r| r.get(0))
        .unwrap_or(0);
    if existing > 0 {
        let answer = rfd::MessageDialog::new()
            .set_title("Импорт из Декарт 98")
            .set_level(rfd::MessageLevel::Warning)
            .set_description(format!(
                "В базе уже есть операции ({existing}).\nСправочники и операции будут заменены данными из файла. Продолжить?"
            ))
            .set_buttons(rfd::MessageButtons::YesNo)
            .show();
        if answer != rfd::MessageDialogResult::Yes {
            return;
        }
    }

    match import_dxt(&mut conn, &path) {
        Ok(stats) => {
            let name = path
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            let text = stats.report(&name);
            crate::ops::refresh_after_change(ui);
            info_dialog(ui, "Импорт завершён", &text);
        }
        Err(e) => info_dialog(ui, "Импорт не выполнен", &e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_db;

    // ---------- dxt_text ----------
    // Мини-выгрузка на ASCII-именах: кодировка здесь не важна, проверяется
    // структура блоков и перенумерация ссылок.
    fn dxt_text() -> String {
        let mut s = String::from("Decart 2.0\r\n");
        let push = |s: &mut String, table: &str, body: &[(&str, &str)]| {
            s.push_str(&format!("#TABLE_{table}\r\n"));
            for (k, v) in body {
                s.push_str(&format!("   {k:<24} = {v}\r\n"));
            }
            s.push_str(&format!("#/TABLE_{table}\r\n"));
        };
        push(&mut s, "CURRENCIES", &[("ID", "10"), ("NAME", "Ruble"), ("CURRENCY_ISO", "643"), ("CURRENCY_DIGITS", "2"), ("CURRENCY_NATIONAL", "1")]);
        push(&mut s, "ACCOUNTS", &[("ID", "20"), ("NAME", "Cash"), ("ACCOUNT_CURRENCY_ID", "10"), ("ACCOUNT_OPEN_DATE", "01.01.2000"), ("ACCOUNT_OPEN_SUM", "100")]);
        push(&mut s, "CATEGORIES", &[("ID", "30"), ("NAME", "Food"), ("CATEGORY_DIRECTION", "0")]);
        push(&mut s, "FLAGS", &[("ID", "40"), ("NAME", "NoConfirm"), ("FLAG_CLASS", "2"), ("FLAG_COLOR", "4")]);
        push(&mut s, "OPERATIONS", &[
            ("ID", "50"), ("PARENT_ID", "50"), ("OPERATION_DATE", "05.05.2000"),
            ("OPERATION_ACCOUNT_ID", "20"), ("OPERATION_CATEGORY_ID", "30"),
            ("OPERATION_SUM", "150"), ("OPERATION_CURRENCY_ISO", "643"),
            ("OPERATION_CATEGORY_TYPE", "0"), ("OPERATION_CONTENTS", "Head"),
        ]);
        push(&mut s, "OPERATIONS", &[
            ("ID", "51"), ("PARENT_ID", "50"), ("OPERATION_DATE", "06.05.2000"),
            ("OPERATION_ACCOUNT_ID", "20"), ("OPERATION_CATEGORY_ID", "30"),
            ("OPERATION_SUM", "50"), ("OPERATION_CURRENCY_ISO", "643"),
            ("OPERATION_CATEGORY_TYPE", "0"),
        ]);
        push(&mut s, "OPERTION_FLAGS", &[("OPERATION_FLAGS_OPER", "50"), ("OPERATION_FLAGS_FLAG", "40")]);
        s
    }

    #[test]
    fn parses_one_record_per_block() {
        let recs = parse_records(&dxt_text());
        assert_eq!(recs.iter().filter(|r| r.table == "CURRENCIES").count(), 1);
        assert_eq!(recs.iter().filter(|r| r.table == "OPERATIONS").count(), 2);
        let op = recs.iter().find(|r| r.table == "OPERATIONS").unwrap();
        assert_eq!(op.id(), 50);
        assert_eq!(op.num("OPERATION_SUM"), 150.0);
    }

    #[test]
    fn import_maps_refs_and_groups() {
        let dir = std::env::temp_dir().join("decart_import_test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("mini.dxt");
        std::fs::write(&path, dxt_text().as_bytes()).unwrap();

        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        init_db(&conn).unwrap();

        let stats = import_dxt(&mut conn, &path).unwrap();
        assert_eq!(stats.currencies, 1);
        assert_eq!(stats.accounts, 1);
        assert_eq!(stats.operations, 2);
        assert_eq!(stats.groups, 1);
        assert_eq!(stats.op_flags, 1);

        // валюта счёта — импортированная, а не стартовая
        let iso: i64 = conn
            .query_row("SELECT c.iso FROM accounts a JOIN currencies c ON c.id = a.currency_id", [], |r| r.get(0))
            .unwrap();
        assert_eq!(iso, 643);

        // обе операции связаны общей группой детализации
        let g: Vec<i64> = conn
            .prepare("SELECT group_id FROM operations ORDER BY id").unwrap()
            .query_map([], |r| r.get(0)).unwrap()
            .collect::<Result<_, _>>().unwrap();
        assert_eq!(g.len(), 2);
        assert!(g[0] != 0 && g[0] == g[1], "группа должна быть общей: {g:?}");

        // сумма хранится положительной, направление — в is_income
        let sum: f64 = conn.query_row("SELECT SUM(sum) FROM operations", [], |r| r.get(0)).unwrap();
        assert_eq!(sum, 200.0);
    }

    #[test]
    fn import_replaces_previous_data() {
        let dir = std::env::temp_dir().join("decart_import_test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("mini2.dxt");
        std::fs::write(&path, dxt_text().as_bytes()).unwrap();

        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        init_db(&conn).unwrap();
        import_dxt(&mut conn, &path).unwrap();
        import_dxt(&mut conn, &path).unwrap();

        let ops: i64 = conn.query_row("SELECT COUNT(*) FROM operations", [], |r| r.get(0)).unwrap();
        assert_eq!(ops, 2, "повторный импорт не должен удваивать данные");
    }

    #[test]
    #[ignore]
    fn real_file_sample() {
        // Ручная проверка на реальной выгрузке:
        // cargo test real_file_sample -- --ignored --nocapture
        let path = std::path::Path::new(r"F:\DecartCommon\SAMPLE.DXT");
        if !path.exists() {
            return;
        }
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        init_db(&conn).unwrap();
        let stats = import_dxt(&mut conn, path).unwrap();
        println!("{stats:?}");
        let ops: i64 = conn.query_row("SELECT COUNT(*) FROM operations", [], |r| r.get(0)).unwrap();
        let acc: i64 = conn.query_row("SELECT COUNT(*) FROM accounts", [], |r| r.get(0)).unwrap();
        let cat: i64 = conn.query_row("SELECT COUNT(*) FROM categories", [], |r| r.get(0)).unwrap();
        let bal: f64 = conn.query_row("SELECT SUM(CASE WHEN is_income=1 THEN sum ELSE -sum END) FROM operations", [], |r| r.get(0)).unwrap();
        println!("ops={ops} acc={acc} cat={cat} balance={bal}");
    }
}
