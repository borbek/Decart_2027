//! Репозиторий категорий: весь SQL по таблице `categories`.

use rusqlite::{ params, Connection };
use crate::db::{ exec_stmt, ExecLogger };
use crate::model::Category;
use super::{ Repository, SnapshotTable, StoreResult };

/// Порядок колонок для чтения через [`Category::from_row`].
pub const COLS: &str = "id, name, parent_id, direction, is_sub, COALESCE(notes,'')";

/// Репозиторий таблицы `categories`.
pub struct CategoryRepo;

impl Repository for CategoryRepo {
    type Item = Category;

    fn list(&self, conn: &Connection) -> StoreResult<Vec<Category>> {
        let sql = format!("SELECT {COLS} FROM categories ORDER BY direction, name");
        let mut st = conn.prepare(&sql)?;
        st.query_map([], Category::from_row)?.collect::<Result<Vec<_>, _>>()
    }

    fn get(&self, conn: &Connection, id: i64) -> StoreResult<Option<Category>> {
        let sql = format!("SELECT {COLS} FROM categories WHERE id = ?1");
        Ok(conn.query_row(&sql, params![id], Category::from_row).ok())
    }

    fn insert(&self, conn: &Connection, c: &Category) -> StoreResult<i64> {
        conn.execute_logged(
            "INSERT INTO categories (name, parent_id, direction, is_sub, notes) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![c.name, c.parent_id, c.direction, c.is_sub as i64, c.notes],
        )?;
        Ok(conn.last_insert_rowid())
    }

    fn update(&self, conn: &Connection, c: &Category) -> StoreResult<usize> {
        conn.execute_logged(
            "UPDATE categories SET name = ?1, parent_id = ?2, direction = ?3, is_sub = ?4, notes = ?5 WHERE id = ?6",
            params![c.name, c.parent_id, c.direction, c.is_sub as i64, c.notes, c.id],
        )
    }

    fn delete(&self, conn: &Connection, id: i64) -> StoreResult<usize> {
        conn.execute_logged("DELETE FROM categories WHERE id = ?1", params![id])
    }
}

impl CategoryRepo {
    /// Краткий список (id, name), отсортированный по направлению и имени —
    /// для списка карточек категорий.
    pub fn list_summaries_by_direction(&self, conn: &Connection) -> StoreResult<Vec<(i64, String)>> {
        let mut st = conn.prepare("SELECT id, name FROM categories ORDER BY direction, name")?;
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<Vec<_>, _>>()
    }

    /// id родительской категории по имени; ищем среди корневых не-переводных.
    pub fn resolve_parent(&self, conn: &Connection, name: &str) -> i64 {
        if name.trim().is_empty() {
            return 0;
        }
        conn.query_row(
            "SELECT id FROM categories WHERE name = ?1 AND parent_id = 0 AND direction <> 2 LIMIT 1",
            params![name.trim()],
            |r| r.get::<_, i64>(0),
        )
        .unwrap_or(0)
    }

    /// Имя родительской категории; пустая строка для корня.
    pub fn parent_name(&self, conn: &Connection, parent_id: i64) -> String {
        if parent_id > 0 {
            conn.query_row("SELECT name FROM categories WHERE id = ?1", params![parent_id], |r| r.get::<_, String>(0))
                .unwrap_or_default()
        } else {
            String::new()
        }
    }
}

/// Снимок/восстановление таблицы `categories` (механизм «Отменить»).
impl SnapshotTable for CategoryRepo {
    type Row = Category;

    fn capture(&self, conn: &Connection) -> StoreResult<Vec<Category>> {
        let sql = format!("SELECT {COLS} FROM categories ORDER BY id");
        let mut st = conn.prepare(&sql)?;
        st.query_map([], Category::from_row)?.collect::<Result<Vec<_>, _>>()
    }

    fn clear(&self, conn: &Connection) -> StoreResult<usize> {
        conn.execute_logged("DELETE FROM categories", [])
    }

    fn restore(&self, conn: &mut Connection, rows: &[Category]) -> StoreResult<()> {
        let _ = self.clear(conn);
        if rows.is_empty() {
            return Ok(());
        }
        let tx = conn.transaction()?;
        {
            let mut st = tx.prepare(
                "INSERT INTO categories (id, name, parent_id, direction, is_sub, notes) VALUES (?1,?2,?3,?4,?5,?6)",
            )?;
            for r in rows {
                exec_stmt(&mut st, params![r.id, r.name, r.parent_id, r.direction, r.is_sub as i64, r.notes])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    fn restore_soft(&self, conn: &mut Connection, rows: &[Category]) -> StoreResult<()> {
        self.restore(conn, rows)
    }
}
