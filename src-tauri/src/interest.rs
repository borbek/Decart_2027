//! Декарт 2026 — начисление процентов по счетам.
//!
//! У счёта заданы ставка (`interest_rate` и её база `rate_period`), период
//! начисления (`accrue_num` единиц `accrue_period`) и границы `accrue_from` /
//! `accrue_to`. Программа достраивает начисления до сегодняшней даты и пишет
//! каждое отдельной операцией-доходом. Поле `accrue_last` хранит дату
//! последнего начисления, поэтому повторный запуск ничего не дублирует.

use chrono::NaiveDate;
use rusqlite::{params, Connection};
use crate::db::ExecLogger;
use crate::helpers::{ date_to_key, parse_date_rus, today_rus };
use crate::params;
use crate::periodic::add_period;

// Предел начислений на один счёт за запуск — защита от «вечного» вклада.
const MAX_PER_ACCOUNT: usize = 200;

// ---------- period_name ----------
/// Строка периода по индексу списка «год/квартал/месяц/неделя/день».
fn period_name(idx: i64) -> &'static str {
    match idx {
        1 => "quarter",
        2 => "month",
        3 => "week",
        4 => "day",
        _ => "year",
    }
}

// ---------- rate_multiplier ----------
/// Сколько раз базовая ставка укладывается в год (для «% в месяц» — 12).
fn rate_multiplier(rate_period: i64) -> f64 {
    match rate_period {
        1 => 4.0,
        2 => 12.0,
        3 => 52.0,
        4 => 365.0,
        _ => 1.0,
    }
}

// ---------- days_between ----------
/// Число дней между датами «ДД.ММ.ГГГГ» (0, если даты не разобраны).
fn days_between(from: &str, to: &str) -> i64 {
    let Some((y1, m1, d1)) = parse_date_rus(from) else { return 0 };
    let Some((y2, m2, d2)) = parse_date_rus(to) else { return 0 };
    let (Some(a), Some(b)) = (
        NaiveDate::from_ymd_opt(y1, m1, d1),
        NaiveDate::from_ymd_opt(y2, m2, d2),
    ) else {
        return 0;
    };
    (b - a).num_days().max(0)
}

// ---------- income_category ----------
/// Категория «Начисление % (доход)»; создаётся при первом использовании.
fn income_category(conn: &Connection) -> i64 {
    if let Ok(id) = conn.query_row("SELECT id FROM categories WHERE name = 'Начисление % (доход)' LIMIT 1", [], |r| r.get(0)) {
        return id;
    }
    let _ = conn.execute_logged(
        "INSERT INTO categories (name, parent_id, direction) VALUES ('Начисление % (доход)', 0, 0)",
        [],
    );
    conn.last_insert_rowid()
}

// ---------- Account ----------
/// Параметры начисления одного счёта.
struct Account {
    id: i64,
    currency_id: i64,
    open_sum: f64,
    rate: f64,
    rate_period: i64,
    accrue_num: i64,
    accrue_period: i64,
    accrue_from: String,
    accrue_to: String,
    accrue_last: String,
}

// ---------- accounts ----------
/// Счета с включённым начислением процентов и заданной ставкой.
fn accounts(conn: &Connection) -> Vec<Account> {
    let Ok(mut st) = conn.prepare(
        "SELECT id, currency_id, open_sum, interest_rate, rate_period, accrue_num, accrue_period, \
                accrue_from, accrue_to, accrue_last \
         FROM accounts WHERE accrue_interest = 1 AND interest_rate > 0 AND accrue_from <> '' ORDER BY id",
    ) else {
        return Vec::new();
    };
    let rows = st.query_map([], |r| {
        let num: String = r.get(5)?;
        Ok(Account {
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
/// Остаток на счёт на дату: начальная сумма плюс все операции по дату включительно.
fn balance_on(conn: &Connection, acc: &Account, date: &str) -> f64 {
    let Some(key) = date_to_key(date) else { return acc.open_sum };
    let ops: f64 = conn
        .query_row(
            &format!(
                "SELECT COALESCE(SUM(CASE WHEN is_income = 1 THEN sum ELSE -sum END), 0) \
                 FROM operations WHERE account_id = ?1 AND {} <= ?2",
                crate::helpers::date_key_sql("date")
            ),
            params![acc.id, key],
            |r| r.get(0),
        )
        .unwrap_or(0.0);
    acc.open_sum + ops
}

// ---------- accrue_all ----------
/// Начисляет проценты по всем счетам до даты today включительно.
/// Возвращает число созданных операций.
pub fn accrue_all(conn: &Connection, today: &str) -> usize {
    let Some(today_key) = date_to_key(today).or_else(|| date_to_key(&today_rus())) else { return 0 };
    let mark = params::get_bool(conn, "gen.msg_mark_accrual", false);
    let mark_id = params::get_int(conn, "gen.msg_mark_idx", -1);
    let category = income_category(conn);

    let Ok(tx) = conn.unchecked_transaction() else { return 0 };
    let mut added = 0usize;
    for acc in accounts(&tx) {
        let mut last = if acc.accrue_last.is_empty() {
            acc.accrue_from.clone()
        } else {
            acc.accrue_last.clone()
        };
        let to_key = if acc.accrue_to.is_empty() {
            None
        } else {
            date_to_key(&acc.accrue_to)
        };
        let unit = period_name(acc.accrue_period);
        for _ in 0..MAX_PER_ACCOUNT {
            let Some(next) = add_period(&last, unit, acc.accrue_num) else { break };
            let Some(next_key) = date_to_key(&next) else { break };
            if next_key > today_key {
                break;
            }
            if let Some(k) = &to_key
                && next_key > *k {
                    break;
                }
            let balance = balance_on(&tx, &acc, &next);
            let days = days_between(&last, &next);
            let rate_year = acc.rate * rate_multiplier(acc.rate_period) / 100.0;
            let amount = if balance > 0.0 && days > 0 {
                (balance * rate_year * days as f64 / 365.0 * 100.0).round() / 100.0
            } else {
                0.0
            };
            if amount > 0.0 {
                let _ = tx.execute_logged(
                    "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, \
                        sum, currency_id, is_income, is_confirmed, periodicity, interval, group_id, op_type) \
                     VALUES (?1,?2,?3,0,0,'Начислены проценты','',?4,?5,1,1,'',0,0,0)",
                    params![next, acc.id, category, amount, acc.currency_id],
                );
                let new_id = tx.last_insert_rowid();
                if mark && mark_id > 0 {
                    let _ = tx.execute_logged(
                        "INSERT OR IGNORE INTO operation_flags (operation_id, flag_id) VALUES (?1, ?2)",
                        params![new_id, mark_id],
                    );
                }
                added += 1;
            }
            let _ = tx.execute_logged("UPDATE accounts SET accrue_last = ?1 WHERE id = ?2", params![next, acc.id]);
            last = next;
        }
    }
    let _ = tx.commit();
    added
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_db;

    fn seeded() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        init_db(&conn).unwrap();
        conn
    }

    fn add_account(conn: &Connection, rate: f64, rate_period: i64, to: &str) -> i64 {
        let cur: i64 = conn.query_row("SELECT id FROM currencies LIMIT 1", [], |r| r.get(0)).unwrap();
        conn.execute(
            "INSERT INTO accounts (name, currency_id, open_date, open_sum, accrue_interest, interest_rate, rate_period, \
                accrue_period, accrue_num, accrue_from, accrue_to) \
             VALUES ('Вклад', ?1, '01.01.2026', 100000, 1, ?2, ?3, 2, '1', '01.01.2026', ?4)",
            params![cur, rate, rate_period, to],
        )
        .unwrap();
        conn.last_insert_rowid()
    }

    fn accruals(conn: &Connection) -> Vec<(String, f64)> {
        conn.prepare(
            "SELECT date, sum FROM operations WHERE contents = 'Начислены проценты' ORDER BY date",
        )
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .flatten()
        .collect()
    }

    #[test]
    fn monthly_accrual_uses_days() {
        let conn = seeded();
        add_account(&conn, 12.0, 0, "");
        assert_eq!(accrue_all(&conn, "15.03.2026"), 2);
        let rows = accruals(&conn);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].0, "01.02.2026");
        assert!((rows[0].1 - 1019.18).abs() < 0.01, "первое начисление: {}", rows[0].1);
        assert_eq!(rows[1].0, "01.03.2026");
        assert!((rows[1].1 - 929.93).abs() < 0.02, "второе начисление: {}", rows[1].1);
    }

    #[test]
    fn second_run_does_not_duplicate() {
        let conn = seeded();
        add_account(&conn, 12.0, 0, "");
        assert_eq!(accrue_all(&conn, "15.03.2026"), 2);
        assert_eq!(accrue_all(&conn, "15.03.2026"), 0);
        assert_eq!(accruals(&conn).len(), 2);
    }

    #[test]
    fn accrue_to_stops_the_schedule() {
        let conn = seeded();
        add_account(&conn, 12.0, 0, "01.02.2026");
        assert_eq!(accrue_all(&conn, "15.03.2026"), 1);
    }

    #[test]
    fn monthly_rate_is_converted_to_annual() {
        // 1 % в месяц = 12 % годовых
        let a = seeded();
        add_account(&a, 1.0, 2, "");
        accrue_all(&a, "01.02.2026");
        // столько же, сколько по 12 % годовых за 31 день
        let b = seeded();
        add_account(&b, 12.0, 0, "");
        accrue_all(&b, "01.02.2026");
        assert!((accruals(&a)[0].1 - accruals(&b)[0].1).abs() < 0.01);
    }

    #[test]
    fn positive_balance_is_required() {
        let conn = seeded();
        let id = add_account(&conn, 12.0, 0, "");
        conn.execute("UPDATE accounts SET open_sum = 0 WHERE id = ?1", params![id]).unwrap();
        assert_eq!(accrue_all(&conn, "15.03.2026"), 0);
        // дата последнего начисления всё равно сдвигается, чтобы не копить хвост
        let last: String = conn.query_row("SELECT accrue_last FROM accounts WHERE id = ?1", params![id], |r| r.get(0)).unwrap();
        assert!(!last.is_empty());
    }
}
