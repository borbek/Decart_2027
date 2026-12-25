//! Слой хранения — общие параметры программы (таблица `settings`)
//! и именованные шаблоны (таблица `templates`).

use std::collections::HashMap;
use rusqlite::{ params, Connection };
use crate::db::ExecLogger;

// ---------- get ----------
/// Строковое значение параметра (None — ключа нет).
pub fn get(conn: &Connection, key: &str) -> Option<String> {
    conn.query_row("SELECT value FROM settings WHERE key = ?1", params![key], |r| r.get(0)).ok()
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

// ---------- all ----------
/// Все параметры одним запросом.
pub fn all(conn: &Connection) -> HashMap<String, String> {
    let mut values = HashMap::new();
    if let Ok(mut st) = conn.prepare("SELECT key, value FROM settings")
        && let Ok(rows) = st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))) {
        for (k, v) in rows.flatten() {
            values.insert(k, v);
        }
    }
    values
}

// ---------- templates_list ----------
/// Шаблоны (id, name) по алфавиту.
pub fn templates_list(conn: &Connection) -> Vec<(i64, String)> {
    let Ok(mut st) = conn.prepare("SELECT id, name FROM templates ORDER BY name") else {
        return Vec::new();
    };
    let Ok(rows) = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?))) else {
        return Vec::new();
    };
    rows.flatten().collect()
}

// ---------- template_settings ----------
/// Строка настроек шаблона (JSON) по id.
pub fn template_settings(conn: &Connection, id: i64) -> Option<String> {
    conn.query_row("SELECT settings FROM templates WHERE id = ?1", params![id], |r| r.get(0)).ok()
}

// ---------- template_save ----------
/// Обновляет настройки существующего шаблона.
pub fn template_save(conn: &Connection, id: i64, settings: &str) {
    let _ = conn.execute_logged(
        "UPDATE templates SET settings = ?1 WHERE id = ?2",
        params![settings, id],
    );
}

// ---------- template_add ----------
/// Добавляет шаблон с именем (настройки пустые); возвращает id или None.
pub fn template_add(conn: &Connection, name: &str) -> Option<i64> {
    conn.execute("INSERT INTO templates (name, settings) VALUES (?1, '')", params![name]).ok()?;
    Some(conn.last_insert_rowid())
}

// ---------- section_filter ----------
/// Сохранённый фильтр раздела.
pub fn section_filter(conn: &Connection, id: i64) -> Option<String> {
    conn.query_row("SELECT filter FROM sections WHERE id = ?1", params![id], |r| r.get(0)).ok()
}

// ---------- bookmark_filter ----------
/// Сохранённый фильтр закладки.
pub fn bookmark_filter(conn: &Connection, id: i64) -> Option<String> {
    conn.query_row("SELECT filter FROM bookmarks WHERE id = ?1", params![id], |r| r.get(0)).ok()
}

// ---------- save_section_filter ----------
/// Записывает фильтр раздела.
pub fn save_section_filter(conn: &Connection, id: i64, filter: &str) {
    let _ = conn.execute_logged(
        "UPDATE sections SET filter = ?1 WHERE id = ?2",
        params![filter, id],
    );
}

// ---------- save_bookmark_filter ----------
/// Записывает фильтр закладки.
pub fn save_bookmark_filter(conn: &Connection, id: i64, filter: &str) {
    let _ = conn.execute_logged(
        "UPDATE bookmarks SET filter = ?1 WHERE id = ?2",
        params![filter, id],
    );
}

// ---------- template_count ----------
/// Число шаблонов.
pub fn template_count(conn: &Connection) -> i64 {
    conn.query_row("SELECT COUNT(*) FROM templates", [], |r| r.get(0)).unwrap_or(0)
}

// ---------- template_insert ----------
/// Вставляет шаблон с настройками.
pub fn template_insert(conn: &Connection, name: &str, settings: &str) {
    let _ = conn.execute_logged(
        "INSERT INTO templates (name, settings) VALUES (?1, ?2)",
        params![name, settings],
    );
}

// ---------- template_delete ----------
/// Удаляет шаблон по id.
pub fn template_delete(conn: &Connection, id: i64) {
    let _ = conn.execute_logged("DELETE FROM templates WHERE id = ?1", params![id]);
}
