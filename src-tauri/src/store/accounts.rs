//! Репозиторий счетов: весь SQL по таблице `accounts`.

use rusqlite::{ params, Connection };
use crate::db::{ exec_stmt, ExecLogger };
use crate::model::Account;
use super::{ Repository, SnapshotTable, StoreResult };

/// Порядок колонок для чтения через [`Account::from_row`].
pub const COLS: &str = "id, name, currency_id, open_date, open_sum, parent_id, COALESCE(number,''), \
                        COALESCE(bik,''), COALESCE(korr,''), COALESCE(bank,''), is_card, \
                        COALESCE(belongs_to,''), COALESCE(notes,''), accrue_interest, interest_rate, \
                        rate_period, accrue_period, COALESCE(accrue_num,'1'), COALESCE(accrue_from,''), \
                        COALESCE(accrue_to,''), COALESCE(accrue_last,''), group_id";

/// Репозиторий таблицы `accounts`.
pub struct AccountRepo;

impl Repository for AccountRepo {
    type Item = Account;

    fn list(&self, conn: &Connection) -> StoreResult<Vec<Account>> {
        let sql = format!("SELECT {COLS} FROM accounts ORDER BY name");
        let mut st = conn.prepare(&sql)?;
        st.query_map([], Account::from_row)?.collect::<Result<Vec<_>, _>>()
    }

    fn get(&self, conn: &Connection, id: i64) -> StoreResult<Option<Account>> {
        let sql = format!("SELECT {COLS} FROM accounts WHERE id = ?1");
        Ok(conn.query_row(&sql, params![id], Account::from_row).ok())
    }

    fn insert(&self, conn: &Connection, a: &Account) -> StoreResult<i64> {
        conn.execute_logged(
            "INSERT INTO accounts (name, currency_id, open_date, open_sum, parent_id, number, bik, korr, bank, \
             is_card, belongs_to, notes, accrue_interest, interest_rate, rate_period, accrue_period, accrue_num, \
             accrue_from, accrue_to, accrue_last, group_id) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21)",
            params![a.name, a.currency_id, a.open_date, a.open_sum, a.parent_id, a.number, a.bik, a.korr,
                    a.bank, a.is_card as i64, a.belongs_to, a.notes, a.accrue_interest as i64, a.interest_rate,
                    a.rate_period, a.accrue_period, a.accrue_num, a.accrue_from, a.accrue_to, a.accrue_last, a.group_id],
        )?;
        Ok(conn.last_insert_rowid())
    }

    fn update(&self, conn: &Connection, a: &Account) -> StoreResult<usize> {
        conn.execute_logged(
            "UPDATE accounts SET name=?1, currency_id=?2, open_date=?3, open_sum=?4, parent_id=?5, number=?6, \
             bik=?7, korr=?8, bank=?9, is_card=?10, belongs_to=?11, notes=?12, accrue_interest=?13, \
             interest_rate=?14, rate_period=?15, accrue_period=?16, accrue_num=?17, accrue_from=?18, \
             accrue_to=?19, accrue_last=?20, group_id=?21 WHERE id=?22",
            params![a.name, a.currency_id, a.open_date, a.open_sum, a.parent_id, a.number, a.bik, a.korr,
                    a.bank, a.is_card as i64, a.belongs_to, a.notes, a.accrue_interest as i64, a.interest_rate,
                    a.rate_period, a.accrue_period, a.accrue_num, a.accrue_from, a.accrue_to, a.accrue_last,
                    a.group_id, a.id],
        )
    }

    fn delete(&self, conn: &Connection, id: i64) -> StoreResult<usize> {
        conn.execute_logged("DELETE FROM accounts WHERE id = ?1", params![id])
    }
}

impl AccountRepo {
    /// Краткий список (id, name) по алфавиту — для комбобоксов.
    pub fn list_summaries(&self, conn: &Connection) -> StoreResult<Vec<(i64, String)>> {
        let mut st = conn.prepare("SELECT id, name FROM accounts ORDER BY name")?;
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<Vec<_>, _>>()
    }

    /// Вставка счёта из диалога «Счёт»: только базовые поля модели,
    /// остальное — по умолчанию схемы.
    pub fn insert_basic(&self, conn: &Connection, a: &Account) -> StoreResult<i64> {
        conn.execute_logged(
            "INSERT INTO accounts (name, currency_id, open_date, open_sum, parent_id) VALUES (?1,?2,?3,?4,?5)",
            params![a.name, a.currency_id, a.open_date, a.open_sum, a.parent_id],
        )?;
        Ok(conn.last_insert_rowid())
    }

    /// Обновление базовых полей счёта из диалога «Счёт» (остальные не трогает).
    pub fn update_basic(&self, conn: &Connection, a: &Account) -> StoreResult<usize> {
        conn.execute_logged(
            "UPDATE accounts SET name=?1, currency_id=?2, open_date=?3, open_sum=?4, parent_id=?5 WHERE id=?6",
            params![a.name, a.currency_id, a.open_date, a.open_sum, a.parent_id, a.id],
        )
    }
}

/// Снимок/восстановление таблицы `accounts` (механизм «Отменить»).
impl SnapshotTable for AccountRepo {
    type Row = Account;

    fn capture(&self, conn: &Connection) -> StoreResult<Vec<Account>> {
        let sql = format!("SELECT {COLS} FROM accounts ORDER BY id");
        let mut st = conn.prepare(&sql)?;
        st.query_map([], Account::from_row)?.collect::<Result<Vec<_>, _>>()
    }

    fn clear(&self, conn: &Connection) -> StoreResult<usize> {
        conn.execute_logged("DELETE FROM accounts", [])
    }

    fn restore(&self, conn: &mut Connection, rows: &[Account]) -> StoreResult<()> {
        let _ = self.clear(conn);
        if rows.is_empty() {
            return Ok(());
        }
        let tx = conn.transaction()?;
        {
            let mut st = tx.prepare(
                "INSERT INTO accounts (id, name, currency_id, open_date, open_sum, parent_id, number, bik, korr, \
                 bank, is_card, belongs_to, notes, accrue_interest, interest_rate, rate_period, accrue_period, \
                 accrue_num, accrue_from, accrue_to, accrue_last, group_id) \
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22)",
            )?;
            for r in rows {
                exec_stmt(&mut st, params![
                    r.id, r.name, r.currency_id, r.open_date, r.open_sum, r.parent_id, r.number, r.bik,
                    r.korr, r.bank, r.is_card as i64, r.belongs_to, r.notes, r.accrue_interest as i64,
                    r.interest_rate, r.rate_period, r.accrue_period, r.accrue_num, r.accrue_from,
                    r.accrue_to, r.accrue_last, r.group_id,
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    fn restore_soft(&self, conn: &mut Connection, rows: &[Account]) -> StoreResult<()> {
        self.restore(conn, rows)
    }
}
