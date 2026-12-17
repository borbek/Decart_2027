//! Слой хранения — SQL-запросы отчётов: фильтр настроек отчёта,
//! сборка WHERE и выборки данных для каждого вида отчёта.
//!
//! Агрегация в строки/столбцы диаграмм и форматирование — в адаптере
//! [`crate::reports`]; здесь только SQL и сырые данные.

use chrono::Datelike;
use rusqlite::{ Connection, ToSql };
use crate::helpers::{ date_key_sql, date_to_key, parse_f64 };
use super::StoreResult;

// ---------- ReportFilter ----------
/// Параметры отчёта в терминах колонок `operations` (без зависимостей от UI).
#[derive(Clone, Default)]
pub struct ReportFilter {
    pub from: String,
    pub to: String,
    /// Множественный выбор: пусто — критерий выключен, «a» — всё, иначе id через запятую.
    pub accounts: String,
    pub categories: String,
    pub destinations: String,
    pub addresses: String,
    pub flags: String,
    /// Одиночный выбор из старых шаблонов.
    pub account_id: i64,
    pub category_id: i64,
    pub destination_id: i64,
    pub address_id: i64,
    pub flag_id: i64,
    /// 0 — всё, 1 — расходы, 2 — доходы.
    pub direction: i32,
    pub sum_from: String,
    pub sum_to: String,
    pub include_unconfirmed: bool,
    /// Разрез графика: 0 категории, 1 назначения, 2 адресаты, 3 метки.
    pub chart_dim: i32,
    /// Период графика: 0 как в отчёте, 1 год, 2 — 12 месяцев, 3 — 6, 4 — квартал.
    pub chart_period: i32,
}

// ---------- report_where ----------
/// Собирает условия WHERE и связанные параметры по фильтрам отчёта.
pub fn report_where(d: &ReportFilter) -> (Vec<String>, Vec<Box<dyn ToSql>>) {
    let mut w = Vec::new();
    let mut values: Vec<Box<dyn ToSql>> = Vec::new();
    // Множественный выбор: пусто — критерий выключен, «a» — всё,
    // иначе список id. Старые шаблоны с одиночным id тоже поддерживаются.
    for (sel, field, legacy) in [
        (d.accounts.as_str(), "o.account_id", d.account_id),
        (d.categories.as_str(), "o.category_id", d.category_id),
        (d.destinations.as_str(), "o.destination_id", d.destination_id),
        (d.addresses.as_str(), "o.address_id", d.address_id),
    ] {
        if let Some(ids) = sel_ids(sel) {
            push_in(&mut w, &mut values, field, &ids);
        } else if legacy > 0 && sel.trim().is_empty() {
            w.push(format!("{field} = ?"));
            values.push(Box::new(legacy));
        }
    }
    if let Some(ids) = sel_ids(d.flags.as_str()) {
        let marks = vec!["?"; ids.len()].join(",");
        w.push(format!(
            "EXISTS (SELECT 1 FROM operation_flags of_ WHERE of_.operation_id = o.id AND of_.flag_id IN ({marks}))"
        ));
        for id in ids {
            values.push(Box::new(id));
        }
    } else if d.flag_id > 0 && d.flags.trim().is_empty() {
        w.push("EXISTS (SELECT 1 FROM operation_flags of_ WHERE of_.operation_id = o.id AND of_.flag_id = ?)".into());
        values.push(Box::new(d.flag_id));
    }
    // Направление: 1 — расходы, 2 — доходы (0 — всё)
    match d.direction {
        1 => w.push("o.is_income = 0".into()),
        2 => w.push("o.is_income = 1".into()),
        _ => {}
    }
    // Границы суммы
    if !d.sum_from.trim().is_empty() {
        w.push("o.sum >= ?".into());
        values.push(Box::new(parse_f64(&d.sum_from)));
    }
    if !d.sum_to.trim().is_empty() {
        w.push("o.sum <= ?".into());
        values.push(Box::new(parse_f64(&d.sum_to)));
    }
    if !d.include_unconfirmed {
        w.push("o.is_confirmed = 1".into());
    }
    if !d.from.is_empty()
        && let Some(k) = date_to_key(&d.from) {
            w.push(format!("{} >= ?", date_key_sql("o.date")));
            values.push(Box::new(k));
        }
    if !d.to.is_empty()
        && let Some(k) = date_to_key(&d.to) {
            w.push(format!("{} <= ?", date_key_sql("o.date")));
            values.push(Box::new(k));
        }
    (w, values)
}

// ---------- sel_ids ----------
/// Разбирает строку выбора: пусто — критерий выключен, «a» — выбрано всё,
/// иначе список id через запятую.
fn sel_ids(s: &str) -> Option<Vec<i64>> {
    let t = s.trim();
    if t.is_empty() || t == "a" {
        return None;
    }
    let ids: Vec<i64> = t
        .split(',')
        .filter_map(|x| x.trim().parse::<i64>().ok())
        .collect();
    if ids.is_empty() { None } else { Some(ids) }
}

// ---------- push_in ----------
/// Добавляет условие `field IN (?, …)` и его значения.
fn push_in(w: &mut Vec<String>, values: &mut Vec<Box<dyn ToSql>>, field: &str, ids: &[i64]) {
    let marks = vec!["?"; ids.len()].join(",");
    w.push(format!("{field} IN ({marks})"));
    for id in ids {
        values.push(Box::new(*id));
    }
}

// ---------- chart_range ----------
/// Диапазон дат для диаграмм: 0 — как в отчёте, 1 — текущий год,
/// 2 — последние 12 месяцев, 3 — последние 6 месяцев, 4 — текущий квартал.
pub(crate) fn chart_range(d: &ReportFilter) -> Option<(String, String)> {
    use crate::helpers::{ date_to_rus, days_in_month };
    let now = chrono::Local::now();
    match d.chart_period {
        1 => Some((date_to_rus(now.year(), 1, 1), date_to_rus(now.year(), 12, 31))),
        2 | 3 => {
            let months = if d.chart_period == 2 { 12 } else { 6 };
            let end = date_to_rus(now.year(), now.month(), now.day());
            let total = now.year() * 12 + (now.month() as i32 - 1) - (months - 1);
            let y = total.div_euclid(12);
            let m = total.rem_euclid(12) + 1;
            Some((date_to_rus(y, m as u32, 1), end))
        }
        4 => {
            let q = (now.month() - 1) / 3 * 3 + 1;
            let last = q + 2;
            let day = days_in_month(now.year(), last);
            Some((date_to_rus(now.year(), q, 1), date_to_rus(now.year(), last, day)))
        }
        _ => None,
    }
}

// ---------- chart_clause ----------
/// Условия периода диаграмм (плюс к общему фильтру отчёта).
fn chart_clause(d: &ReportFilter) -> (Vec<String>, Vec<Box<dyn ToSql>>) {
    let mut w = Vec::new();
    let mut v: Vec<Box<dyn ToSql>> = Vec::new();
    if let Some((from, to)) = chart_range(d) {
        if let Some(k) = date_to_key(&from) {
            w.push(format!("{} >= ?", date_key_sql("o.date")));
            v.push(Box::new(k));
        }
        if let Some(k) = date_to_key(&to) {
            w.push(format!("{} <= ?", date_key_sql("o.date")));
            v.push(Box::new(k));
        }
    }
    (w, v)
}

// ---------- where_sql ----------
/// Склеивает условия в строку WHERE (пустую, если условий нет).
fn where_sql(w: &[String]) -> String {
    if w.is_empty() { String::new() } else { format!("WHERE {}", w.join(" AND ")) }
}

// ---------- bind ----------
/// Значения условий как срез параметров для `query_map`.
fn bind(values: &[Box<dyn ToSql>]) -> Vec<&dyn ToSql> {
    values.iter().map(|v| v.as_ref()).collect()
}

// ---------- StatementRow ----------
/// Строка выписки по счёту.
pub struct StatementRow {
    pub date: String,
    pub contents: String,
    pub sum: f64,
    pub is_income: bool,
    pub category: String,
    pub destination: String,
    pub address: String,
}

// ---------- statement_rows ----------
/// Выписка по счёту: построчный список операций в хронологическом порядке.
pub fn statement_rows(conn: &Connection, f: &ReportFilter) -> StoreResult<Vec<StatementRow>> {
    let (w, values) = report_where(f);
    let sql = format!(
        "SELECT o.date, o.contents, o.sum, o.is_income, c.name, d.name, ad.name \
         FROM operations o \
         LEFT JOIN categories c ON c.id = o.category_id \
         LEFT JOIN destinations d ON d.id = o.destination_id \
         LEFT JOIN addresses ad ON ad.id = o.address_id {} \
         ORDER BY {}, o.id",
        where_sql(&w),
        date_key_sql("o.date")
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(bind(&values).as_slice(), |r| {
        Ok(StatementRow {
            date: r.get(0)?,
            contents: r.get(1)?,
            sum: r.get(2)?,
            is_income: r.get::<_, i64>(3)? == 1,
            category: r.get::<_, Option<String>>(4)?.unwrap_or_default(),
            destination: r.get::<_, Option<String>>(5)?.unwrap_or_default(),
            address: r.get::<_, Option<String>>(6)?.unwrap_or_default(),
        })
    })?;
    rows.collect()
}

// ---------- dynamics_rows ----------
/// Динамика операций: (ключ ГГГГММ, доходы, расходы) по месяцам.
// Ключ ГГГГММ: без года месяцы разных лет схлопывались в одну колонку.
pub fn dynamics_rows(conn: &Connection, f: &ReportFilter) -> StoreResult<Vec<(String, f64, f64)>> {
    let (mut w, mut values) = report_where(f);
    let (cw, cv) = chart_clause(f);
    w.extend(cw);
    values.extend(cv);
    let key = "(substr(o.date,7,4)||substr(o.date,4,2))";
    let sql = format!(
        "SELECT {} AS ym, \
                SUM(CASE WHEN o.is_income=1 THEN o.sum ELSE 0 END), \
                SUM(CASE WHEN o.is_income=0 THEN o.sum ELSE 0 END) \
         FROM operations o {} GROUP BY {} ORDER BY {}",
        key,
        where_sql(&w),
        key,
        key
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(bind(&values).as_slice(), |r| {
        Ok((
            r.get::<_, String>(0).unwrap_or_default(),
            r.get::<_, f64>(1).unwrap_or(0.0),
            r.get::<_, f64>(2).unwrap_or(0.0),
        ))
    })?;
    rows.collect()
}

// ---------- structure_rows ----------
/// Структура операций: (название, сумма) по разрезу графика; сначала
/// расходы, при их отсутствии — доходы.
pub fn structure_rows(conn: &Connection, f: &ReportFilter) -> StoreResult<Vec<(String, f64)>> {
    let (mut w, mut values) = report_where(f);
    let (cw, cv) = chart_clause(f);
    w.extend(cw);
    values.extend(cv);
    // Разрез диаграммы: категории, назначения, адресаты или метки.
    let (join, name_expr) = match f.chart_dim {
        1 => ("LEFT JOIN destinations x ON x.id = o.destination_id", "COALESCE(x.name,'')"),
        2 => ("LEFT JOIN addresses x ON x.id = o.address_id", "COALESCE(x.name,'')"),
        3 => (
            "JOIN operation_flags of_ ON of_.operation_id = o.id JOIN flags x ON x.id = of_.flag_id",
            "COALESCE(x.name,'')",
        ),
        _ => ("JOIN categories x ON x.id = o.category_id", "x.name"),
    };
    let read = |is_income: bool,
                w: &[String],
                values: &[Box<dyn ToSql>],
                out: &mut Vec<(String, f64)>|
     -> StoreResult<()> {
        let mut w2 = w.to_vec();
        w2.push(format!("o.is_income={}", i32::from(is_income)));
        let sql = format!(
            "SELECT {name_expr} AS nm, SUM(o.sum) AS s FROM operations o {join} WHERE {} GROUP BY nm ORDER BY s DESC",
            w2.join(" AND ")
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(bind(values).as_slice(), |r| {
            Ok((
                r.get::<_, String>(0).unwrap_or_default(),
                r.get::<_, f64>(1).unwrap_or(0.0),
            ))
        })?;
        for x in rows {
            out.push(x?);
        }
        Ok(())
    };
    let mut data: Vec<(String, f64)> = Vec::new();
    read(false, &w, &values, &mut data)?;
    if data.is_empty() {
        read(true, &w, &values, &mut data)?;
    }
    Ok(data)
}

// ---------- layout_rows ----------
/// «Раскладка»: сырые операции (дата, сумма, признак дохода) в хронологическом
/// порядке; разбиение на интервалы и градации — в адаптере.
pub fn layout_rows(conn: &Connection, f: &ReportFilter) -> StoreResult<Vec<(String, f64, i64)>> {
    let (w, values) = report_where(f);
    let sql = format!(
        "SELECT o.date, o.sum, o.is_income FROM operations o {} ORDER BY {}, o.id",
        where_sql(&w),
        date_key_sql("o.date")
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(bind(&values).as_slice(), |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, f64>(1)?, r.get::<_, i64>(2)?))
    })?;
    rows.collect()
}

// ---------- total_rows ----------
/// Общий баланс: (категория, доходы, расходы) по категориям по алфавиту.
pub fn total_rows(conn: &Connection, f: &ReportFilter) -> StoreResult<Vec<(String, f64, f64)>> {
    let (w, values) = report_where(f);
    let sql = format!(
        "SELECT c.name, \
                SUM(CASE WHEN o.is_income=1 THEN o.sum ELSE 0 END), \
                SUM(CASE WHEN o.is_income=0 THEN o.sum ELSE 0 END) \
         FROM operations o JOIN categories c ON c.id=o.category_id {} GROUP BY c.name ORDER BY c.name",
        where_sql(&w)
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(bind(&values).as_slice(), |r| {
        Ok((
            r.get::<_, String>(0).unwrap_or_default(),
            r.get::<_, f64>(1).unwrap_or(0.0),
            r.get::<_, f64>(2).unwrap_or(0.0),
        ))
    })?;
    rows.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chart_periods_cover_expected_ranges() {
        let now = chrono::Local::now();
        let year = ReportFilter { chart_period: 1, ..Default::default() };
        let (from, to) = chart_range(&year).unwrap();
        assert_eq!(from, crate::helpers::date_to_rus(now.year(), 1, 1));
        assert_eq!(to, crate::helpers::date_to_rus(now.year(), 12, 31));
        let quarter = ReportFilter { chart_period: 4, ..Default::default() };
        let (from, _) = chart_range(&quarter).unwrap();
        let month: u32 = from[3..5].parse().unwrap();
        assert!(matches!(month, 1 | 4 | 7 | 10));
        // период «как в отчёте» не добавляет собственных границ
        assert!(chart_range(&ReportFilter::default()).is_none());
    }

    #[test]
    fn multiselect_filter_builds_in_clause() {
        let d = ReportFilter { accounts: "3,7".into(), ..Default::default() };
        let (w, vals) = report_where(&d);
        assert!(w.iter().any(|c| c == "o.account_id IN (?,?)"), "{w:?}");
        assert_eq!(vals.len(), 2);
    }

    #[test]
    fn selection_all_or_empty_adds_no_clause() {
        let d = ReportFilter { accounts: "a".into(), ..Default::default() };
        let (w, _) = report_where(&d);
        assert!(!w.iter().any(|c| c.starts_with("o.account_id")), "{w:?}");
        assert!(!w.iter().any(|c| c.starts_with("o.category_id")), "{w:?}");
    }

    #[test]
    fn direction_and_sum_range_in_where() {
        let d = ReportFilter {
            direction: 2,
            sum_from: "100".into(),
            sum_to: "500".into(),
            ..Default::default()
        };
        let (w, vals) = report_where(&d);
        assert!(w.iter().any(|c| c == "o.is_income = 1"), "{w:?}");
        assert!(w.iter().any(|c| c == "o.sum >= ?"), "{w:?}");
        assert!(w.iter().any(|c| c == "o.sum <= ?"), "{w:?}");
        assert_eq!(vals.len(), 2);
    }
}
