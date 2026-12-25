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
    if national_new == 0
        && let Some(id) = import_store::first_currency_id(&tx)
    {
        national_new = id;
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
    let mut acc_map: HashMap<u32, i64> = HashMap::new();
    for a in &db.accounts {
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
    // Сначала вставляем без group_id, затем связываем детализацию по parent_id.
    let mut op_map: HashMap<u32, i64> = HashMap::new();
    let mut pending_parent: Vec<(i64, u32)> = Vec::new();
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
            pending_parent.push((new_id, op.parent_id));
        }
        stats.operations += 1;
    }
    for (new_id, parent) in pending_parent {
        if let Some(&new_parent) = op_map.get(&parent) {
            import_store::set_group_id(&tx, new_parent, new_id);
        }
    }

    // ---------- operation flags ----------
    for l in &db.op_flags {
        let (Some(&op), Some(&fl)) = (op_map.get(&l.op_id), flag_map.get(&l.flag_id)) else {
            continue;
        };
        let _ = import_store::insert_op_flag(&tx, op, fl);
        stats.op_flags += 1;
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
    fn imports_reference_dx_v1_if_present() {
        let Some(stats) = import_reference(r"F:\DecartCommon\DECART.DX") else {
            return;
        };
        println!("v1 stats: {stats:?}");
        assert!(stats.operations > 0, "операции v1 не импортированы");
    }
}
