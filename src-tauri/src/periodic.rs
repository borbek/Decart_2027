//! Декарт 2026 — материализация периодических операций.
//!
//! Периодическая операция — это шаблон с полями `periodicity` и `interval`.
//! При старте программа досоздаёт её экземпляры за прошедшие периоды, чтобы
//! в таблице появились все платежи/поступления, которые должны были пройти.
//! Экземпляры получают `series_id` шаблона, собственная периодичность у них
//! пустая — иначе каждый экземпляр стал бы новым шаблоном.

use chrono::{Datelike, Days, NaiveDate};
use rusqlite::{params, Connection};
use crate::db::ExecLogger;
use crate::helpers::{ date_to_key, date_to_rus, days_in_month, parse_date_rus, today_rus };

// Защита от лавины: очень старая ежедневная операция не должна создавать
// тысячи строк за один запуск.
const MAX_PER_SERIES: usize = 500;

// ---------- add_months ----------
/// Прибавляет месяцы к дате, подрезая день по концу месяца (31.01 + 1 мес. = 28.02).
fn add_months(base: NaiveDate, months: i32) -> Option<NaiveDate> {
    let total = base.year() * 12 + (base.month() as i32 - 1) + months;
    let y = total.div_euclid(12);
    let m = total.rem_euclid(12) + 1;
    let d = base.day().min(days_in_month(y, m as u32));
    NaiveDate::from_ymd_opt(y, m as u32, d)
}

// ---------- add_period ----------
/// Следующая дата «ДД.ММ.ГГГГ» через interval периодов указанного вида.
/// None — вид периода неизвестен или дата не разобрана.
pub fn add_period(date: &str, periodicity: &str, interval: i64) -> Option<String> {
    let (y, m, d) = parse_date_rus(date)?;
    let base = NaiveDate::from_ymd_opt(y, m, d)?;
    let step = interval.max(1);
    let next = match periodicity {
        "day" | "daily" => base.checked_add_days(Days::new(step as u64))?,
        "week" | "weekly" => base.checked_add_days(Days::new((step * 7) as u64))?,
        "month" | "monthly" => add_months(base, step as i32)?,
        "quarter" | "quarterly" => add_months(base, (step * 3) as i32)?,
        "year" | "annual" | "yearly" => add_months(base, (step * 12) as i32)?,
        _ => return None,
    };
    Some(date_to_rus(next.year(), next.month(), next.day()))
}

// ---------- Tmpl ----------
/// Шаблон периодической операции, снятый из таблицы.
struct Tmpl {
    id: i64,
    account_id: i64,
    category_id: i64,
    destination_id: i64,
    address_id: i64,
    contents: String,
    notes: String,
    sum: f64,
    currency_id: i64,
    is_income: i64,
    periodicity: String,
    interval: i64,
    seq_flag_id: i64,
    series_id: i64,
    op_type: i64,
}

// ---------- templates ----------
/// Все действующие шаблоны: периодические и не закрытые «закончить последовательность».
fn templates(conn: &Connection) -> Vec<Tmpl> {
    let Ok(mut st) = conn.prepare(
        "SELECT id, account_id, category_id, destination_id, address_id, contents, notes, \
                sum, currency_id, is_income, periodicity, interval, seq_flag_id, series_id, op_type \
         FROM operations WHERE periodicity <> '' AND seq_end = 0 ORDER BY id",
    ) else {
        return Vec::new();
    };
    let rows = st.query_map([], |r| {
        Ok(Tmpl {
            id: r.get(0)?,
            account_id: r.get(1)?,
            category_id: r.get(2)?,
            destination_id: r.get(3)?,
            address_id: r.get(4)?,
            contents: r.get(5)?,
            notes: r.get(6)?,
            sum: r.get(7)?,
            currency_id: r.get(8)?,
            is_income: r.get(9)?,
            periodicity: r.get(10)?,
            interval: r.get(11)?,
            seq_flag_id: r.get(12)?,
            series_id: r.get(13)?,
            op_type: r.get(14)?,
        })
    });
    match rows {
        Ok(iter) => iter.flatten().collect(),
        Err(_) => Vec::new(),
    }
}

// ---------- last_series_date ----------
/// Самая поздняя дата серии (шаблон + уже созданные экземпляры).
fn last_series_date(conn: &Connection, series: i64) -> Option<String> {
    conn.query_row(
        &format!(
            "SELECT date FROM operations WHERE series_id = ?1 ORDER BY {} DESC LIMIT 1",
            crate::helpers::date_key_sql("date")
        ),
        params![series],
        |r| r.get::<_, String>(0),
    )
    .ok()
}

// ---------- generate_all ----------
/// Досоздаёт экземпляры всех периодических операций до даты today включительно.
/// Возвращает число добавленных операций.
pub fn generate_all(conn: &Connection, today: &str) -> usize {
    let today_key = date_to_key(today).or_else(|| date_to_key(&today_rus()));
    let Some(today_key) = today_key else { return 0 };

    let Ok(tx) = conn.unchecked_transaction() else { return 0 };
    let mut added = 0usize;
    for t in templates(&tx) {
        let series = if t.series_id > 0 { t.series_id } else { t.id };
        if t.series_id == 0 {
            let _ = tx.execute_logged("UPDATE operations SET series_id = ?1 WHERE id = ?2", params![series, t.id]);
        }
        let Some(mut last) = last_series_date(&tx, series) else { continue };
        for _ in 0..MAX_PER_SERIES {
            let Some(next) = add_period(&last, &t.periodicity, t.interval) else { break };
            let Some(next_key) = date_to_key(&next) else { break };
            if next_key > today_key {
                break;
            }
            let Ok(_) = tx
                .execute(
                    "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, \
                        sum, currency_id, is_income, is_confirmed, periodicity, interval, group_id, seq_flag_id, seq_end, series_id, op_type) \
                     VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,1,'',0,0,0,0,?11,?12)",
                    params![
                        next, t.account_id, t.category_id, t.destination_id, t.address_id,
                        t.contents, t.notes, t.sum, t.currency_id, t.is_income, series, t.op_type
                    ],
                )
            else {
                break;
            };
            let new_id = tx.last_insert_rowid();
            if t.seq_flag_id > 0 {
                let _ = tx.execute_logged(
                    "INSERT OR IGNORE INTO operation_flags (operation_id, flag_id) VALUES (?1, ?2)",
                    params![new_id, t.seq_flag_id],
                );
            }
            added += 1;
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

    fn insert_periodic(conn: &Connection, date: &str, per: &str, interval: i64, seq_end: i64) -> i64 {
        let acc: i64 = conn.query_row("SELECT id FROM accounts LIMIT 1", [], |r| r.get(0)).unwrap();
        let cat: i64 = conn.query_row("SELECT id FROM categories LIMIT 1", [], |r| r.get(0)).unwrap();
        let cur: i64 = conn.query_row("SELECT id FROM currencies LIMIT 1", [], |r| r.get(0)).unwrap();
        conn.execute(
            "INSERT INTO operations (date, account_id, category_id, currency_id, sum, periodicity, interval, seq_end, contents) \
             VALUES (?1,?2,?3,?4,1000,?5,?6,?7,'Подписка')",
            params![date, acc, cat, cur, per, interval, seq_end],
        )
        .unwrap();
        conn.last_insert_rowid()
    }

    fn dates(conn: &Connection) -> Vec<String> {
        conn.prepare(&format!("SELECT date FROM operations ORDER BY {}", crate::helpers::date_key_sql("date")))
            .unwrap()
            .query_map([], |r| r.get::<_, String>(0))
            .unwrap()
            .flatten()
            .collect()
    }

    #[test]
    fn monthly_series_fills_until_today() {
        let conn = seeded();
        let tpl = insert_periodic(&conn, "01.01.2026", "month", 1, 0);
        let n = generate_all(&conn, "15.03.2026");
        assert_eq!(n, 2);
        assert_eq!(dates(&conn), vec!["01.01.2026", "01.02.2026", "01.03.2026"]);
        let series: i64 = conn.query_row("SELECT series_id FROM operations WHERE id = ?1", params![tpl], |r| r.get(0)).unwrap();
        assert_eq!(series, tpl);
        // экземпляры не периодические
        let per: String = conn.query_row(
            "SELECT periodicity FROM operations WHERE date = '01.02.2026'", [], |r| r.get(0)).unwrap();
        assert!(per.is_empty());
    }

    #[test]
    fn second_run_adds_nothing() {
        let conn = seeded();
        insert_periodic(&conn, "01.01.2026", "month", 1, 0);
        assert_eq!(generate_all(&conn, "15.03.2026"), 2);
        assert_eq!(generate_all(&conn, "15.03.2026"), 0);
        assert_eq!(dates(&conn).len(), 3);
    }

    #[test]
    fn finished_series_is_not_generated() {
        let conn = seeded();
        insert_periodic(&conn, "01.01.2026", "month", 1, 1);
        assert_eq!(generate_all(&conn, "15.03.2026"), 0);
    }

    #[test]
    fn month_end_is_clamped() {
        assert_eq!(add_period("31.01.2026", "month", 1).as_deref(), Some("28.02.2026"));
        assert_eq!(add_period("31.01.2026", "month", 2).as_deref(), Some("31.03.2026"));
        assert_eq!(add_period("29.02.2028", "year", 1).as_deref(), Some("28.02.2029"));
    }

    #[test]
    fn weekly_and_daily_periods() {
        assert_eq!(add_period("01.03.2026", "week", 1).as_deref(), Some("08.03.2026"));
        assert_eq!(add_period("01.03.2026", "day", 3).as_deref(), Some("04.03.2026"));
        assert_eq!(add_period("01.03.2026", "quarter", 1).as_deref(), Some("01.06.2026"));
        assert_eq!(add_period("01.03.2026", "quarterly", 2).as_deref(), Some("01.09.2026"));
    }

    #[test]
    fn unknown_period_is_ignored() {
        let conn = seeded();
        insert_periodic(&conn, "01.01.2026", "sometimes", 1, 0);
        assert_eq!(generate_all(&conn, "15.03.2026"), 0);
    }
}
