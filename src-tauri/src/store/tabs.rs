//! Слой хранения — вкладки: счета и группы закладок по группам, порядок
//! вкладок, видимость и назначение групп.

use std::collections::HashMap;
use rusqlite::{ params, Connection };
use crate::db::ExecLogger;

// ---------- accounts_by_group ----------
/// Счета группы (group_id > 0), по алфавиту.
pub fn accounts_by_group(conn: &Connection, group_id: i64) -> Vec<(i64, String)> {
    let Ok(mut st) = conn.prepare("SELECT id, name FROM accounts WHERE group_id = ?1 ORDER BY name") else {
        return Vec::new();
    };
    let Ok(rows) = st.query_map(params![group_id], |r| Ok((r.get(0)?, r.get(1)?))) else {
        return Vec::new();
    };
    rows.flatten().collect()
}

// ---------- accounts_without_group ----------
/// Счета вне групп (group_id = 0), по алфавиту.
pub fn accounts_without_group(conn: &Connection) -> Vec<(i64, String)> {
    let Ok(mut st) = conn.prepare("SELECT id, name FROM accounts WHERE group_id = 0 ORDER BY name") else {
        return Vec::new();
    };
    let Ok(rows) = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?))) else {
        return Vec::new();
    };
    rows.flatten().collect()
}

// ---------- bookmark_groups_list ----------
/// Группы закладок (id, name) по алфавиту.
pub fn bookmark_groups_list(conn: &Connection) -> Vec<(i64, String)> {
    let Ok(mut st) = conn.prepare("SELECT id, name FROM bookmark_groups ORDER BY name") else {
        return Vec::new();
    };
    let Ok(rows) = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?))) else {
        return Vec::new();
    };
    rows.flatten().collect()
}

// ---------- tab_order ----------
/// Сохранённый порядок вкладок: (kind, id) -> pos.
pub fn tab_order(conn: &Connection) -> HashMap<(i64, i64), i64> {
    let Ok(mut st) = conn.prepare("SELECT kind, id, pos FROM tab_order") else {
        return HashMap::new();
    };
    let Ok(rows) = st.query_map([], |r| {
        Ok(((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?), r.get::<_, i64>(2)?))
    }) else {
        return HashMap::new();
    };
    rows.filter_map(|x| x.ok()).collect()
}

// ---------- save_tab_order ----------
/// Перезаписывает порядок вкладок.
pub fn save_tab_order(conn: &Connection, items: &[(i64, i64)]) {
    let _ = conn.execute_logged("DELETE FROM tab_order", params![]);
    for (i, (kind, id)) in items.iter().enumerate() {
        let _ = conn.execute_logged(
            "INSERT INTO tab_order (kind, id, pos) VALUES (?1, ?2, ?3)",
            params![kind, id, i as i64],
        );
    }
}

// ---------- toggle_bookmark_visible ----------
/// Переключает видимость закладки.
pub fn toggle_bookmark_visible(conn: &Connection, id: i64) {
    let _ = conn.execute_logged("UPDATE bookmarks SET visible = 1 - visible WHERE id = ?1", params![id]);
}

// ---------- account_ops_count ----------
/// Число операций по счёту.
pub fn account_ops_count(conn: &Connection, account_id: i64) -> i64 {
    conn.query_row("SELECT COUNT(*) FROM operations WHERE account_id = ?1", params![account_id], |r| r.get(0))
        .unwrap_or(0)
}

// ---------- set_bookmark_group ----------
/// Назначает закладке группу (0 — без группы).
pub fn set_bookmark_group(conn: &Connection, group_id: i64, id: i64) {
    let _ = conn.execute_logged(
        "UPDATE bookmarks SET group_id = ?1 WHERE id = ?2",
        params![group_id, id],
    );
}

// ---------- set_account_group ----------
/// Назначает счёту группу (0 — без группы).
pub fn set_account_group(conn: &Connection, group_id: i64, id: i64) {
    let _ = conn.execute_logged(
        "UPDATE accounts SET group_id = ?1 WHERE id = ?2",
        params![group_id, id],
    );
}

// ---------- insert_bookmark_group ----------
/// Создаёт группу закладок; возвращает id.
pub fn insert_bookmark_group(conn: &Connection, name: &str) -> i64 {
    let _ = conn.execute_logged("INSERT INTO bookmark_groups (name) VALUES (?1)", params![name]);
    conn.last_insert_rowid()
}
