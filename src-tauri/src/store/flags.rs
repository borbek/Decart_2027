//! Репозиторий меток: весь SQL по таблице `flags`.

use rusqlite::{ params, Connection };
use crate::db::{ exec_stmt, ExecLogger };
use crate::model::Flag;
use super::{ Repository, SnapshotTable, StoreResult };

/// Порядок колонок для чтения через [`Flag::from_row`].
pub const COLS: &str = "id, name, icon, color, COALESCE(notes,'')";

/// Репозиторий таблицы `flags`.
pub struct FlagRepo;

impl Repository for FlagRepo {
    type Item = Flag;

    fn list(&self, conn: &Connection) -> StoreResult<Vec<Flag>> {
        let sql = format!("SELECT {COLS} FROM flags ORDER BY name");
        let mut st = conn.prepare(&sql)?;
        st.query_map([], Flag::from_row)?.collect::<Result<Vec<_>, _>>()
    }

    fn get(&self, conn: &Connection, id: i64) -> StoreResult<Option<Flag>> {
        let sql = format!("SELECT {COLS} FROM flags WHERE id = ?1");
        Ok(conn.query_row(&sql, params![id], Flag::from_row).ok())
    }

    fn insert(&self, conn: &Connection, f: &Flag) -> StoreResult<i64> {
        conn.execute_logged(
            "INSERT INTO flags (name, icon, color, notes) VALUES (?1, ?2, ?3, ?4)",
            params![f.name, f.icon, f.color, f.notes],
        )?;
        Ok(conn.last_insert_rowid())
    }

    fn update(&self, conn: &Connection, f: &Flag) -> StoreResult<usize> {
        conn.execute_logged(
            "UPDATE flags SET name = ?1, icon = ?2, color = ?3, notes = ?4 WHERE id = ?5",
            params![f.name, f.icon, f.color, f.notes, f.id],
        )
    }

    fn delete(&self, conn: &Connection, id: i64) -> StoreResult<usize> {
        conn.execute_logged("DELETE FROM flags WHERE id = ?1", params![id])
    }
}

impl FlagRepo {
    /// Краткий список (id, name) по алфавиту — для комбобоксов.
    pub fn list_summaries(&self, conn: &Connection) -> StoreResult<Vec<(i64, String)>> {
        let mut st = conn.prepare("SELECT id, name FROM flags ORDER BY name")?;
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<Vec<_>, _>>()
    }

    /// Удаляет связки метки с операциями (перед удалением самой метки).
    pub fn delete_operation_links(&self, conn: &Connection, flag_id: i64) -> StoreResult<usize> {
        conn.execute_logged("DELETE FROM operation_flags WHERE flag_id = ?1", params![flag_id])
    }
}

/// Снимок/восстановление таблицы `flags` (механизм «Отменить»).
/// При очистке и восстановлении трогаются и связки operation_flags:
/// они ссылаются на id меток каскадом.
impl SnapshotTable for FlagRepo {
    type Row = Flag;

    fn capture(&self, conn: &Connection) -> StoreResult<Vec<Flag>> {
        let sql = format!("SELECT {COLS} FROM flags ORDER BY id");
        let mut st = conn.prepare(&sql)?;
        st.query_map([], Flag::from_row)?.collect::<Result<Vec<_>, _>>()
    }

    fn clear(&self, conn: &Connection) -> StoreResult<usize> {
        let _ = conn.execute_logged("DELETE FROM operation_flags", []);
        conn.execute_logged("DELETE FROM flags", [])
    }

    fn restore(&self, conn: &mut Connection, rows: &[Flag]) -> StoreResult<()> {
        let _ = self.clear(conn);
        if rows.is_empty() {
            return Ok(());
        }
        let tx = conn.transaction()?;
        {
            let mut st = tx.prepare(
                "INSERT INTO flags (id, name, icon, color, notes) VALUES (?1,?2,?3,?4,?5)",
            )?;
            for r in rows {
                exec_stmt(&mut st, params![r.id, r.name, r.icon, r.color, r.notes])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    fn restore_soft(&self, conn: &mut Connection, rows: &[Flag]) -> StoreResult<()> {
        self.restore(conn, rows)
    }
}
