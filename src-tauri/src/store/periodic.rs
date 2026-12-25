//! Слой хранения — периодические операции: шаблоны, даты серий,
//! вставка экземпляров и меток. Арифметика периодов — в [`crate::periodic`].

use rusqlite::{ params, Connection };
use crate::db::ExecLogger;
use crate::helpers::date_key_sql;

// ---------- Tmpl ----------
/// Шаблон периодической операции, снятый из таблицы.
pub struct Tmpl {
    pub id: i64,
    pub account_id: i64,
    pub category_id: i64,
    pub destination_id: i64,
    pub address_id: i64,
    pub contents: String,
    pub notes: String,
    pub sum: f64,
    pub currency_id: i64,
    pub is_income: i64,
    pub periodicity: String,
    pub interval: i64,
    pub seq_flag_id: i64,
    pub series_id: i64,
    pub op_type: i64,
}

// ---------- templates ----------
/// Все действующие шаблоны: периодические и не закрытые «закончить последовательность».
pub fn templates(conn: &Connection) -> Vec<Tmpl> {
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
pub fn last_series_date(conn: &Connection, series: i64) -> Option<String> {
    conn.query_row(
        &format!(
            "SELECT date FROM operations WHERE series_id = ?1 ORDER BY {} DESC LIMIT 1",
            date_key_sql("date")
        ),
        params![series],
        |r| r.get::<_, String>(0),
    )
    .ok()
}

// ---------- set_series_id ----------
/// Присваивает шаблону идентификатор серии.
pub fn set_series_id(conn: &Connection, series: i64, id: i64) {
    let _ = conn.execute_logged("UPDATE operations SET series_id = ?1 WHERE id = ?2", params![series, id]);
}

// ---------- insert_instance ----------
/// Вставляет экземпляр периодической операции; ошибка — None.
#[allow(clippy::too_many_arguments)]
pub fn insert_instance(
    conn: &Connection,
    date: &str,
    t: &Tmpl,
    series: i64,
) -> Option<i64> {
    let ok = conn
        .execute(
            "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, \
                sum, currency_id, is_income, is_confirmed, periodicity, interval, group_id, seq_flag_id, seq_end, series_id, op_type) \
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,1,'',0,0,0,0,?11,?12)",
            params![
                date, t.account_id, t.category_id, t.destination_id, t.address_id,
                t.contents, t.notes, t.sum, t.currency_id, t.is_income, series, t.op_type
            ],
        )
        .ok()?;
    let _ = ok;
    Some(conn.last_insert_rowid())
}

// ---------- add_instance_flag ----------
/// Проставляет экземпляру метку последовательности.
pub fn add_instance_flag(conn: &Connection, op_id: i64, flag_id: i64) {
    let _ = conn.execute_logged(
        "INSERT OR IGNORE INTO operation_flags (operation_id, flag_id) VALUES (?1, ?2)",
        params![op_id, flag_id],
    );
}
