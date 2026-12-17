//! Репозиторий курсов валют: весь SQL по таблице `rates`.

use std::collections::HashMap;
use rusqlite::{ params, Connection };
use crate::db::{ exec_stmt, ExecLogger };
use crate::model::Rate;
use super::{ Repository, SnapshotTable, StoreResult };

/// Порядок колонок для чтения через [`Rate::from_row`].
pub const COLS: &str = "id, date, currency_id, nominal, amount";

/// Репозиторий таблицы `rates`.
pub struct RateRepo;

impl Repository for RateRepo {
    type Item = Rate;

    fn list(&self, conn: &Connection) -> StoreResult<Vec<Rate>> {
        let sql = format!("SELECT {COLS} FROM rates ORDER BY date DESC, id DESC");
        let mut st = conn.prepare(&sql)?;
        st.query_map([], Rate::from_row)?.collect::<Result<Vec<_>, _>>()
    }

    fn get(&self, conn: &Connection, id: i64) -> StoreResult<Option<Rate>> {
        let sql = format!("SELECT {COLS} FROM rates WHERE id = ?1");
        Ok(conn.query_row(&sql, params![id], Rate::from_row).ok())
    }

    fn insert(&self, conn: &Connection, r: &Rate) -> StoreResult<i64> {
        conn.execute_logged(
            "INSERT INTO rates (date, currency_id, nominal, amount) VALUES (?1, ?2, ?3, ?4)",
            params![r.date, r.currency_id, r.nominal, r.amount],
        )?;
        Ok(conn.last_insert_rowid())
    }

    fn update(&self, conn: &Connection, r: &Rate) -> StoreResult<usize> {
        conn.execute_logged(
            "UPDATE rates SET date = ?1, currency_id = ?2, nominal = ?3, amount = ?4 WHERE id = ?5",
            params![r.date, r.currency_id, r.nominal, r.amount, r.id],
        )
    }

    fn delete(&self, conn: &Connection, id: i64) -> StoreResult<usize> {
        conn.execute_logged("DELETE FROM rates WHERE id = ?1", params![id])
    }
}

impl RateRepo {
    /// Курсы валюты, свежие сверху.
    pub fn list_for_currency(&self, conn: &Connection, currency_id: i64) -> StoreResult<Vec<Rate>> {
        let sql = format!("SELECT {COLS} FROM rates WHERE currency_id = ?1 ORDER BY date DESC, id DESC");
        let mut st = conn.prepare_cached(&sql)?;
        st.query_map(params![currency_id], Rate::from_row)?.collect::<Result<Vec<_>, _>>()
    }

    /// Удаляет курс валюты на дату (перезапись курса за день при загрузке ЦБ).
    pub fn delete_for_currency_date(&self, conn: &Connection, currency_id: i64, date: &str) -> StoreResult<usize> {
        conn.execute_logged(
            "DELETE FROM rates WHERE currency_id = ?1 AND date = ?2",
            params![currency_id, date],
        )
    }

    // ---------- rate_table ----------
    /// Курсы по валютам: (ключ даты ГГГГММДД, рублей за единицу) по возрастанию даты.
    /// Используется для пересчёта «Рубли» в таблице операций.
    pub fn rate_table(&self, conn: &Connection) -> StoreResult<HashMap<i64, Vec<(String, f64)>>> {
        let mut map: HashMap<i64, Vec<(String, f64)>> = HashMap::new();
        let mut st = conn.prepare("SELECT currency_id, date, amount, nominal FROM rates")?;
        let rows = st.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, f64>(2)?,
                r.get::<_, i64>(3)?,
            ))
        })?;
        for (cur, date, amount, nominal) in rows.flatten() {
            let Some(key) = crate::helpers::date_to_key(&date) else { continue };
            let n = if nominal > 0 { nominal as f64 } else { 1.0 };
            map.entry(cur).or_default().push((key, amount / n));
        }
        for v in map.values_mut() {
            v.sort_by(|a, b| a.0.cmp(&b.0));
        }
        Ok(map)
    }
}

/// Снимок/восстановление таблицы `rates` (механизм «Отменить»).
impl SnapshotTable for RateRepo {
    type Row = Rate;

    fn capture(&self, conn: &Connection) -> StoreResult<Vec<Rate>> {
        let sql = format!("SELECT {COLS} FROM rates ORDER BY id");
        let mut st = conn.prepare(&sql)?;
        st.query_map([], Rate::from_row)?.collect::<Result<Vec<_>, _>>()
    }

    fn clear(&self, conn: &Connection) -> StoreResult<usize> {
        conn.execute_logged("DELETE FROM rates", [])
    }

    fn restore(&self, conn: &mut Connection, rows: &[Rate]) -> StoreResult<()> {
        let _ = self.clear(conn);
        if rows.is_empty() {
            return Ok(());
        }
        let tx = conn.transaction()?;
        {
            let mut st = tx.prepare(
                "INSERT INTO rates (id, date, currency_id, nominal, amount) VALUES (?1,?2,?3,?4,?5)",
            )?;
            for r in rows {
                exec_stmt(&mut st, params![r.id, r.date, r.currency_id, r.nominal, r.amount])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    fn restore_soft(&self, conn: &mut Connection, rows: &[Rate]) -> StoreResult<()> {
        self.restore(conn, rows)
    }
}
