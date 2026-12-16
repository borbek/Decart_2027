//! Репозиторий валют: весь SQL по таблице `currencies`.

use rusqlite::{ params, Connection };
use crate::db::{ exec_stmt, ExecLogger };
use crate::model::Currency;
use super::{ Repository, SnapshotTable, StoreResult };

/// Порядок колонок для чтения через [`Currency::from_row`].
pub const COLS: &str = "id, name, iso, digits, is_national, disabled, denominate, symbol, notes";

/// Репозиторий таблицы `currencies`.
pub struct CurrencyRepo;

impl Repository for CurrencyRepo {
    type Item = Currency;

    fn list(&self, conn: &Connection) -> StoreResult<Vec<Currency>> {
        let sql = format!("SELECT {COLS} FROM currencies ORDER BY name");
        let mut st = conn.prepare(&sql)?;
        st.query_map([], Currency::from_row)?.collect::<Result<Vec<_>, _>>()
    }

    fn get(&self, conn: &Connection, id: i64) -> StoreResult<Option<Currency>> {
        let sql = format!("SELECT {COLS} FROM currencies WHERE id = ?1");
        Ok(conn.query_row(&sql, params![id], Currency::from_row).ok())
    }

    fn insert(&self, conn: &Connection, c: &Currency) -> StoreResult<i64> {
        conn.execute_logged(
            "INSERT INTO currencies (name, iso, digits, is_national, disabled, denominate, symbol, notes) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![c.name, c.iso, c.digits, c.is_national as i64, c.disabled as i64, c.denominate as i64, c.symbol, c.notes],
        )?;
        Ok(conn.last_insert_rowid())
    }

    fn update(&self, conn: &Connection, c: &Currency) -> StoreResult<usize> {
        conn.execute_logged(
            "UPDATE currencies SET name = ?1, iso = ?2, digits = ?3, is_national = ?4, disabled = ?5, \
             denominate = ?6, symbol = ?7, notes = ?8 WHERE id = ?9",
            params![c.name, c.iso, c.digits, c.is_national as i64, c.disabled as i64, c.denominate as i64, c.symbol, c.notes, c.id],
        )
    }

    fn delete(&self, conn: &Connection, id: i64) -> StoreResult<usize> {
        conn.execute_logged("DELETE FROM currencies WHERE id = ?1", params![id])
    }
}

impl CurrencyRepo {
    /// Краткий список (id, name) по алфавиту — для комбобоксов.
    pub fn list_summaries(&self, conn: &Connection) -> StoreResult<Vec<(i64, String)>> {
        let mut st = conn.prepare("SELECT id, name FROM currencies ORDER BY name")?;
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<Vec<_>, _>>()
    }

    /// Идентификатор валюты по числовому коду ISO; `None`, если её нет.
    pub fn find_id_by_iso(&self, conn: &Connection, iso: i64) -> StoreResult<Option<i64>> {
        Ok(conn.query_row("SELECT id FROM currencies WHERE iso = ?1 LIMIT 1", params![iso], |r| r.get(0)).ok())
    }

    /// Ставит признак «не использовать», если он ещё не стоит.
    /// Возвращает число реально изменённых строк.
    pub fn set_disabled_if_changed(&self, conn: &Connection, id: i64, disabled: bool) -> usize {
        conn.execute_logged(
            "UPDATE currencies SET disabled = ?2 WHERE id = ?1 AND disabled <> ?2",
            params![id, disabled as i64],
        )
        .unwrap_or(0)
    }

    /// Удаляет все курсы валюты (перед удалением самой валюты).
    pub fn delete_rates(&self, conn: &Connection, currency_id: i64) -> StoreResult<usize> {
        conn.execute_logged("DELETE FROM rates WHERE currency_id = ?1", params![currency_id])
    }
}

/// Снимок/восстановление таблицы `currencies` (механизм «Отменить»).
impl SnapshotTable for CurrencyRepo {
    type Row = Currency;

    fn capture(&self, conn: &Connection) -> StoreResult<Vec<Currency>> {
        let sql = format!("SELECT {COLS} FROM currencies ORDER BY id");
        let mut st = conn.prepare(&sql)?;
        st.query_map([], Currency::from_row)?.collect::<Result<Vec<_>, _>>()
    }

    fn clear(&self, conn: &Connection) -> StoreResult<usize> {
        conn.execute_logged("DELETE FROM currencies", [])
    }

    fn restore(&self, conn: &mut Connection, rows: &[Currency]) -> StoreResult<()> {
        let _ = self.clear(conn);
        if rows.is_empty() {
            return Ok(());
        }
        let tx = conn.transaction()?;
        {
            let mut st = tx.prepare(
                "INSERT INTO currencies (id, name, iso, digits, is_national, disabled, denominate, symbol, notes) \
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            )?;
            for r in rows {
                exec_stmt(&mut st, params![
                    r.id, r.name, r.iso, r.digits, r.is_national as i64, r.disabled as i64,
                    r.denominate as i64, r.symbol, r.notes,
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    fn restore_soft(&self, conn: &mut Connection, rows: &[Currency]) -> StoreResult<()> {
        // Мягкое восстановление: правка полей без пересоздания id,
        // чтобы не рвать ссылки счетов и операций.
        let existing: Vec<i64> = conn
            .prepare("SELECT id FROM currencies ORDER BY id")?
            .query_map([], |r| r.get(0))
            .map(|iter| iter.collect::<Result<Vec<_>, _>>().unwrap_or_default())
            .unwrap_or_default();
        for id in &existing {
            if !rows.iter().any(|r| r.id == *id) {
                let _ = conn.execute_logged("DELETE FROM currencies WHERE id = ?1", params![id]);
            }
        }
        if !rows.is_empty() {
            let tx = conn.transaction()?;
            {
                let mut st = tx.prepare(
                    "UPDATE currencies SET name=?1, iso=?2, digits=?3, is_national=?4, disabled=?5, \
                     denominate=?6, symbol=?7, notes=?8 WHERE id=?9",
                )?;
                for r in rows {
                    exec_stmt(&mut st, params![
                        r.name, r.iso, r.digits, r.is_national as i64, r.disabled as i64,
                        r.denominate as i64, r.symbol, r.notes, r.id,
                    ])?;
                }
            }
            tx.commit()?;
        }
        Ok(())
    }
}
