//! Слой хранения — долги и ссуды: SQL по таблицам `debts` и операциям
//! долгов. Бизнес-логика (проценты, возвраты) остаётся в [`crate::debts`].

use chrono::NaiveDate;
use rusqlite::{ params, Connection };
use crate::db::ExecLogger;
use crate::helpers::{ date_to_rus, parse_date_rus };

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

// ---------- round2 ----------
pub fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

// ---------- days_between ----------
/// Число дней между датами «ДД.ММ.ГГГГ» (не меньше нуля).
pub fn days_between(from: &str, to: &str) -> i64 {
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

// ---------- to_date ----------
/// Нормализует дату «ДД.ММ.ГГГГ»; при мусоре — None.
pub fn to_date(s: &str) -> Option<String> {
    let (y, m, d) = parse_date_rus(s)?;
    Some(date_to_rus(y, m, d))
}

// ---------- category_id_by_name ----------
/// id категории по имени; если её нет — создаёт и возвращает id.
pub fn category_id_by_name(conn: &Connection, name: &str) -> i64 {
    conn.query_row("SELECT id FROM categories WHERE name = ?1 LIMIT 1", params![name], |r| r.get(0))
        .unwrap_or(0)
}

// ---------- ensure_category ----------
/// Создаёт категорию, если её ещё нет; возвращает id существующей/новой.
pub fn ensure_category(conn: &Connection, name: &str, direction: i64) -> i64 {
    if let Ok(id) = conn.query_row("SELECT id FROM categories WHERE name = ?1 LIMIT 1", params![name], |r| r.get(0)) {
        return id;
    }
    let _ = conn.execute_logged(
        "INSERT INTO categories (name, parent_id, direction) VALUES (?1, 0, ?2)",
        params![name, direction],
    );
    conn.last_insert_rowid()
}

// ---------- system_category ----------
/// Системная категория по виду долга и роли операции.
pub fn system_category(conn: &Connection, kind: i64, role: i64) -> i64 {
    let (name, direction) = match (kind, role) {
        (KIND_LOAN, 0) => ("Ссуда", 1),
        (KIND_LOAN, 1) => ("Возврат ссуды", 0),
        (KIND_LOAN, _) => ("Начисление % (доход)", 0),
        (_, 1) => ("Возврат долга", 1),
        (_, 2) => ("Начисление % (расход)", 1),
        _ => ("Долг", 0),
    };
    ensure_category(conn, name, direction)
}

// ---------- ensure_categories ----------
/// Создаёт системные категории долгов и ссуд (если их ещё нет).
pub fn ensure_categories(conn: &Connection) {
    for (kind, role) in [
        (KIND_DEBT, 0), (KIND_DEBT, 1), (KIND_DEBT, 2),
        (KIND_LOAN, 0), (KIND_LOAN, 1), (KIND_LOAN, 2),
    ] {
        let _ = system_category(conn, kind, role);
    }
}

// ---------- address_name ----------
/// Название адресата по id (пустая строка, если не найден).
pub fn address_name(conn: &Connection, id: i64) -> String {
    if id <= 0 {
        return String::new();
    }
    conn.query_row("SELECT name FROM addresses WHERE id = ?1", params![id], |r| r.get::<_, String>(0))
        .unwrap_or_default()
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

// ---------- update ----------
/// Обновляет описание долга/ссуды.
pub fn update(conn: &Connection, spec: &DebtSpec, name: &str, warn_days: i64) {
    let _ = conn.execute_logged(
        "UPDATE debts SET name=?1, address_id=?2, date_to=?3, rate=?4, rate_period=?5, \
            warn=?6, warn_days=?7, notes=?8 WHERE id=?9",
        params![
            name, spec.address_id, spec.date_to, spec.rate, spec.rate_period,
            if spec.warn { 1 } else { 0 }, warn_days, spec.notes, spec.id
        ],
    );
}

// ---------- insert ----------
/// Создаёт запись долга и операцию выдачи в одной транзакции.
/// Возвращает id долга.
#[allow(clippy::too_many_arguments)]
pub fn insert_debt(
    conn: &Connection,
    kind: i64,
    name: &str,
    spec: &DebtSpec,
    account_id: i64,
    currency_id: i64,
    date_from: &str,
    warn_days: i64,
    category_id: i64,
    is_income: i64,
) -> Result<i64, String> {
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
            date_from, account_id, category_id, spec.address_id, name, spec.notes,
            spec.sum, currency_id, is_income, id
        ],
    );
    tx.commit().map_err(|e| e.to_string())?;
    Ok(id)
}

// ---------- insert_debt_operation ----------
/// Пишет операцию возврата (role=1) или начисления процентов (role=2).
#[allow(clippy::too_many_arguments)]
pub fn insert_debt_operation(
    tx: &Connection,
    date: &str,
    account_id: i64,
    category_id: i64,
    address_id: i64,
    contents: &str,
    sum: f64,
    currency_id: i64,
    is_income: i64,
    debt_id: i64,
    role: i64,
) {
    let _ = tx.execute_logged(
        "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, \
            sum, currency_id, is_income, is_confirmed, periodicity, interval, group_id, debt_id, debt_role, op_type) \
         VALUES (?1,?2,?3,0,?4,?5,'',?6,?7,?8,1,'',0,0,?9,?10,0)",
        params![date, account_id, category_id, address_id, contents, sum, currency_id, is_income, debt_id, role],
    );
}

// ---------- close_debt ----------
/// Закрывает долг.
pub fn close_debt(conn: &Connection, id: i64) {
    let _ = conn.execute_logged("UPDATE debts SET closed = 1 WHERE id = ?1", params![id]);
}

// ---------- set_last_interest ----------
/// Запоминает дату последнего начисления процентов.
pub fn set_last_interest(conn: &Connection, id: i64, date: &str) {
    let _ = conn.execute_logged("UPDATE debts SET last_interest = ?1 WHERE id = ?2", params![date, id]);
}
