//! Слой хранения — начисление процентов по счетам: параметры счетов,
//! остаток на дату, запись операций начисления и даты последнего начисления.

use rusqlite::{ params, Connection };
use crate::db::ExecLogger;
use crate::helpers::date_key_sql;

// ---------- AccrualAccount ----------
/// Параметры начисления одного счёта.
pub struct AccrualAccount {
    pub id: i64,
    pub currency_id: i64,
    pub open_sum: f64,
    pub rate: f64,
    pub rate_period: i64,
    pub accrue_num: i64,
    pub accrue_period: i64,
    pub accrue_from: String,
    pub accrue_to: String,
    pub accrue_last: String,
}

// ---------- accounts ----------
/// Счета с включённым начислением процентов и заданной ставкой.
pub fn accounts(conn: &Connection) -> Vec<AccrualAccount> {
    let Ok(mut st) = conn.prepare(
        "SELECT id, currency_id, open_sum, interest_rate, rate_period, accrue_num, accrue_period, \
                accrue_from, accrue_to, accrue_last \
         FROM accounts WHERE accrue_interest = 1 AND interest_rate > 0 AND accrue_from <> '' ORDER BY id",
    ) else {
        return Vec::new();
    };
    let rows = st.query_map([], |r| {
        let num: String = r.get(5)?;
        Ok(AccrualAccount {
            id: r.get(0)?,
            currency_id: r.get(1)?,
            open_sum: r.get(2)?,
            rate: r.get(3)?,
            rate_period: r.get(4)?,
            accrue_num: num.trim().parse().unwrap_or(1),
            accrue_period: r.get(6)?,
            accrue_from: r.get(7)?,
            accrue_to: r.get(8)?,
            accrue_last: r.get(9)?,
        })
    });
    match rows {
        Ok(iter) => iter.flatten().collect(),
        Err(_) => Vec::new(),
    }
}

// ---------- balance_on ----------
/// Сумма операций по счёту на дату (ключ ГГГГММДД) со знаком направления.
pub fn ops_sum_on(conn: &Connection, account_id: i64, date_key: &str) -> f64 {
    conn.query_row(
        &format!(
            "SELECT COALESCE(SUM(CASE WHEN is_income = 1 THEN sum ELSE -sum END), 0) \
             FROM operations WHERE account_id = ?1 AND {} <= ?2",
            date_key_sql("date")
        ),
        params![account_id, date_key],
        |r| r.get(0),
    )
    .unwrap_or(0.0)
}

// ---------- income_category ----------
/// id категории «Начисление % (доход)» (создаёт при отсутствии).
pub fn income_category(conn: &Connection) -> i64 {
    crate::store::debts::ensure_category(conn, "Начисление % (доход)", 0)
}

// ---------- insert_interest_op ----------
/// Записывает операцию начисления процентов; возвращает id.
pub fn insert_interest_op(
    conn: &Connection,
    date: &str,
    account_id: i64,
    category_id: i64,
    amount: f64,
    currency_id: i64,
) -> Option<i64> {
    conn.execute_logged(
        "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, \
            sum, currency_id, is_income, is_confirmed, periodicity, interval, group_id, op_type) \
         VALUES (?1,?2,?3,0,0,'Начислены проценты','',?4,?5,1,1,'',0,0,0)",
        params![date, account_id, category_id, amount, currency_id],
    )
    .ok()?;
    Some(conn.last_insert_rowid())
}

// ---------- add_interest_flag ----------
/// Проставляет метку начислению процентов.
pub fn add_interest_flag(conn: &Connection, op_id: i64, flag_id: i64) {
    let _ = conn.execute_logged(
        "INSERT OR IGNORE INTO operation_flags (operation_id, flag_id) VALUES (?1, ?2)",
        params![op_id, flag_id],
    );
}

// ---------- set_accrue_last ----------
/// Сохраняет дату последнего начисления по счёту.
pub fn set_accrue_last(conn: &Connection, account_id: i64, date: &str) {
    let _ = conn.execute_logged(
        "UPDATE accounts SET accrue_last = ?1 WHERE id = ?2",
        params![date, account_id],
    );
}
