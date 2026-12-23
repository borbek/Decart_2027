//! Слой хранения — операции: фильтр таблицы, список операций для
//! главного окна, метки строк, балансы и справочные запросы статуса.
//!
//! Здесь только SQL и сырые данные; бегущий баланс, «Рубли» и группировка
//! детализации собираются в [`crate::services::ops`].

use rusqlite::{ params, params_from_iter, Connection, ToSql };
use crate::helpers::{ date_key_sql, date_to_key };
use super::StoreResult;

// ---------- OpFilter ----------
/// Параметры фильтра таблицы операций (в терминах колонок `operations`).
#[derive(Clone, Default)]
pub struct OpFilter {
    pub from: String,
    pub to: String,
    pub account_id: i64,
    pub category_id: i64,
    /// набор категорий (закладки «Долги»/«Ссуды»): приоритетнее `category_id`
    pub category_ids: Vec<i64>,
    pub destination_id: i64,
    pub address_id: i64,
    pub flag_id: i64,
    /// 0 — всё, 1 — доходы, 2 — расходы
    pub direction: i32,
    pub contents: String,
    // Дополнительные условия сохранённого фильтра закладки (FilterSettings).
    /// Валюта операции; 0 — любая.
    pub currency_id: i64,
    /// Ограничение по сумме включено.
    pub sum_enabled: bool,
    /// Нижняя граница суммы (если задана).
    pub sum_from: Option<f64>,
    /// Верхняя граница суммы (если задана).
    pub sum_to: Option<f64>,
    /// Тип выбранного списка: 0 счета, 1 категории, 2 назначения,
    /// 3 адреса, 4 метки.
    pub list_type: i32,
    /// Выбранные id списка (пусто — условие по списку не задано).
    pub sel_ids: Vec<i64>,
    /// «Выбрать все, за исключением» отмеченных.
    pub exclude_all: bool,
    /// Направление по дате: false — по убыванию (свежие сверху), true — по возрастанию.
    pub sort_asc: bool,
}

// ---------- op_expr_raw ----------
/// Строит условия WHERE и связанные параметры запроса по фильтру.
// Условия возвращаются отдельно от значений: значения биндятся параметрами,
// чтобы содержимое фильтра не попадало в текст SQL (инъекция/битый запрос).
pub fn op_expr_raw(f: &OpFilter) -> (Vec<String>, Vec<Box<dyn ToSql>>) {
    let mut where_clause: Vec<String> = Vec::new();
    let mut values: Vec<Box<dyn ToSql>> = Vec::new();
    if f.account_id > 0 {
        // выбранный счёт показывает и операции привязанных к нему карт
        where_clause.push(
            "(o.account_id = ? OR o.account_id IN (SELECT c.id FROM accounts c WHERE c.belongs_to = ?))".into(),
        );
        values.push(Box::new(f.account_id));
        values.push(Box::new(f.account_id.to_string()));
    }
    if !f.category_ids.is_empty() {
        // набор категорий: закладки «Долги»/«Ссуды»
        let mut ph: Vec<String> = Vec::with_capacity(f.category_ids.len());
        for id in &f.category_ids {
            ph.push("?".into());
            values.push(Box::new(*id));
        }
        where_clause.push(format!("o.category_id IN ({})", ph.join(",")));
    } else if f.category_id > 0 {
        where_clause.push("o.category_id = ?".into());
        values.push(Box::new(f.category_id));
    }
    if f.destination_id > 0 {
        where_clause.push("o.destination_id = ?".into());
        values.push(Box::new(f.destination_id));
    }
    if f.address_id > 0 {
        where_clause.push("o.address_id = ?".into());
        values.push(Box::new(f.address_id));
    }
    if f.flag_id > 0 {
        where_clause.push("EXISTS (SELECT 1 FROM operation_flags of_ WHERE of_.operation_id = o.id AND of_.flag_id = ?)".into());
        values.push(Box::new(f.flag_id));
    }
    if f.direction == 1 {
        where_clause.push("o.is_income = 1".into());
    } else if f.direction == 2 {
        where_clause.push("o.is_income = 0".into());
    }
    if !f.from.is_empty()
        && let Some(k) = date_to_key(&f.from) {
            where_clause.push(format!("{} >= ?", date_key_sql("o.date")));
            values.push(Box::new(k));
        }
    if !f.to.is_empty()
        && let Some(k) = date_to_key(&f.to) {
            where_clause.push(format!("{} <= ?", date_key_sql("o.date")));
            values.push(Box::new(k));
        }
    if !f.contents.is_empty() {
        where_clause.push("(o.contents LIKE ? OR o.notes LIKE ?)".into());
        let pattern = format!("%{}%", f.contents);
        values.push(Box::new(pattern.clone()));
        values.push(Box::new(pattern));
    }
    if f.currency_id > 0 {
        where_clause.push("o.currency_id = ?".into());
        values.push(Box::new(f.currency_id));
    }
    if f.sum_enabled {
        if let Some(v) = f.sum_from {
            where_clause.push("o.sum >= ?".into());
            values.push(Box::new(v));
        }
        if let Some(v) = f.sum_to {
            where_clause.push("o.sum <= ?".into());
            values.push(Box::new(v));
        }
    }
    if !f.sel_ids.is_empty() && (0..=4).contains(&f.list_type) {
        let mut ph: Vec<String> = Vec::with_capacity(f.sel_ids.len());
        for id in &f.sel_ids {
            ph.push("?".into());
            values.push(Box::new(*id));
        }
        let list = ph.join(",");
        let neg = if f.exclude_all { "NOT " } else { "" };
        match f.list_type {
            0 => where_clause.push(format!("o.account_id {}IN ({})", neg, list)),
            1 => where_clause.push(format!("o.category_id {}IN ({})", neg, list)),
            2 => where_clause.push(format!("o.destination_id {}IN ({})", neg, list)),
            3 => where_clause.push(format!("o.address_id {}IN ({})", neg, list)),
            4 => where_clause.push(format!(
                "{}EXISTS (SELECT 1 FROM operation_flags of_ WHERE of_.operation_id = o.id AND of_.flag_id IN ({}))",
                if f.exclude_all { "NOT " } else { "" },
                list,
            )),
            _ => {}
        }
    }
    (where_clause, values)
}

// ---------- RawOp ----------
/// Сырая строка операции для таблицы: данные из `operations` плюс имена
/// связанных записей справочников.
pub struct RawOp {
    pub id: i64,
    pub date: String,
    pub contents: String,
    pub notes: String,
    pub sum: f64,
    pub is_income: bool,
    pub is_confirmed: bool,
    pub currency_id: i64,
    pub account: String,
    pub category: String,
    pub destination: String,
    pub address: String,
    pub group_id: i64,
    /// Долг/ссуда, к которой относится операция (0 — не долговая).
    pub debt_id: i64,
    /// Роль операции в долге: 0 — выдача, 1 — возврат, 2 — проценты.
    pub debt_role: i64,
    pub to_account_id: i64,
    pub to_account_name: String,
    pub pair_id: i64,
    pub is_periodic: bool,
}

// ---------- list_ops ----------
/// Список операций по фильтру: свежие сверху (дата, затем id по убыванию).
/// При `f.sort_asc` порядок обратный (старые сверху) — список разворачивается
/// после запроса, чтобы бегущий баланс и якорь долговых групп считались по
/// обычному (от свежих) порядку.
pub fn list_ops(conn: &Connection, f: &OpFilter) -> StoreResult<Vec<RawOp>> {
    let (where_clause, values) = op_expr_raw(f);
    let where_sql = if where_clause.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", where_clause.join(" AND "))
    };
    let sql = format!(
        "SELECT o.id, o.date, o.contents, o.notes, o.sum, o.is_income, o.is_confirmed, o.currency_id, \
                a.name, c.name, d.name, ad.name, o.group_id, o.debt_id, o.debt_role, \
                o.to_account_id, a2.name, o.pair_id, (o.periodicity <> '') \
         FROM operations o \
         LEFT JOIN accounts a ON a.id = o.account_id \
         LEFT JOIN categories c ON c.id = o.category_id \
         LEFT JOIN destinations d ON d.id = o.destination_id \
         LEFT JOIN addresses ad ON ad.id = o.address_id \
         LEFT JOIN accounts a2 ON a2.id = o.to_account_id \
         {} ORDER BY {} DESC, o.id DESC",
        where_sql,
        date_key_sql("o.date")
    );
    let mut stmt = conn.prepare(&sql)?;
    let params_ref: Vec<&dyn ToSql> = values.iter().map(|v| v.as_ref()).collect();
    let rows = stmt.query_map(params_ref.as_slice(), |r| {
        Ok(RawOp {
            id: r.get(0)?,
            date: r.get(1)?,
            contents: r.get(2)?,
            notes: r.get(3)?,
            sum: r.get(4)?,
            is_income: r.get::<_, i64>(5)? == 1,
            is_confirmed: r.get::<_, i64>(6)? == 1,
            currency_id: r.get(7)?,
            account: r.get::<_, Option<String>>(8)?.unwrap_or_default(),
            category: r.get::<_, Option<String>>(9)?.unwrap_or_default(),
            destination: r.get::<_, Option<String>>(10)?.unwrap_or_default(),
            address: r.get::<_, Option<String>>(11)?.unwrap_or_default(),
            group_id: r.get::<_, i64>(12).unwrap_or(0),
            debt_id: r.get::<_, i64>(13).unwrap_or(0),
            debt_role: r.get::<_, i64>(14).unwrap_or(0),
            to_account_id: r.get::<_, i64>(15).unwrap_or(0),
            to_account_name: r.get::<_, Option<String>>(16)?.unwrap_or_default(),
            pair_id: r.get::<_, i64>(17).unwrap_or(0),
            is_periodic: r.get::<_, i64>(18).unwrap_or(0) != 0,
        })
    })?;
    let mut list: Vec<RawOp> = rows.collect::<Result<_, _>>()?;
    if f.sort_asc {
        list.reverse();
    }
    Ok(list)
}

// ---------- OpFlagRef ----------
/// Метка операции для строки таблицы: иконка и цвет.
pub struct OpFlagRef {
    pub operation_id: i64,
    pub icon: i32,
    pub color: i32,
}

// ---------- flags_for_ops ----------
/// Метки для набора операций одним запросом на пачку (чанки по 500),
/// упорядочены по операции и имени метки.
pub fn flags_for_ops(conn: &Connection, ids: &[i64]) -> StoreResult<Vec<OpFlagRef>> {
    let mut out = Vec::new();
    for chunk in ids.chunks(500) {
        let placeholders = vec!["?"; chunk.len()].join(",");
        let sql = format!(
            "SELECT of_.operation_id, fl.icon, fl.color FROM operation_flags of_ \
             JOIN flags fl ON fl.id = of_.flag_id WHERE of_.operation_id IN ({}) \
             ORDER BY of_.operation_id, fl.name",
            placeholders
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(chunk.iter()), |r| {
            Ok(OpFlagRef {
                operation_id: r.get(0)?,
                icon: r.get::<_, i64>(1)? as i32,
                color: r.get::<_, i64>(2)? as i32,
            })
        })?;
        for x in rows {
            out.push(x?);
        }
    }
    Ok(out)
}

// ---------- account_balance ----------
/// Баланс счёта вместе с привязанными картами: начальные суммы и операции
/// самого счёта плюс всё, что проведено по его картам.
pub fn account_balance(conn: &Connection, account_id: i64) -> StoreResult<f64> {
    conn.query_row(
        "SELECT COALESCE(a.open_sum, 0) \
              + COALESCE((SELECT SUM(c.open_sum) FROM accounts c WHERE c.belongs_to = CAST(a.id AS TEXT)), 0) \
              + COALESCE((SELECT SUM(CASE WHEN o.is_income = 1 THEN o.sum ELSE -o.sum END) \
                          FROM operations o WHERE o.account_id = a.id), 0) \
              + COALESCE((SELECT SUM(CASE WHEN o.is_income = 1 THEN o.sum ELSE -o.sum END) \
                          FROM operations o JOIN accounts c ON c.id = o.account_id \
                          WHERE c.belongs_to = CAST(a.id AS TEXT)), 0) \
         FROM accounts a WHERE a.id = ?1",
        params![account_id],
        |r| r.get(0),
    )
}

// ---------- account_currency_name ----------
/// Название валюты счёта.
pub fn account_currency_name(conn: &Connection, account_id: i64) -> StoreResult<String> {
    conn.query_row(
        "SELECT c.name FROM accounts a JOIN currencies c ON c.id = a.currency_id WHERE a.id = ?1",
        params![account_id],
        |r| r.get(0),
    )
}

// ---------- national_currency_name ----------
/// Название национальной валюты.
pub fn national_currency_name(conn: &Connection) -> StoreResult<String> {
    conn.query_row("SELECT c.name FROM currencies c WHERE c.is_national = 1", [], |r| r.get(0))
}

// ---------- all_ops_balance ----------
/// Суммарное сальдо всех операций в национальной валюте — для статуса без
/// выбранного счёта. Операции в других валютах пересчитываются по курсу на
/// свою дату: складывать суммы разных валют «как есть» нельзя. Операции без
/// известного курса в итог не входят.
pub fn all_ops_balance(conn: &Connection) -> StoreResult<f64> {
    let national: i64 = conn.query_row(
        "SELECT COALESCE((SELECT id FROM currencies WHERE is_national = 1 LIMIT 1), 0)",
        [],
        |r| r.get(0),
    )?;
    let rates = crate::store::rates::RateRepo.rate_table(conn)?;
    let mut st = conn.prepare("SELECT sum, is_income, currency_id, date FROM operations")?;
    let rows = st.query_map([], |r| {
        Ok((
            r.get::<_, f64>(0)?,
            r.get::<_, i64>(1)?,
            r.get::<_, i64>(2)?,
            r.get::<_, String>(3)?,
        ))
    })?;
    let mut total = 0.0;
    for (sum, is_income, currency_id, date) in rows.flatten() {
        let signed = if is_income != 0 { sum } else { -sum };
        let v = if currency_id == national {
            Some(signed)
        } else {
            crate::helpers::rub_rate_opt(&rates, currency_id, &date).map(|r| signed * r)
        };
        if let Some(v) = v {
            total += v;
        }
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_db;
    use rusqlite::params;

    /// In-memory база со счётом в национальной валюте и вторым счётом в другой.
    fn seeded() -> (Connection, i64, i64) {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        init_db(&conn).unwrap();
        let a: i64 = conn.query_row("SELECT id FROM accounts LIMIT 1", [], |r| r.get(0)).unwrap();
        let cur2: i64 = conn
            .query_row("SELECT id FROM currencies WHERE is_national = 0 ORDER BY id LIMIT 1", [], |r| r.get(0))
            .unwrap();
        conn.execute(
            "INSERT INTO accounts (name, currency_id, open_date, open_sum) VALUES ('Доллары', ?1, '01.01.2026', 0)",
            params![cur2],
        )
        .unwrap();
        let b = conn.last_insert_rowid();
        (conn, a, b)
    }

    // ---------- фильтр ----------

    #[test]
    fn account_filter_includes_cards() {
        let f = OpFilter { account_id: 7, ..Default::default() };
        let (clauses, values) = op_expr_raw(&f);
        let sql = clauses.join(" AND ");
        assert!(sql.contains("accounts c WHERE c.belongs_to"));
        assert_eq!(values.len(), 2, "id счёта и его строка для belongs_to");
    }

    fn filter_with_contents(contents: &str) -> OpFilter {
        OpFilter { contents: contents.to_string(), ..Default::default() }
    }

    #[test]
    fn contents_not_inlined_into_sql() {
        // кавычка в поиске не должна попадать в текст запроса
        let f = filter_with_contents("O'Brien");
        let (clauses, _) = op_expr_raw(&f);
        let sql = clauses.join(" AND ");
        assert!(!sql.contains("O'Brien"));
        assert!(sql.contains("o.contents LIKE ?"));
    }

    #[test]
    fn contents_bound_as_pattern() {
        let f = filter_with_contents("тест");
        let (_, values) = op_expr_raw(&f);
        assert_eq!(values.len(), 2);
        // оба значения — один и тот же шаблон с процентами
        let conn = Connection::open_in_memory().unwrap();
        let mut stmt = conn.prepare("SELECT ?1, ?2").unwrap();
        let refs: Vec<&dyn ToSql> = values.iter().map(|v| v.as_ref()).collect();
        let (p0, p1) = stmt
            .query_row(refs.as_slice(), |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
            .unwrap();
        assert_eq!(p0, "%тест%");
        assert_eq!(p1, "%тест%");
    }

    #[test]
    fn dates_compared_by_key() {
        let f = OpFilter { from: "01.01.2026".into(), to: "31.12.2026".into(), ..Default::default() };
        let (clauses, values) = op_expr_raw(&f);
        let sql = clauses.join(" AND ");
        assert!(sql.contains("substr(o.date,7,4)"));
        assert!(!sql.contains("01.01.2026"));
        assert_eq!(values.len(), 2);
    }

    #[test]
    fn empty_filter_produces_no_clauses() {
        let (clauses, values) = op_expr_raw(&OpFilter::default());
        assert!(clauses.is_empty());
        assert!(values.is_empty());
    }

    #[test]
    fn bookmark_filter_fields_build_clauses() {
        let f = OpFilter {
            currency_id: 2,
            sum_enabled: true,
            sum_from: Some(10.0),
            sum_to: Some(50.0),
            list_type: 4,
            sel_ids: vec![3, 4],
            exclude_all: true,
            ..Default::default()
        };
        let (clauses, values) = op_expr_raw(&f);
        let sql = clauses.join(" AND ");
        assert!(sql.contains("o.currency_id = ?"));
        assert!(sql.contains("o.sum >= ?"));
        assert!(sql.contains("o.sum <= ?"));
        assert!(sql.contains("NOT EXISTS"));
        assert!(!sql.contains("3,4"));
        assert_eq!(values.len(), 5);
    }

    #[test]
    fn bookmark_list_filter_uses_in_clause() {
        let f = OpFilter {
            list_type: 1,
            sel_ids: vec![5, 6],
            exclude_all: false,
            ..Default::default()
        };
        let (clauses, values) = op_expr_raw(&f);
        assert_eq!(clauses, vec!["o.category_id IN (?,?)".to_string()]);
        assert_eq!(values.len(), 2);
    }

    #[test]
    fn date_filter_matches_across_years() {
        // проверяем на реальном SQLite: ключ даёт правильный порядок между годами
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE TABLE t (date TEXT); INSERT INTO t VALUES ('31.12.2025'), ('01.01.2026');").unwrap();
        let sql = format!("SELECT COUNT(*) FROM t WHERE {} >= ?", date_key_sql("date"));
        let cnt: i64 = conn
            .query_row(&sql, params![date_to_key("01.01.2026").unwrap()], |r| r.get(0))
            .unwrap();
        assert_eq!(cnt, 1);
        let sql_desc = format!("SELECT date FROM t ORDER BY {} DESC LIMIT 1", date_key_sql("date"));
        let first: String = conn.query_row(&sql_desc, [], |r| r.get(0)).unwrap();
        assert_eq!(first, "01.01.2026");
    }

    // ---------- list_ops ----------

    #[test]
    fn list_ops_orders_by_date_desc() {
        let (conn, a, _b) = seeded();
        let cat: i64 = conn.query_row("SELECT id FROM categories LIMIT 1", [], |r| r.get(0)).unwrap();
        let cur: i64 = conn.query_row("SELECT currency_id FROM accounts WHERE id = ?1", params![a], |r| r.get(0)).unwrap();
        for (date, sum, inc) in [("02.02.2026", 10.0, 1), ("01.02.2026", 5.0, 0), ("05.02.2026", 7.0, 0)] {
            conn.execute(
                "INSERT INTO operations (date, account_id, category_id, currency_id, sum, is_income) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![date, a, cat, cur, sum, inc],
            )
            .unwrap();
        }
        let rows = list_ops(&conn, &OpFilter::default()).unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].date, "05.02.2026");
        assert_eq!(rows[2].date, "01.02.2026");
        assert!(!rows[0].is_income);
        assert!(rows[1].is_income);
    }

    #[test]
    fn list_ops_orders_asc_when_enabled() {
        let (conn, a, _b) = seeded();
        let cat: i64 = conn.query_row("SELECT id FROM categories LIMIT 1", [], |r| r.get(0)).unwrap();
        let cur: i64 = conn.query_row("SELECT currency_id FROM accounts WHERE id = ?1", params![a], |r| r.get(0)).unwrap();
        for (date, sum, inc) in [("02.02.2026", 10.0, 1), ("01.02.2026", 5.0, 0), ("05.02.2026", 7.0, 0)] {
            conn.execute(
                "INSERT INTO operations (date, account_id, category_id, currency_id, sum, is_income) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![date, a, cat, cur, sum, inc],
            )
            .unwrap();
        }
        let f = OpFilter { sort_asc: true, ..Default::default() };
        let rows = list_ops(&conn, &f).unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].date, "01.02.2026");
        assert_eq!(rows[1].date, "02.02.2026");
        assert_eq!(rows[2].date, "05.02.2026");
    }

    // ---------- account_balance ----------

    #[test]
    fn owner_balance_includes_cards() {
        let (conn, owner, _other) = seeded();
        conn.execute("UPDATE accounts SET open_sum = 100 WHERE id = ?1", params![owner]).unwrap();
        let cur: i64 = conn
            .query_row("SELECT currency_id FROM accounts WHERE id = ?1", params![owner], |r| r.get(0))
            .unwrap();
        conn.execute(
            "INSERT INTO accounts (name, currency_id, open_sum, is_card, belongs_to) VALUES ('Карта', ?1, 50, 1, ?2)",
            params![cur, owner.to_string()],
        )
        .unwrap();
        let card = conn.last_insert_rowid();
        let cat: i64 = conn.query_row("SELECT id FROM categories LIMIT 1", [], |r| r.get(0)).unwrap();
        conn.execute(
            "INSERT INTO operations (date, account_id, category_id, currency_id, sum, is_income) \
             VALUES ('01.02.2026', ?1, ?2, ?3, 20, 0)",
            params![owner, cat, cur],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO operations (date, account_id, category_id, currency_id, sum, is_income) \
             VALUES ('02.02.2026', ?1, ?2, ?3, 10, 1)",
            params![card, cat, cur],
        )
        .unwrap();
        assert!((account_balance(&conn, owner).unwrap() - 140.0).abs() < 0.001);
        assert!((account_balance(&conn, card).unwrap() - 60.0).abs() < 0.001);
    }

    /// Общее сальдо: операции в чужой валюте пересчитываются в национальную.
    #[test]
    fn all_ops_balance_converts_foreign_currency() {
        let (conn, owner, other) = seeded();
        let cur: i64 = conn
            .query_row("SELECT currency_id FROM accounts WHERE id = ?1", params![owner], |r| r.get(0))
            .unwrap();
        let foreign: i64 = conn
            .query_row("SELECT currency_id FROM accounts WHERE id = ?1", params![other], |r| r.get(0))
            .unwrap();
        conn.execute(
            "INSERT INTO rates (date, currency_id, amount, nominal) VALUES ('01.02.2026', ?1, 90, 1)",
            params![foreign],
        )
        .unwrap();
        let cat: i64 = conn.query_row("SELECT id FROM categories LIMIT 1", [], |r| r.get(0)).unwrap();
        conn.execute(
            "INSERT INTO operations (date, account_id, category_id, currency_id, sum, is_income) \
             VALUES ('01.02.2026', ?1, ?2, ?3, 100, 1)",
            params![owner, cat, cur],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO operations (date, account_id, category_id, currency_id, sum, is_income) \
             VALUES ('02.02.2026', ?1, ?2, ?3, 10, 0)",
            params![other, cat, foreign],
        )
        .unwrap();
        // 100 ₽ прихода минус 10 $ расхода по курсу 90 = −800 ₽
        assert!((all_ops_balance(&conn).unwrap() + 800.0).abs() < 0.001);
    }
}
