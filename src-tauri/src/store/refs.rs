//! Слой хранения — справочники: общие SQL-запросы по именам и валютам,
//! которые нужны сразу нескольким модулям (форматирование сумм, подписи,
//! поиск id по имени).

use std::collections::{ HashMap, HashSet };
use rusqlite::{ params, Connection };
use crate::db::ExecLogger;

// ---------- digits_of_currency ----------
/// Число знаков после запятой для валюты (по умолчанию 2).
pub fn digits_of_currency(conn: &Connection, id: i64) -> i32 {
    conn.query_row("SELECT digits FROM currencies WHERE id = ?1", params![id], |r| r.get(0))
        .unwrap_or(2)
}

// ---------- currency_map ----------
/// Карта валют: id -> (число знаков, краткое обозначение — последнее слово названия).
pub fn currency_map(conn: &Connection) -> HashMap<i64, (i32, String)> {
    let mut map = HashMap::new();
    if let Ok(mut st) = conn.prepare("SELECT id, digits, name FROM currencies")
        && let Ok(rows) = st.query_map([], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, i32>(1)?, r.get::<_, String>(2)?))
        }) {
        for (id, digits, name) in rows.flatten() {
            let short = name.split_whitespace().last().unwrap_or_default().to_string();
            map.insert(id, (digits, short));
        }
    }
    map
}

// ---------- national_currency_id ----------
/// id национальной валюты (по умолчанию 1).
pub fn national_currency_id(conn: &Connection) -> i64 {
    conn.query_row("SELECT id FROM currencies WHERE is_national = 1 LIMIT 1", [], |r| r.get(0))
        .unwrap_or(1)
}

// ---------- allowed_table ----------
// Имя таблицы подставляется в SQL через format!, поэтому допустимы только
// известные справочники проекта — никаких произвольных строк снаружи.
fn allowed_table(table: &str) -> Option<&str> {
    match table {
        "accounts" | "categories" | "destinations" | "addresses" | "flags"
        | "currencies" | "sections" | "bookmarks" => Some(table),
        _ => None,
    }
}

// ---------- name_by_id ----------
/// Название записи справочника по id.
pub fn name_by_id(conn: &Connection, table: &str, id: i64) -> Option<String> {
    if id <= 0 {
        return None;
    }
    let table = allowed_table(table)?;
    let sql = format!("SELECT name FROM {} WHERE id = ?1", table);
    conn.query_row(&sql, params![id], |r| r.get::<_, String>(0)).ok()
}

// ---------- find_id_by_name ----------
/// id записи справочника по имени (первое совпадение).
pub fn find_id_by_name(conn: &Connection, table: &str, name: &str) -> Option<i64> {
    let table = allowed_table(table)?;
    let sql = format!("SELECT id FROM {} WHERE name = ?1 ORDER BY id LIMIT 1", table);
    conn.query_row(&sql, params![name], |r| r.get(0)).ok()
}

// ---------------------------------------------------------------------------
// Списки для комбобоксов
// ---------------------------------------------------------------------------

fn pairs(conn: &Connection, sql: &str) -> Vec<(i64, String)> {
    let Ok(mut st) = conn.prepare(sql) else { return Vec::new() };
    let Ok(rows) = st.query_map([], |r| Ok((r.get(0)?, r.get(1)?))) else { return Vec::new() };
    rows.flatten().collect()
}

/// Счета (id, name) по алфавиту.
pub fn accounts_combo(conn: &Connection) -> Vec<(i64, String)> {
    pairs(conn, "SELECT id, name FROM accounts ORDER BY name")
}

/// Строка дерева: отступ из неразрывных пробелов и ветка «└ ».
fn tree_label(depth: usize, name: &str) -> String {
    if depth == 0 {
        name.to_string()
    } else {
        format!("{}└ {}", "\u{00A0}".repeat((depth - 1) * 4), name)
    }
}

fn push_tree(
    id: i64,
    name: &str,
    depth: usize,
    children: &HashMap<i64, Vec<(i64, String, i64, i64)>>,
    out: &mut Vec<(i64, String)>,
    seen: &mut HashSet<i64>,
) {
    if !seen.insert(id) {
        return;
    }
    out.push((id, tree_label(depth, name)));
    if let Some(list) = children.get(&id) {
        for (child_id, child_name, _, _) in list {
            push_tree(*child_id, child_name, depth + 1, children, out, seen);
        }
    }
}

/// Строит плоский список для комбобокса в порядке дерева:
/// `(id, name, parent_id, order_key)`.
fn tree_combo(conn: &Connection, sql: &str) -> Vec<(i64, String)> {
    let Ok(mut st) = conn.prepare(sql) else { return Vec::new() };
    let Ok(rows) = st.query_map([], |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get::<_, i64>(3)?))
    }) else {
        return Vec::new();
    };
    let mut items: Vec<(i64, String, i64, i64)> = rows.flatten().collect();
    let key = |name: &str| name.to_lowercase();
    items.sort_by(|a, b| {
        a.3.cmp(&b.3)
            .then_with(|| key(&a.1).cmp(&key(&b.1)))
            .then_with(|| a.0.cmp(&b.0))
    });
    let ids: HashSet<i64> = items.iter().map(|(id, _, _, _)| *id).collect();
    let mut roots = Vec::new();
    let mut children: HashMap<i64, Vec<(i64, String, i64, i64)>> = HashMap::new();
    for item in items {
        let parent = item.2;
        if parent == 0 || parent == item.0 || !ids.contains(&parent) {
            roots.push(item);
        } else {
            children.entry(parent).or_default().push(item);
        }
    }
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for (id, name, _, _) in &roots {
        push_tree(*id, name, 0, &children, &mut out, &mut seen);
    }
    out
}

/// Категории для ручного выбора (без автокатегорий), деревом.
pub fn categories_combo(conn: &Connection) -> Vec<(i64, String)> {
    tree_combo(conn, "SELECT id, name, parent_id, direction FROM categories \
                 WHERE name NOT LIKE 'Начисление %' \
                   AND name NOT IN ('Возврат долга', 'Возврат ссуды', 'Приход со счета')")
}

/// Назначения (id, name) деревом.
pub fn destinations_combo(conn: &Connection) -> Vec<(i64, String)> {
    tree_combo(conn, "SELECT id, name, parent_id, 0 FROM destinations")
}

/// Адресаты (id, name) деревом.
pub fn addresses_combo(conn: &Connection) -> Vec<(i64, String)> {
    tree_combo(conn, "SELECT id, name, parent_id, 0 FROM addresses")
}

/// Валюты (id, name), национальная — первой.
pub fn currencies_combo(conn: &Connection) -> Vec<(i64, String)> {
    pairs(conn, "SELECT id, name FROM currencies ORDER BY is_national DESC, name")
}

/// Метки (id, name) по алфавиту.
pub fn flags_combo(conn: &Connection) -> Vec<(i64, String)> {
    pairs(conn, "SELECT id, name FROM flags ORDER BY name")
}

/// Метки с иконкой и цветом: (id, name, icon, color).
pub fn flag_items(conn: &Connection) -> Vec<(i64, String, i32, i32)> {
    let Ok(mut st) = conn.prepare("SELECT id, name, icon, color FROM flags ORDER BY name") else {
        return Vec::new();
    };
    let Ok(rows) = st.query_map([], |r| {
        Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)? as i32, r.get::<_, i64>(3)? as i32))
    }) else {
        return Vec::new();
    };
    rows.flatten().collect()
}

/// Корневые категории (id, name) для выбора родителя.
pub fn parent_categories_combo(conn: &Connection) -> Vec<(i64, String)> {
    pairs(conn, "SELECT id, name FROM categories WHERE parent_id = 0 AND direction <> 2 ORDER BY name")
}

// ---------------------------------------------------------------------------
// Диалог справочников
// ---------------------------------------------------------------------------

// ---------- categories_rows ----------
/// Категории для диалога: (id, name, parent_id, direction, parent_name).
pub fn categories_rows(conn: &Connection) -> Vec<(i64, String, i64, i64, String)> {
    let Ok(mut st) = conn
        .prepare("SELECT id, name, parent_id, direction FROM categories ORDER BY direction, name")
    else {
        return Vec::new();
    };
    let Ok(rows) = st.query_map([], |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get::<_, i64>(3)?))
    }) else {
        return Vec::new();
    };
    rows.flatten()
        .map(|(id, name, parent, direction)| {
            let pname = if parent > 0 {
                name_by_id(conn, "categories", parent).unwrap_or_default()
            } else {
                String::new()
            };
            (id, name, parent, direction, pname)
        })
        .collect()
}

// ---------- simple_ref_rows ----------
/// Простой справочник: (id, name) по алфавиту.
pub fn simple_ref_rows(conn: &Connection, table: &str) -> Vec<(i64, String)> {
    let Some(table) = allowed_table(table) else { return Vec::new() };
    pairs(conn, &format!("SELECT id, name FROM {} ORDER BY name", table))
}

// ---------- save_category ----------
/// Сохраняет категорию (id=0 — вставка) в переданной транзакции.
pub fn save_category(conn: &Connection, id: i64, name: &str, parent: i64, direction: i64) -> rusqlite::Result<()> {
    if id == 0 {
        conn.execute(
            "INSERT INTO categories (name, parent_id, direction) VALUES (?1,?2,?3)",
            params![name, parent, direction],
        ).map(|_| ())
    } else {
        conn.execute(
            "UPDATE categories SET name=?1, parent_id=?2, direction=?3 WHERE id=?4",
            params![name, parent, direction, id],
        ).map(|_| ())
    }
}

// ---------- save_simple_ref ----------
/// INSERT либо UPDATE простого справочника.
pub fn save_simple_ref(conn: &Connection, table: &str, id: i64, name: &str) -> rusqlite::Result<()> {
    let Some(table) = allowed_table(table) else { return Ok(()) };
    if id == 0 {
        let sql = format!("INSERT INTO {} (name) VALUES (?1)", table);
        conn.execute(&sql, params![name]).map(|_| ())
    } else {
        let sql = format!("UPDATE {} SET name=?1 WHERE id=?2", table);
        conn.execute(&sql, params![name, id]).map(|_| ())
    }
}

// ---------- delete_ref ----------
/// Удаляет запись справочника по id и имени таблицы.
pub fn delete_ref(conn: &Connection, table: &str, id: i64) -> rusqlite::Result<usize> {
    let Some(table) = allowed_table(table) else { return Ok(0) };
    let sql = format!("DELETE FROM {} WHERE id = ?1", table);
    conn.execute_logged(&sql, params![id])
}

// ---------- currency_row ----------
/// Поля валюты: (name, iso, digits, is_national).
pub fn currency_row(conn: &Connection, id: i64) -> (String, i64, i64, i64) {
    conn.query_row(
        "SELECT name, iso, digits, is_national FROM currencies WHERE id = ?1",
        params![id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
    )
    .unwrap_or_default()
}

// ---------- currency_insert ----------
/// Добавляет валюту; при `national` снимает признак с остальных.
pub fn currency_insert(conn: &Connection, name: &str, iso: i64, digits: i64, national: i64) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO currencies (name, iso, digits, is_national) VALUES (?1,?2,?3,?4)",
        params![name, iso, digits, national],
    )?;
    if national == 1 {
        conn.execute(
            "UPDATE currencies SET is_national = 0 WHERE is_national = 1 AND id <> (SELECT MAX(id) FROM currencies)",
            [],
        )?;
    }
    Ok(())
}

// ---------- currency_update ----------
/// Обновляет валюту; при `national` снимает признак с остальных.
pub fn currency_update(conn: &Connection, id: i64, name: &str, iso: i64, digits: i64, national: i64) -> rusqlite::Result<()> {
    conn.execute(
        "UPDATE currencies SET name=?1, iso=?2, digits=?3, is_national=?4 WHERE id=?5",
        params![name, iso, digits, national, id],
    )?;
    if national == 1 {
        conn.execute(
            "UPDATE currencies SET is_national = 0 WHERE is_national = 1 AND id <> ?1",
            params![id],
        )?;
    }
    Ok(())
}

// ---------- currency_delete ----------
/// Удаляет валюту по id.
pub fn currency_delete(conn: &Connection, id: i64) -> rusqlite::Result<usize> {
    conn.execute("DELETE FROM currencies WHERE id = ?1", params![id])
}

// ---------- rates_rows ----------
/// Курсы валюты: (id, date, amount) по убыванию даты.
pub fn rates_rows(conn: &Connection, currency_id: i64) -> Vec<(i64, String, f64)> {
    let Ok(mut stmt) = conn.prepare_cached("SELECT id, date, amount FROM rates WHERE currency_id = ?1 ORDER BY date DESC")
    else {
        return Vec::new();
    };
    let Ok(rows) = stmt.query_map(params![currency_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))) else {
        return Vec::new();
    };
    rows.flatten().collect()
}

// ---------- rate_insert_raw ----------
/// Добавляет курс без пересчёта номинала (для диалога валют).
pub fn rate_insert_raw(conn: &Connection, date: &str, currency_id: i64, amount: f64) {
    let _ = conn.execute_logged(
        "INSERT INTO rates (date, currency_id, amount) VALUES (?1,?2,?3)",
        params![date, currency_id, amount],
    );
}

// ---------- rate_delete ----------
/// Удаляет курс по id.
pub fn rate_delete(conn: &Connection, id: i64) {
    let _ = conn.execute_logged("DELETE FROM rates WHERE id = ?1", params![id]);
}
