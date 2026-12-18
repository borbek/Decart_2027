//! Декарт 2026 — долги и ссуды.
//!
//! Долг (`kind = 0`) — деньги взяли у контрагента: выдача долга это приход,
//! возврат — расход. Ссуда (`kind = 1`) — деньги дали: выдача это расход,
//! возврат — приход. Каждая запись связана с операциями через
//! `operations.debt_id`, а `debt_role` различает выдачу (0), возврат (1) и
//! начисленные проценты (2).

use chrono::NaiveDate;
use rusqlite::{params, Connection};
use crate::db::ExecLogger;
use crate::helpers::{date_to_key, date_to_rus, parse_date_rus, today_rus};

pub const KIND_DEBT: i64 = 0;
pub const KIND_LOAN: i64 = 1;

// ---------- Debt ----------
/// Долг/ссуда с рассчитанным состоянием.
#[derive(Clone)]
pub struct Debt {
    pub id: i64,
    pub kind: i64,
    pub name: String,
    pub address_id: i64,
    pub account_id: i64,
    pub currency_id: i64,
    pub sum: f64,
    pub date_from: String,
    pub date_to: String,
    pub rate: f64,
    pub rate_period: i64,
    pub warn: bool,
    pub warn_days: i64,
    pub closed: bool,
    pub notes: String,
    pub last_interest: String,
    pub paid: f64,
    pub interest_total: f64,
    pub remaining: f64,
}

// ---------- DebtSpec ----------
/// Данные формы долга/ссуды.
#[derive(Clone, Default)]
pub struct DebtSpec {
    pub id: i64,
    pub kind: i64,
    pub name: String,
    pub address_id: i64,
    pub account_id: i64,
    pub currency_id: i64,
    pub sum: f64,
    pub date_from: String,
    pub date_to: String,
    pub rate: f64,
    pub rate_period: i64,
    pub warn: bool,
    pub warn_days: i64,
    pub notes: String,
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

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

// ---------- days_between ----------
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

// ---------- category ----------
/// Системная категория по виду долга и роли операции.
fn category(conn: &Connection, kind: i64, role: i64) -> i64 {
    let (name, direction) = match (kind, role) {
        (KIND_LOAN, 0) => ("Ссуда", 1),
        (KIND_LOAN, 1) => ("Возврат ссуды", 0),
        (KIND_LOAN, _) => ("Начисление % (доход)", 0),
        (_, 1) => ("Возврат долга", 1),
        (_, 2) => ("Начисление % (расход)", 1),
        _ => ("Долг", 0),
    };
    if let Ok(id) = conn.query_row("SELECT id FROM categories WHERE name = ?1 LIMIT 1", params![name], |r| r.get(0)) {
        return id;
    }
    let _ = conn.execute_logged(
        "INSERT INTO categories (name, parent_id, direction) VALUES (?1, 0, ?2)",
        params![name, direction],
    );
    conn.last_insert_rowid()
}

// ---------- address_name ----------
fn address_name(conn: &Connection, id: i64) -> String {
    if id <= 0 {
        return String::new();
    }
    conn.query_row("SELECT name FROM addresses WHERE id = ?1", params![id], |r| r.get::<_, String>(0))
        .unwrap_or_default()
}

// ---------- ensure_categories ----------
/// Создаёт системные категории долгов и ссуд (если их ещё нет).
pub fn ensure_categories(conn: &Connection) {
    for (kind, role) in [
        (KIND_DEBT, 0), (KIND_DEBT, 1), (KIND_DEBT, 2),
        (KIND_LOAN, 0), (KIND_LOAN, 1), (KIND_LOAN, 2),
    ] {
        let _ = category(conn, kind, role);
    }
}

// ---------- paid_sum ----------
/// Сумма возвратов по долгу.
fn paid_sum(conn: &Connection, id: i64) -> f64 {
    conn.query_row(
        "SELECT COALESCE(SUM(sum),0) FROM operations WHERE debt_id = ?1 AND debt_role = 1",
        params![id],
        |r| r.get(0),
    )
    .unwrap_or(0.0)
}

// ---------- interest_sum ----------
/// Сумма начисленных процентов по долгу.
fn interest_sum(conn: &Connection, id: i64) -> f64 {
    conn.query_row(
        "SELECT COALESCE(SUM(sum),0) FROM operations WHERE debt_id = ?1 AND debt_role = 2",
        params![id],
        |r| r.get(0),
    )
    .unwrap_or(0.0)
}

// ---------- row_to_debt ----------
fn row_to_debt(conn: &Connection, r: &rusqlite::Row<'_>) -> rusqlite::Result<Debt> {
    let id: i64 = r.get(0)?;
    let sum: f64 = r.get(6)?;
    let paid = paid_sum(conn, id);
    Ok(Debt {
        id,
        kind: r.get(1)?,
        name: r.get(2)?,
        address_id: r.get(3)?,
        account_id: r.get(4)?,
        currency_id: r.get(5)?,
        sum,
        date_from: r.get(7)?,
        date_to: r.get(8)?,
        rate: r.get(9)?,
        rate_period: r.get(10)?,
        warn: r.get::<_, i64>(11)? != 0,
        warn_days: r.get(12)?,
        closed: r.get::<_, i64>(13)? != 0,
        notes: r.get(14)?,
        last_interest: r.get(15)?,
        paid,
        interest_total: interest_sum(conn, id),
        remaining: round2((sum - paid).max(0.0)),
    })
}

// ---------- list ----------
/// Все долги и ссуды: открытые сверху, затем закрытые.
pub fn list(conn: &Connection) -> Vec<Debt> {
    let Ok(mut st) = conn.prepare(
        "SELECT id, kind, name, address_id, account_id, currency_id, sum, date_from, date_to, \
                rate, rate_period, warn, warn_days, closed, notes, last_interest \
         FROM debts ORDER BY closed, date_to, name",
    ) else {
        return Vec::new();
    };
    let rows = st.query_map([], |r| row_to_debt(conn, r));
    match rows {
        Ok(iter) => iter.flatten().collect(),
        Err(_) => Vec::new(),
    }
}

// ---------- get ----------
/// Один долг по id.
pub fn get(conn: &Connection, id: i64) -> Option<Debt> {
    conn.query_row(
        "SELECT id, kind, name, address_id, account_id, currency_id, sum, date_from, date_to, \
                rate, rate_period, warn, warn_days, closed, notes, last_interest \
         FROM debts WHERE id = ?1",
        params![id],
        |r| row_to_debt(conn, r),
    )
    .ok()
}

// ---------- save ----------
/// Создаёт долг/ссуду или обновляет её описание. При создании сразу пишется
/// операция выдачи: приход для долга, расход для ссуды.
pub fn save(conn: &Connection, spec: &DebtSpec) -> Result<i64, String> {
    let kind = if spec.kind == KIND_LOAN { KIND_LOAN } else { KIND_DEBT };
    let name = if spec.name.trim().is_empty() {
        let who = address_name(conn, spec.address_id);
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
        let _ = conn.execute_logged(
            "UPDATE debts SET name=?1, address_id=?2, date_to=?3, rate=?4, rate_period=?5, \
                warn=?6, warn_days=?7, notes=?8 WHERE id=?9",
            params![
                name, spec.address_id, spec.date_to, spec.rate, spec.rate_period,
                if spec.warn { 1 } else { 0 }, warn_days, spec.notes, spec.id
            ],
        );
        return Ok(spec.id);
    }

    if spec.sum <= 0.0 {
        return Err("Сумма долга должна быть больше нуля.".into());
    }
    let mut account_id = spec.account_id;
    if account_id <= 0 {
        account_id = conn.query_row("SELECT id FROM accounts ORDER BY id LIMIT 1", [], |r| r.get(0)).unwrap_or(0);
    }
    if account_id <= 0 {
        return Err("Для долга нужен хотя бы один счёт.".into());
    }
    let mut currency_id = spec.currency_id;
    if currency_id <= 0 {
        currency_id = conn
            .query_row("SELECT currency_id FROM accounts WHERE id = ?1", params![account_id], |r| r.get(0))
            .unwrap_or_else(|_| crate::helpers::national_currency_id(conn));
    }
    let cat = category(conn, kind, 0);
    let is_income = if kind == KIND_DEBT { 1 } else { 0 };

    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    let _ = tx.execute_logged(
        "INSERT INTO debts (kind, name, address_id, account_id, currency_id, sum, date_from, date_to, \
            rate, rate_period, warn, warn_days, closed, notes, last_interest) \
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,0,?13,?7)",
        params![
            kind, name, spec.address_id, account_id, currency_id, spec.sum, date_from, spec.date_to,
            spec.rate, spec.rate_period, if spec.warn { 1 } else { 0 }, warn_days, spec.notes
        ],
    );
    let id = tx.last_insert_rowid();
    let _ = tx.execute_logged(
        "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, \
            sum, currency_id, is_income, is_confirmed, periodicity, interval, group_id, debt_id, debt_role, op_type) \
         VALUES (?1,?2,?3,0,?4,?5,?6,?7,?8,?9,1,'',0,0,?10,0,0)",
        params![
            date_from, account_id, cat, spec.address_id, name, spec.notes,
            spec.sum, currency_id, is_income, id
        ],
    );
    tx.commit().map_err(|e| e.to_string())?;
    Ok(id)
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
    let value = round2(amount.min(debt.remaining));
    if value <= 0.0 {
        return Err("Долг уже погашен.".into());
    }
    let account = if account_id > 0 { account_id } else { debt.account_id };
    let cat = category(conn, debt.kind, 1);
    let is_income = if debt.kind == KIND_LOAN { 1 } else { 0 };
    let date = if date.trim().is_empty() { today_rus() } else { date.to_string() };
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    let _ = tx.execute_logged(
        "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, \
            sum, currency_id, is_income, is_confirmed, periodicity, interval, group_id, debt_id, debt_role, op_type) \
         VALUES (?1,?2,?3,0,?4,?5,'',?6,?7,?8,1,'',0,0,?9,1,0)",
        params![date, account, cat, debt.address_id, debt.name, value, debt.currency_id, is_income, id],
    );
    if debt.remaining - value <= 0.005 {
        let _ = tx.execute_logged("UPDATE debts SET closed = 1 WHERE id = ?1", params![id]);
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
    let days = days_between(&last, date);
    if days <= 0 {
        return Ok(0.0);
    }
    let rate_year = debt.rate * rate_multiplier(debt.rate_period) / 100.0;
    let amount = if debt.remaining > 0.0 {
        round2(debt.remaining * rate_year * days as f64 / 365.0)
    } else {
        0.0
    };
    let cat = category(conn, debt.kind, 2);
    let is_income = if debt.kind == KIND_LOAN { 1 } else { 0 };
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    if amount > 0.0 {
        let _ = tx.execute_logged(
            "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, \
                sum, currency_id, is_income, is_confirmed, periodicity, interval, group_id, debt_id, debt_role, op_type) \
             VALUES (?1,?2,?3,0,?4,?5,'',?6,?7,?8,1,'',0,0,?9,2,0)",
            params![date, debt.account_id, cat, debt.address_id, debt.name, amount, debt.currency_id, is_income, id],
        );
    }
    let _ = tx.execute_logged("UPDATE debts SET last_interest = ?1 WHERE id = ?2", params![date, id]);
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
        let days = days_between(today, &d.date_to);
        if due_key < today_key {
            out.push((d.id, d.name, d.date_to, -days));
        } else if days <= d.warn_days {
            out.push((d.id, d.name, d.date_to, days));
        }
    }
    out
}

// ---------- to_date ----------
/// Нормализует дату «ДД.ММ.ГГГГ» (для подсказок); при мусоре — None.
pub fn to_date(s: &str) -> Option<String> {
    let (y, m, d) = parse_date_rus(s)?;
    Some(date_to_rus(y, m, d))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_db;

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
