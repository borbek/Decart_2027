//! Декарт 2026 — долги и ссуды.
//!
//! Долг (`kind = 0`) — деньги взяли у контрагента: выдача долга это приход,
//! возврат — расход. Ссуда (`kind = 1`) — деньги дали: выдача это расход,
//! возврат — приход. Каждая запись связана с операциями через
//! `operations.debt_id`, а `debt_role` различает выдачу (0), возврат (1) и
//! начисленные проценты (2). SQL — в [`crate::store::debts`].

use rusqlite::Connection;
use crate::helpers::{date_to_key, today_rus};
use crate::store::debts as store;

pub use crate::store::debts::{
    Debt, DebtSpec, KIND_DEBT, KIND_LOAN, ensure_categories, get, list, to_date,
};

// ---------- rate_multiplier ----------
/// Сколько раз ставка укладывается в год (для «% в месяц» — 12).
fn rate_multiplier(rate_period: i64) -> f64 {
    match rate_period {
        1 => 4.0,
        2 => 12.0,
        3 => 52.0,
        4 => 365.0,
        _ => 1.0,
    }
}

// ---------- save ----------
/// Создаёт долг/ссуду или обновляет её описание. При создании сразу пишется
/// операция выдачи: приход для долга, расход для ссуды.
pub fn save(conn: &Connection, spec: &DebtSpec) -> Result<i64, String> {
    let kind = if spec.kind == KIND_LOAN { KIND_LOAN } else { KIND_DEBT };
    let name = if spec.name.trim().is_empty() {
        let who = store::address_name(conn, spec.address_id);
        if who.is_empty() {
            if kind == KIND_LOAN { "Ссуда".to_string() } else { "Долг".to_string() }
        } else {
            format!("{} - {}", if kind == KIND_LOAN { "Ссуда" } else { "Долг" }, who)
        }
    } else {
        spec.name.trim().to_string()
    };
    let date_from = if spec.date_from.trim().is_empty() { today_rus() } else { spec.date_from.clone() };
    let warn_days = if spec.warn_days > 0 { spec.warn_days } else { 7 };

    if spec.id > 0 {
        store::update(conn, spec, &name, warn_days);
        return Ok(spec.id);
    }

    if spec.sum <= 0.0 {
        return Err("Сумма долга должна быть больше нуля.".into());
    }
    let mut account_id = spec.account_id;
    if account_id <= 0 {
        account_id = crate::store::ops::first_account_id(conn);
    }
    if account_id <= 0 {
        return Err("Для долга нужен хотя бы один счёт.".into());
    }
    let mut currency_id = spec.currency_id;
    if currency_id <= 0 {
        currency_id = crate::store::ops::account_currency_id(conn, account_id)
            .unwrap_or_else(|| crate::helpers::national_currency_id(conn));
    }
    let cat = store::system_category(conn, kind, 0);
    let is_income = if kind == KIND_DEBT { 1 } else { 0 };

    store::insert_debt(
        conn, kind, &name, spec, account_id, currency_id, &date_from, warn_days, cat, is_income,
    )
}

// ---------- repay ----------
/// Возврат части долга/ссуды. Сумма ограничивается остатком; после полного
/// возврата долг закрывается.
pub fn repay(conn: &Connection, id: i64, amount: f64, date: &str, account_id: i64) -> Result<f64, String> {
    let debt = get(conn, id).ok_or("Долг не найден.")?;
    if debt.closed {
        return Err("Долг уже закрыт.".into());
    }
    if amount <= 0.0 {
        return Err("Сумма возврата должна быть больше нуля.".into());
    }
    let value = store::round2(amount.min(debt.remaining));
    if value <= 0.0 {
        return Err("Долг уже погашен.".into());
    }
    let account = if account_id > 0 { account_id } else { debt.account_id };
    let cat = store::system_category(conn, debt.kind, 1);
    let is_income = if debt.kind == KIND_LOAN { 1 } else { 0 };
    let date = if date.trim().is_empty() { today_rus() } else { date.to_string() };
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    store::insert_debt_operation(
        &tx, &date, account, cat, debt.address_id, &debt.name, value, debt.currency_id, is_income, id, 1,
    );
    if debt.remaining - value <= 0.005 {
        store::close_debt(&tx, id);
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(value)
}

// ---------- accrue ----------
/// Начисляет проценты по долгу на дату (простые проценты по дням от остатка).
/// Возвращает сумму начисления (0, если начислять нечего).
pub fn accrue(conn: &Connection, id: i64, date: &str) -> Result<f64, String> {
    let debt = get(conn, id).ok_or("Долг не найден.")?;
    if debt.closed || debt.rate <= 0.0 {
        return Ok(0.0);
    }
    let last = if debt.last_interest.is_empty() { debt.date_from.clone() } else { debt.last_interest.clone() };
    let days = store::days_between(&last, date);
    if days <= 0 {
        return Ok(0.0);
    }
    let rate_year = debt.rate * rate_multiplier(debt.rate_period) / 100.0;
    let amount = if debt.remaining > 0.0 {
        store::round2(debt.remaining * rate_year * days as f64 / 365.0)
    } else {
        0.0
    };
    let cat = store::system_category(conn, debt.kind, 2);
    let is_income = if debt.kind == KIND_LOAN { 1 } else { 0 };
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    if amount > 0.0 {
        store::insert_debt_operation(
            &tx, date, debt.account_id, cat, debt.address_id, &debt.name, amount, debt.currency_id, is_income, id, 2,
        );
    }
    store::set_last_interest(&tx, id, date);
    tx.commit().map_err(|e| e.to_string())?;
    Ok(amount)
}

// ---------- accrue_all ----------
/// Начисляет проценты по всем открытым долгам с заданной ставкой.
/// Возвращает (число начислений, сумма).
pub fn accrue_all(conn: &Connection, today: &str) -> (usize, f64) {
    let mut count = 0;
    let mut total = 0.0;
    for d in list(conn) {
        if d.closed || d.rate <= 0.0 {
            continue;
        }
        if let Ok(v) = accrue(conn, d.id, today)
            && v > 0.0 {
                count += 1;
                total += v;
            }
    }
    (count, total)
}

// ---------- due_soon ----------
/// Открытые долги, срок возврата которых наступил или близок.
/// Возвращает (id, название, дата возврата, дней осталось).
pub fn due_soon(conn: &Connection, today: &str) -> Vec<(i64, String, String, i64)> {
    let Some(today_key) = date_to_key(today) else { return Vec::new() };
    let mut out = Vec::new();
    for d in list(conn) {
        if d.closed || !d.warn || d.date_to.trim().is_empty() {
            continue;
        }
        let Some(due_key) = date_to_key(&d.date_to) else { continue };
        let days = store::days_between(today, &d.date_to);
        if due_key < today_key {
            out.push((d.id, d.name, d.date_to, -days));
        } else if days <= d.warn_days {
            out.push((d.id, d.name, d.date_to, days));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_db;
    use rusqlite::{ params, Connection };

    fn seeded() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        init_db(&conn).unwrap();
        ensure_categories(&conn);
        conn
    }

    fn spec(kind: i64) -> DebtSpec {
        let acc: i64 = 0;
        DebtSpec {
            kind,
            name: "Долг Ивану".into(),
            address_id: 0,
            account_id: acc,
            currency_id: 0,
            sum: 100000.0,
            date_from: "01.01.2026".into(),
            date_to: "31.12.2026".into(),
            rate: 12.0,
            rate_period: 0,
            warn: true,
            warn_days: 7,
            notes: String::new(),
            id: 0,
        }
    }

    fn ops(conn: &Connection, id: i64) -> Vec<(String, f64, i64, i64)> {
        conn.prepare(
            "SELECT date, sum, is_income, debt_role FROM operations WHERE debt_id = ?1 ORDER BY date",
        )
        .unwrap()
        .query_map(params![id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .unwrap()
        .flatten()
        .collect()
    }

    #[test]
    fn debt_issue_is_income() {
        let conn = seeded();
        let id = save(&conn, &spec(KIND_DEBT)).unwrap();
        let rows = ops(&conn, id);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].2, 1, "взятый долг — приход");
        assert_eq!(rows[0].3, 0);
    }

    #[test]
    fn loan_issue_is_expense() {
        let conn = seeded();
        let id = save(&conn, &spec(KIND_LOAN)).unwrap();
        let rows = ops(&conn, id);
        assert_eq!(rows[0].2, 0, "выданная ссуда — расход");
    }

    #[test]
    fn repay_reduces_and_closes() {
        let conn = seeded();
        let id = save(&conn, &spec(KIND_DEBT)).unwrap();
        repay(&conn, id, 40000.0, "01.02.2026", 0).unwrap();
        let d = get(&conn, id).unwrap();
        assert_eq!(d.remaining, 60000.0);
        assert!(!d.closed);
        repay(&conn, id, 999999.0, "01.03.2026", 0).unwrap();
        let d = get(&conn, id).unwrap();
        assert_eq!(d.remaining, 0.0);
        assert!(d.closed);
        assert!(repay(&conn, id, 1.0, "02.03.2026", 0).is_err());
    }

    #[test]
    fn interest_is_simple_daily() {
        let conn = seeded();
        let id = save(&conn, &spec(KIND_DEBT)).unwrap();
        let v = accrue(&conn, id, "01.02.2026").unwrap();
        assert!((v - 1019.18).abs() < 0.01, "проценты за 31 день: {v}");
        // повторное начисление на ту же дату ничего не добавляет
        assert_eq!(accrue(&conn, id, "01.02.2026").unwrap(), 0.0);
        let d = get(&conn, id).unwrap();
        assert_eq!(d.interest_total, v);
        assert_eq!(d.remaining, 100000.0, "проценты не уменьшают основной долг");
    }

    #[test]
    fn loan_interest_is_income() {
        let conn = seeded();
        let id = save(&conn, &spec(KIND_LOAN)).unwrap();
        accrue(&conn, id, "01.02.2026").unwrap();
        let interest: (i64, i64) = conn
            .query_row(
                "SELECT is_income, debt_role FROM operations WHERE debt_id = ?1 AND debt_role = 2",
                params![id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(interest, (1, 2), "проценты по ссуде — приход");
    }

    #[test]
    fn due_soon_finds_approaching_debt() {
        let conn = seeded();
        let mut s = spec(KIND_DEBT);
        s.date_to = "05.02.2026".into();
        let id = save(&conn, &s).unwrap();
        let due = due_soon(&conn, "01.02.2026");
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].0, id);
        assert_eq!(due[0].3, 4);
    }

    #[test]
    fn categories_are_created_once() {
        let conn = seeded();
        for _ in 0..3 {
            ensure_categories(&conn);
        }
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM categories WHERE name IN ('Долг','Возврат долга','Начисление % (расход)','Ссуда','Возврат ссуды','Начисление % (доход)')", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 6);
    }
}
