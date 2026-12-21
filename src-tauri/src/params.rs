//! Декарт 2026 — общие параметры программы (таблица settings).
//!
//! Параметры окна «Настройка параметров» хранятся парами «ключ-значение»:
//! флажки сообщений, метка начисления процентов, оформление таблиц. Значения
//! читаются при старте и записываются по кнопке «Да»; «Отменить» возвращает
//! окно к сохранённым значениям.

use std::collections::HashMap;
use rusqlite::{params, Connection};
use crate::db::{ open_db, ExecLogger };
use crate::MainWindow;

// ---------- get ----------
/// Строковое значение параметра (None — ключа нет).
pub fn get(conn: &Connection, key: &str) -> Option<String> {
    conn.query_row("SELECT value FROM settings WHERE key = ?1", params![key], |r| r.get(0))
        .ok()
}

// ---------- set ----------
/// Записывает значение параметра (перезапись по ключу).
pub fn set(conn: &Connection, key: &str, value: &str) {
    let _ = conn.execute_logged(
        "INSERT INTO settings (key, value) VALUES (?1, ?2) \
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    );
}

// ---------- get_bool ----------
/// Булев параметр: «1» — истина, отсутствие ключа — значение по умолчанию.
pub fn get_bool(conn: &Connection, key: &str, default: bool) -> bool {
    match get(conn, key) {
        Some(v) => v == "1",
        None => default,
    }
}

// ---------- get_int ----------
/// Целочисленный параметр (по умолчанию — default).
pub fn get_int(conn: &Connection, key: &str, default: i64) -> i64 {
    get(conn, key).and_then(|v| v.trim().parse().ok()).unwrap_or(default)
}

// ---------- set_bool ----------
/// Записывает булев параметр как «1»/«0».
pub fn set_bool(conn: &Connection, key: &str, value: bool) {
    set(conn, key, if value { "1" } else { "0" });
}

// ---------- load_into_ui ----------
/// Переносит сохранённые параметры в окно (старт программы, «Отменить»).
pub fn load_into_ui(ui: &MainWindow) {
    let Ok(conn) = open_db() else { return };
    // все параметры читаются одним запросом: ключей много, а строки короткие
    let mut values: HashMap<String, String> = HashMap::new();
    if let Ok(mut st) = conn.prepare("SELECT key, value FROM settings")
        && let Ok(rows) = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
        for (k, v) in rows.flatten() {
            values.insert(k, v);
        }
    }
    let b = |k: &str, d: bool| values.get(k).map(|v| v == "1").unwrap_or(d);
    let i = |k: &str, d: i64| values.get(k).and_then(|v| v.trim().parse().ok()).unwrap_or(d);
    ui.set_gen_show_start(b("gen.show_start", true));
    ui.set_gen_start_kind(i("gen.start_kind", 0) as i32);
    ui.set_gen_striped(b("gen.striped", true));
    ui.set_gen_color_a(i("gen.color_a", 1) as i32);
    ui.set_gen_color_b(i("gen.color_b", 2) as i32);
    ui.set_gen_sort_within_day(b("gen.sort_within_day", false));
    ui.set_gen_sort_asc(b("gen.sort_asc", false));
    ui.set_gen_thousand_sep(b("gen.thousand_sep", true));
    ui.set_gen_use_debts(b("gen.use_debts", false));
    ui.set_gen_backup_data(b("gen.backup_data", false));
    ui.set_gen_autosave_data(b("gen.autosave_data", false));
    ui.set_gen_autosave_idx(i("gen.autosave_idx", 2) as i32);
    ui.set_gen_lang_idx(i("gen.lang_idx", 0) as i32);
    ui.set_gen_confirm_del_op(b("gen.confirm_del_op", false));
    ui.set_gen_confirm_del_list(b("gen.confirm_del_list", false));
    ui.set_gen_confirm_add_bookmark(b("gen.confirm_add_bookmark", false));
    ui.set_gen_confirm_exit(b("gen.confirm_exit", false));
    ui.set_gen_confirm_save_exit(b("gen.confirm_save_exit", false));
    ui.set_gen_msg_periodic(b("gen.msg_periodic", true));
    ui.set_gen_msg_accrual(b("gen.msg_accrual", true));
    ui.set_gen_msg_debt_due(b("gen.msg_debt_due", true));
    ui.set_gen_msg_mark_accrual(b("gen.msg_mark_accrual", false));
    ui.set_gen_msg_mark_idx(i("gen.msg_mark_idx", -1) as i32);
}

// ---------- save_from_ui ----------
/// Сохраняет текущее состояние окна параметров (кнопка «Да»).
pub fn save_from_ui(ui: &MainWindow) {
    let Ok(conn) = open_db() else { return };
    set_bool(&conn, "gen.show_start", ui.get_gen_show_start());
    set(&conn, "gen.start_kind", &ui.get_gen_start_kind().to_string());
    set_bool(&conn, "gen.striped", ui.get_gen_striped());
    set(&conn, "gen.color_a", &ui.get_gen_color_a().to_string());
    set(&conn, "gen.color_b", &ui.get_gen_color_b().to_string());
    set_bool(&conn, "gen.sort_within_day", ui.get_gen_sort_within_day());
    set_bool(&conn, "gen.sort_asc", ui.get_gen_sort_asc());
    set_bool(&conn, "gen.thousand_sep", ui.get_gen_thousand_sep());
    set_bool(&conn, "gen.use_debts", ui.get_gen_use_debts());
    set_bool(&conn, "gen.backup_data", ui.get_gen_backup_data());
    set_bool(&conn, "gen.autosave_data", ui.get_gen_autosave_data());
    set(&conn, "gen.autosave_idx", &ui.get_gen_autosave_idx().to_string());
    set(&conn, "gen.lang_idx", &ui.get_gen_lang_idx().to_string());
    set_bool(&conn, "gen.confirm_del_op", ui.get_gen_confirm_del_op());
    set_bool(&conn, "gen.confirm_del_list", ui.get_gen_confirm_del_list());
    set_bool(&conn, "gen.confirm_add_bookmark", ui.get_gen_confirm_add_bookmark());
    set_bool(&conn, "gen.confirm_exit", ui.get_gen_confirm_exit());
    set_bool(&conn, "gen.confirm_save_exit", ui.get_gen_confirm_save_exit());
    set_bool(&conn, "gen.msg_periodic", ui.get_gen_msg_periodic());
    set_bool(&conn, "gen.msg_accrual", ui.get_gen_msg_accrual());
    set_bool(&conn, "gen.msg_debt_due", ui.get_gen_msg_debt_due());
    set_bool(&conn, "gen.msg_mark_accrual", ui.get_gen_msg_mark_accrual());
    set(&conn, "gen.msg_mark_idx", &ui.get_gen_msg_mark_idx().to_string());
}
