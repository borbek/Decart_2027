//! Репозиторий назначений: весь SQL по таблице `destinations`.

use rusqlite::{ params, Connection };
use crate::db::{ exec_stmt, ExecLogger };
use crate::model::Destination;
use super::{ Repository, SnapshotTable, StoreResult };

/// Порядок колонок для чтения через [`Destination::from_row`].
pub const COLS: &str = "id, name, parent_id, is_sub, COALESCE(notes,'')";

/// Репозиторий таблицы `destinations`.
pub struct DestinationRepo;

impl Repository for DestinationRepo {
    type Item = Destination;

    fn list(&self, conn: &Connection) -> StoreResult<Vec<Destination>> {
        let sql = format!("SELECT {COLS} FROM destinations ORDER BY name");
        let mut st = conn.prepare(&sql)?;
        st.query_map([], Destination::from_row)?.collect::<Result<Vec<_>, _>>()
    }

    fn get(&self, conn: &Connection, id: i64) -> StoreResult<Option<Destination>> {
        let sql = format!("SELECT {COLS} FROM destinations WHERE id = ?1");
        Ok(conn.query_row(&sql, params![id], Destination::from_row).ok())
    }

    fn insert(&self, conn: &Connection, d: &Destination) -> StoreResult<i64> {
        conn.execute_logged(
            "INSERT INTO destinations (name, parent_id, is_sub, notes) VALUES (?1, ?2, ?3, ?4)",
            params![d.name, d.parent_id, d.is_sub as i64, d.notes],
        )?;
        Ok(conn.last_insert_rowid())
    }

    fn update(&self, conn: &Connection, d: &Destination) -> StoreResult<usize> {
        conn.execute_logged(
            "UPDATE destinations SET name = ?1, parent_id = ?2, is_sub = ?3, notes = ?4 WHERE id = ?5",
            params![d.name, d.parent_id, d.is_sub as i64, d.notes, d.id],
        )
    }

    fn delete(&self, conn: &Connection, id: i64) -> StoreResult<usize> {
        conn.execute_logged("DELETE FROM destinations WHERE id = ?1", params![id])
    }
}

impl DestinationRepo {
    /// Краткий список (id, name) по алфавиту — для комбобоксов.
    pub fn list_summaries(&self, conn: &Connection) -> StoreResult<Vec<(i64, String)>> {
        let mut st = conn.prepare("SELECT id, name FROM destinations ORDER BY name")?;
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<Vec<_>, _>>()
    }

    /// id корневого назначения по имени (для «Относится к»); 0 — нет.
    pub fn resolve_parent(&self, conn: &Connection, name: &str) -> i64 {
        if name.trim().is_empty() {
            return 0;
        }
        conn.query_row(
            "SELECT id FROM destinations WHERE name = ?1 AND parent_id = 0 LIMIT 1",
            params![name.trim()],
            |r| r.get::<_, i64>(0),
        )
        .unwrap_or(0)
    }

    /// Имя родительского назначения; пустая строка для корня.
    pub fn parent_name(&self, conn: &Connection, parent_id: i64) -> String {
        if parent_id > 0 {
            conn.query_row("SELECT name FROM destinations WHERE id = ?1", params![parent_id], |r| r.get::<_, String>(0))
                .unwrap_or_default()
        } else {
            String::new()
        }
    }
}

/// Снимок/восстановление таблицы `destinations` (механизм «Отменить»).
impl SnapshotTable for DestinationRepo {
    type Row = Destination;

    fn capture(&self, conn: &Connection) -> StoreResult<Vec<Destination>> {
        let sql = format!("SELECT {COLS} FROM destinations ORDER BY id");
        let mut st = conn.prepare(&sql)?;
        st.query_map([], Destination::from_row)?.collect::<Result<Vec<_>, _>>()
    }

    fn clear(&self, conn: &Connection) -> StoreResult<usize> {
        conn.execute_logged("DELETE FROM destinations", [])
    }

    fn restore(&self, conn: &mut Connection, rows: &[Destination]) -> StoreResult<()> {
        let _ = self.clear(conn);
        if rows.is_empty() {
            return Ok(());
        }
        let tx = conn.transaction()?;
        {
            let mut st = tx.prepare(
                "INSERT INTO destinations (id, name, parent_id, is_sub, notes) VALUES (?1,?2,?3,?4,?5)",
            )?;
            for r in rows {
                exec_stmt(&mut st, params![r.id, r.name, r.parent_id, r.is_sub as i64, r.notes])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    fn restore_soft(&self, conn: &mut Connection, rows: &[Destination]) -> StoreResult<()> {
        self.restore(conn, rows)
    }
}
