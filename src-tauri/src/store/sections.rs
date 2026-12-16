//! Репозиторий разделов: весь SQL по таблице `sections`.

use rusqlite::{ params, Connection };
use crate::db::{ exec_stmt, ExecLogger };
use crate::model::Section;
use super::{ Repository, SnapshotTable, StoreResult };

/// Порядок колонок для чтения через [`Section::from_row`].
/// `COALESCE(filter,'')`: в старых базах `filter` может быть NULL.
pub const COLS: &str = "id, name, COALESCE(filter,'')";

/// Репозиторий таблицы `sections`.
pub struct SectionRepo;

impl Repository for SectionRepo {
    type Item = Section;

    fn list(&self, conn: &Connection) -> StoreResult<Vec<Section>> {
        let sql = format!("SELECT {COLS} FROM sections ORDER BY name");
        let mut st = conn.prepare(&sql)?;
        st.query_map([], Section::from_row)?.collect::<Result<Vec<_>, _>>()
    }

    fn get(&self, conn: &Connection, id: i64) -> StoreResult<Option<Section>> {
        let sql = format!("SELECT {COLS} FROM sections WHERE id = ?1");
        Ok(conn.query_row(&sql, params![id], Section::from_row).ok())
    }

    fn insert(&self, conn: &Connection, s: &Section) -> StoreResult<i64> {
        conn.execute_logged(
            "INSERT INTO sections (name, filter) VALUES (?1, ?2)",
            params![s.name, s.filter],
        )?;
        Ok(conn.last_insert_rowid())
    }

    fn update(&self, conn: &Connection, s: &Section) -> StoreResult<usize> {
        conn.execute_logged(
            "UPDATE sections SET name = ?1, filter = ?2 WHERE id = ?3",
            params![s.name, s.filter, s.id],
        )
    }

    fn delete(&self, conn: &Connection, id: i64) -> StoreResult<usize> {
        conn.execute_logged("DELETE FROM sections WHERE id = ?1", params![id])
    }
}

impl SectionRepo {
    /// Краткий список (id, name) по алфавиту — для комбобоксов.
    pub fn list_summaries(&self, conn: &Connection) -> StoreResult<Vec<(i64, String)>> {
        let mut st = conn.prepare("SELECT id, name FROM sections ORDER BY name")?;
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<Vec<_>, _>>()
    }
}

/// Снимок/восстановление таблицы `sections` (механизм «Отменить»).
impl SnapshotTable for SectionRepo {
    type Row = Section;

    fn capture(&self, conn: &Connection) -> StoreResult<Vec<Section>> {
        let sql = format!("SELECT {COLS} FROM sections ORDER BY id");
        let mut st = conn.prepare(&sql)?;
        st.query_map([], Section::from_row)?.collect::<Result<Vec<_>, _>>()
    }

    fn clear(&self, conn: &Connection) -> StoreResult<usize> {
        conn.execute_logged("DELETE FROM sections", [])
    }

    fn restore(&self, conn: &mut Connection, rows: &[Section]) -> StoreResult<()> {
        let _ = self.clear(conn);
        if rows.is_empty() {
            return Ok(());
        }
        let tx = conn.transaction()?;
        {
            let mut st = tx.prepare("INSERT INTO sections (id, name, filter) VALUES (?1,?2,?3)")?;
            for r in rows {
                exec_stmt(&mut st, params![r.id, r.name, r.filter])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    fn restore_soft(&self, conn: &mut Connection, rows: &[Section]) -> StoreResult<()> {
        self.restore(conn, rows)
    }
}
