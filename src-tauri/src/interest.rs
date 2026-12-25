//! Декарт 2026 — начисление процентов по счетам.
//!
//! У счёта заданы ставка (`interest_rate` и её база `rate_period`), период
//! начисления (`accrue_num` единиц `accrue_period`) и границы `accrue_from` /
//! `accrue_to`. Программа достраивает начисления до сегодняшней даты и пишет
//! каждое отдельной операцией-доходом. Поле `accrue_last` хранит дату
//! последнего начисления, поэтому повторный запуск ничего не дублирует.

use chrono::NaiveDate;
use rusqlite::Connection;
use crate::helpers::{ date_to_key, parse_date_rus, today_rus };
use crate::params;
use crate::periodic::add_period;
use crate::store::interest as interest_store;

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

// ---------- balance_on ----------
/// Остаток на счёт на дату: начальная сумма плюс все операции по дату включительно.
fn balance_on(conn: &Connection, acc: &interest_store::AccrualAccount, date: &str) -> f64 {
    let Some(key) = date_to_key(date) else { return acc.open_sum };
    acc.open_sum + interest_store::ops_sum_on(conn, acc.id, &key)
}

// ---------- accrue_all ----------
/// Начисляет проценты по всем счетам до даты today включительно.
/// Возвращает число созданных операций.
pub fn accrue_all(conn: &Connection, today: &str) -> usize {
    let Some(today_key) = date_to_key(today).or_else(|| date_to_key(&today_rus())) else { return 0 };
    let mark = params::get_bool(conn, "gen.msg_mark_accrual", false);
    let mark_id = params::get_int(conn, "gen.msg_mark_idx", -1);
    let category = interest_store::income_category(conn);

    let Ok(tx) = conn.unchecked_transaction() else { return 0 };
    let mut added = 0usize;
    for acc in interest_store::accounts(&tx) {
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
                if let Some(new_id) = interest_store::insert_interest_op(
                    &tx, &next, acc.id, category, amount, acc.currency_id,
                ) && mark && mark_id > 0 {
                    interest_store::add_interest_flag(&tx, new_id, mark_id);
                }
                added += 1;
            }
            interest_store::set_accrue_last(&tx, acc.id, &next);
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
    use rusqlite::params;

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
