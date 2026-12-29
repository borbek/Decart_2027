//! Импорт базы «Декарт» в формате `.DX` (v1/v2) в текущую базу.
//!
//! Файл расшифровывается и разбирается в модель `dx::models`, затем данные
//! переносятся в наши таблицы. Идентификаторы справочников пересчитываются:
//! операции ссылаются на новые id через карты соответствия.

use std::collections::HashMap;
use std::path::Path;

use chrono::{DateTime, Utc};
use rusqlite::Connection;

use crate::db::open_db;
use crate::dx;
use crate::import::ImportStats;
use crate::menus::info_dialog;
use crate::ops::refresh_after_change;
use crate::store::import as import_store;
use crate::MainWindow;

// ---------- dx_date ----------
/// Дата из unix-времени в формате приложения (ДД.ММ.ГГГГ).
fn dx_date(raw: u32) -> String {
    if raw == 0 {
        return String::new();
    }
    match DateTime::<Utc>::from_timestamp(raw as i64, 0) {
        Some(dt) => dt.format("%d.%m.%Y").to_string(),
        None => String::new(),
    }
}

// ---------- import_dx ----------
/// Читает `.DX`, разбирает и переносит данные в базу.
pub fn import_dx(conn: &mut Connection, path: &Path) -> Result<ImportStats, String> {
    let raw = std::fs::read(path).map_err(|e| format!("Не удалось прочитать файл: {e}"))?;
    if raw.len() < 1100 {
        return Err("Файл слишком мал для базы «Декарта».".into());
    }
    let plain = dx::decrypt_file(&raw);
    let db = dx::parse(&plain);
    if db.operations.is_empty() && db.accounts.is_empty() && db.currencies.is_empty() {
        return Err("В файле не найдено данных «Декарта».".into());
    }

    let mut stats = ImportStats::default();
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    import_store::clear_data_silent(&tx);
    // служебная категория: у операций внешний ключ на categories
    let placeholder_cat = import_store::insert_placeholder_category(&tx);

    // ---------- currencies ----------
    let mut cur_map: HashMap<u32, i64> = HashMap::new();
    let mut national_new: i64 = 0;
    for c in &db.currencies {
        let _ = import_store::insert_currency(&tx, &c.name, c.iso as i64, c.digits as i64, c.national != 0);
        let id = tx.last_insert_rowid();
        cur_map.insert(c.id, id);
        if c.national != 0 && national_new == 0 {
            national_new = id;
        }
        stats.currencies += 1;
    }
    // В .DX признак национальной валюты не сохраняется (у всех записей
    // national = 0). Выбираем «Рубли», иначе валюту с кодом 810/643, иначе
    // первую — иначе все счета и операции получили бы случайную валюту.
    if national_new == 0 {
        let picked = db
            .currencies
            .iter()
            .find(|c| c.name.trim().to_lowercase() == "рубли")
            .or_else(|| db.currencies.iter().find(|c| c.iso == 810 || c.iso == 643))
            .or_else(|| db.currencies.first())
            .and_then(|c| cur_map.get(&c.id).copied());
        if let Some(id) = picked {
            import_store::mark_national_currency(&tx, id);
            national_new = id;
        }
    }
    // у операций внешний ключ на currencies: без валюты заливка не пройдёт
    if national_new == 0 {
        national_new = import_store::insert_default_rubles(&tx);
    }

    // ---------- rates ----------
    for r in &db.rates {
        let Some(&cur) = cur_map.get(&r.currency_id) else { continue };
        let date = dx_date(r.date_raw);
        if date.is_empty() || r.national <= 0.0 {
            continue;
        }
        import_store::insert_rate_simple(&tx, &date, cur, r.national);
        stats.rates += 1;
    }

    // ---------- accounts ----------
    // В .DX `db.accounts` содержит и вкладки (tag=1), и реальные счета
    // (tag=2). Вкладки — это представление (как закладки), а не счета:
    // в таблицу счетов их не переносим, иначе вкладки дублируются.
    let mut acc_map: HashMap<u32, i64> = HashMap::new();
    for a in db.accounts.iter().filter(|a| a.tag != 1) {
        acc_map.insert(a.id, import_store::insert_account_dx(&tx, &a.name, national_new));
        stats.accounts += 1;
    }

    // ---------- categories ----------
    let mut cat_map: HashMap<u32, i64> = HashMap::new();
    for c in &db.categories {
        cat_map.insert(c.id, import_store::insert_category_simple(&tx, &c.name));
        stats.categories += 1;
    }

    // ---------- destinations ----------
    let mut dst_map: HashMap<u32, i64> = HashMap::new();
    for d in &db.destinations {
        dst_map.insert(d.id, import_store::insert_named_simple(&tx, "destinations", &d.name));
        stats.destinations += 1;
    }

    // ---------- addresses ----------
    let mut addr_map: HashMap<u32, i64> = HashMap::new();
    for a in &db.addresses {
        addr_map.insert(a.id, import_store::insert_named_simple(&tx, "addresses", &a.name));
        stats.addresses += 1;
    }

    // ---------- flags ----------
    let mut flag_map: HashMap<u32, i64> = HashMap::new();
    for f in &db.flags {
        flag_map.insert(f.id, import_store::insert_named_simple(&tx, "flags", &f.name));
        stats.flags += 1;
    }

    // ---------- operations ----------
    // Сначала вставляем без group_id, затем собираем группы по parent_id
    // и проставляем group_id = минимальный id участника (как при импорте .DXT).
    let mut op_map: HashMap<u32, i64> = HashMap::new();
    let mut groups: HashMap<u32, Vec<i64>> = HashMap::new();
    for op in &db.operations {
        let Some(&acc) = acc_map.get(&op.account_id) else {
            stats.skipped_ops += 1;
            continue;
        };
        let cat = cat_map.get(&op.category_id).copied().unwrap_or(placeholder_cat);
        let dst = dst_map.get(&op.destination_id).copied().unwrap_or(0);
        let addr = addr_map.get(&op.address_id).copied().unwrap_or(0);
        let sum = op.money.abs();
        let income = op.money >= 0.0;
        let date = dx_date(op.date_raw);
        let new_id = import_store::insert_operation_dx(
            &tx, &date, acc, cat, dst, addr, &op.contents, &op.notes, sum, national_new, income,
        );
        op_map.insert(op.id, new_id);
        if op.parent_id > 0 {
            let key = if op.parent_id == op.id { op.id } else { op.parent_id };
            groups.entry(key).or_default().push(new_id);
        }
        stats.operations += 1;
    }
    for ids in groups.values() {
        if ids.len() < 2 {
            continue;
        }
        let g = *ids.iter().min().unwrap_or(&0);
        for id in ids {
            import_store::set_group_id(&tx, g, *id);
        }
        stats.groups += 1;
    }

    // ---------- operation flags ----------
    for l in &db.op_flags {
        let (Some(&op), Some(&fl)) = (op_map.get(&l.op_id), flag_map.get(&l.flag_id)) else {
            continue;
        };
        if import_store::insert_op_flag(&tx, op, fl) {
            stats.op_flags += 1;
        }
    }

    tx.commit().map_err(|e| e.to_string())?;
    Ok(stats)
}

// ---------- import_dx_dialog ----------
/// Меню «Файл → Импорт из DECART 98 (DX)…»: выбор файла и перенос данных.
pub fn import_dx_dialog(ui: &MainWindow) {
    let Some(path) = rfd::FileDialog::new()
        .set_title("Импорт из Декарт 98 (DX)")
        .add_filter("База Декарт 98", &["dx", "DX", "bx", "BX"])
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

    let existing = import_store::count_operations(&conn);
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

    match import_dx(&mut conn, &path) {
        Ok(stats) => {
            let name = path
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            let text = stats.report(&name);
            refresh_after_change(ui);
            info_dialog(ui, "Импорт завершён", &text);
        }
        Err(e) => info_dialog(ui, "Импорт не выполнен", &e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_db;
    use rusqlite::Connection;

    fn import_reference(path: &str) -> Option<ImportStats> {
        let p = std::path::Path::new(path);
        if !p.exists() {
            return None;
        }
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        init_db(&conn).unwrap();
        Some(import_dx(&mut conn, p).expect("импорт .DX должен пройти"))
    }

    #[test]
    fn imports_reference_dx_if_present() {
        let Some(stats) = import_reference(r"F:\DecartCommon\SAMPLE.DX") else {
            return;
        };
        println!("v2 stats: {stats:?}");
        assert!(stats.currencies > 0, "валюты не импортированы");
        assert!(stats.operations > 0, "операции не импортированы");
    }

    #[test]
    fn imports_reference_v2_pairs_match_dxt_stats_if_present() {
        for (path, ops, groups, op_flags, sum) in [
            (r"F:\DecartCommon\sample.DX", 2490usize, 5usize, 1055usize, 1_505_645.50f64),
            (r"F:\DecartCommon\SAMPLE3.DX", 2490, 5, 1055, 1_505_645.50),
            (r"F:\DecartCommon\SAMPLE4.DX", 2490, 5, 1055, 1_505_645.50),
            (r"F:\DecartCommon\MY1.DX", 13, 4, 0, 30_892.00),
        ] {
            let p = std::path::Path::new(path);
            if !p.exists() {
                continue;
            }
            let mut conn = Connection::open_in_memory().unwrap();
            conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
            init_db(&conn).unwrap();
            let stats = import_dx(&mut conn, p).expect("импорт v2 должен пройти");
            println!("{path} stats: {stats:?}");
            assert_eq!(stats.operations, ops, "операции: {path}");
            assert_eq!(stats.groups, groups, "группы: {path}");
            assert_eq!(stats.op_flags, op_flags, "метки операций: {path}");
            assert_eq!(stats.skipped_ops, 0, "пропущенные операции: {path}");
            let db_ops: i64 = conn.query_row("SELECT COUNT(*) FROM operations", [], |r| r.get(0)).unwrap();
            let db_sum: f64 = conn.query_row("SELECT COALESCE(SUM(sum), 0) FROM operations", [], |r| r.get(0)).unwrap();
            assert_eq!(db_ops as usize, ops, "операции в БД: {path}");
            assert!((db_sum - sum).abs() < 0.01, "сумма операций: {path}: {db_sum}");
        }
    }

    #[test]
    fn imports_reference_dx_v1_if_present() {
        let Some(stats) = import_reference(r"F:\DecartCommon\DECART.DX") else {
            return;
        };
        println!("v1 stats: {stats:?}");
        assert!(stats.operations > 0, "операции v1 не импортированы");
    }

    #[test]
    fn imports_reference_v1_accounts_and_rates_if_present() {
        for (path, expected_accounts) in [
            (r"F:\DecartCommon\DECART.DX", 20usize),
            (r"F:\DecartCommon\DECART4.DX", 22usize),
        ] {
            let p = std::path::Path::new(path);
            if !p.exists() {
                continue;
            }
            let mut conn = Connection::open_in_memory().unwrap();
            conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
            init_db(&conn).unwrap();
            let stats = import_dx(&mut conn, p).expect("импорт v1 должен пройти");
            println!("{path} stats: {stats:?}");
            assert_eq!(stats.accounts, expected_accounts, "счета v1: {path}");
            assert_eq!(stats.rates, 448, "курсы v1: {path}");
            let names: Vec<String> = conn
                .prepare("SELECT name FROM accounts ORDER BY name")
                .unwrap()
                .query_map([], |r| r.get(0))
                .unwrap()
                .map(|r| r.unwrap())
                .collect();
            println!("accounts: {names:?}");
            assert!(names.iter().any(|n| n == "Крадитка"), "потеряно имя счёта");
            assert!(names.iter().any(|n| n == "ЮНИКРЕДИТ"), "потеряно имя счёта");
            let nat: String = conn
                .query_row("SELECT name FROM currencies WHERE is_national = 1", [], |r| r.get(0))
                .unwrap();
            assert_eq!(nat, "Рубли");
            assert_eq!(stats.operations, 16, "операции v1: {path}");
            let dxt = p.with_extension("DXT");
            if dxt.exists() {
                let mut ref_conn = Connection::open_in_memory().unwrap();
                ref_conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
                init_db(&ref_conn).unwrap();
                let ref_stats = crate::import::import_dxt(&mut ref_conn, &dxt)
                    .expect("импорт эталонного .DXT должен пройти");
                assert_eq!(ref_stats.operations, 16, "операции .DXT: {}", dxt.display());
                let rows = |c: &Connection| -> Vec<(String, i64, String, String, String, String)> {
                    let mut v = c
                        .prepare(
                            "SELECT o.date, CAST(ROUND(o.sum) AS INTEGER), o.contents, o.notes, \
                             COALESCE((SELECT name FROM accounts WHERE accounts.id = o.account_id), '?'), \
                             COALESCE((SELECT name FROM categories WHERE categories.id = o.category_id), '?') \
                             FROM operations o ORDER BY o.date, 2, o.contents, 4",
                        )
                        .unwrap()
                        .query_map([], |r| {
                            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?))
                        })
                        .unwrap()
                        .map(|r| r.unwrap())
                        .collect::<Vec<_>>();
                    v.sort();
                    v
                };
                let actual = rows(&conn);
                let expected = rows(&ref_conn);
                println!("v1 ops: {actual:?}");
                println!("dxt ops: {expected:?}");
                assert_eq!(actual, expected, "операции v1 не совпадают с .DXT: {path}");
            }
        }
    }

    #[test]
    fn imports_reference_my1_dx_if_present() {
        let p = std::path::Path::new(r"F:\DecartCommon\MY1.DX");
        if !p.exists() {
            return;
        }
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        init_db(&conn).unwrap();
        let stats = import_dx(&mut conn, p).expect("импорт MY1.DX должен пройти");
        println!("my1 stats: {stats:?}");
        assert_eq!(stats.accounts, 3);
        assert_eq!(stats.operations, 13, "операции с тегом 0B 80 должны импортироваться");
        assert_eq!(stats.skipped_ops, 0);
        let by_account: Vec<(String, i64)> = conn
            .prepare(
                "SELECT COALESCE((SELECT name FROM accounts WHERE accounts.id = operations.account_id), '?'), COUNT(*) \
                 FROM operations GROUP BY account_id ORDER BY 1",
            )
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .map(|r| r.unwrap())
            .collect();
        assert_eq!(by_account, vec![("Наличные".to_string(), 10), ("Счет 1".to_string(), 3)]);
    }

    #[test]
    fn imports_reference_dx_keeps_only_real_accounts_if_present() {
        let p = std::path::Path::new(r"F:\DecartCommon\SAMPLE4.DX");
        if !p.exists() {
            return;
        }
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        init_db(&conn).unwrap();
        let stats = import_dx(&mut conn, p).expect("импорт .DX должен пройти");
        println!("sample4 stats: {stats:?}");
        let mut st = conn.prepare("SELECT name FROM accounts ORDER BY name").unwrap();
        let names: Vec<String> = st.query_map([], |r| r.get(0)).unwrap().map(|r| r.unwrap()).collect();
        assert_eq!(names.len(), 6, "вкладки не должны попадать в счета: {names:?}");
        assert_eq!(names.iter().filter(|n| *n == "Детализация").count(), 1);
        assert!(names.iter().any(|n| n == "Наличные $"), "потерян счёт CDataCardAccount");
        let nat: String = conn
            .query_row("SELECT name FROM currencies WHERE is_national = 1", [], |r| r.get(0))
            .unwrap();
        assert_eq!(nat, "Рубли", "национальной должна стать валюта «Рубли»");
    }
}
