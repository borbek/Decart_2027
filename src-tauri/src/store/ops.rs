//! Слой хранения — операции: фильтр таблицы, список операций для
//! главного окна, метки строк, балансы и справочные запросы статуса.
//!
//! Здесь только SQL и сырые данные; бегущий баланс, «Рубли» и группировка
//! детализации собираются в [`crate::services::ops`].

use rusqlite::{ params, params_from_iter, Connection, ToSql };
use crate::db::ExecLogger;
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

// ---------------------------------------------------------------------------
// Операции: снимки, сохранение, переводы, детализация, метки
// ---------------------------------------------------------------------------

// ---------- OpClip ----------
/// Снимок операции для буфера обмена («Вырезать»/«Скопировать»).
#[derive(Clone, Default)]
pub struct OpClip {
    pub date: String,
    pub account_id: i64,
    pub category_id: i64,
    pub destination_id: i64,
    pub address_id: i64,
    pub contents: String,
    pub notes: String,
    pub sum: f64,
    pub currency_id: i64,
    pub is_income: i64,
    pub flags: Vec<i64>,
}

// ---------- clip_get ----------
/// Читает операцию для буфера обмена вместе с её метками.
pub fn clip_get(conn: &Connection, id: i64) -> Option<OpClip> {
    let mut c = conn.query_row(
        "SELECT date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income \
         FROM operations WHERE id = ?1",
        params![id],
        |r| {
            Ok(OpClip {
                date: r.get(0)?,
                account_id: r.get(1)?,
                category_id: r.get(2)?,
                destination_id: r.get(3)?,
                address_id: r.get(4)?,
                contents: r.get(5)?,
                notes: r.get(6)?,
                sum: r.get(7)?,
                currency_id: r.get(8)?,
                is_income: r.get(9)?,
                flags: Vec::new(),
            })
        },
    ).ok()?;
    c.flags = op_flag_ids(conn, id);
    Some(c)
}

// ---------- clip_insert ----------
/// Вставляет копию операции из буфера обмена с её метками.
pub fn clip_insert(conn: &Connection, c: &OpClip) -> StoreResult<i64> {
    let tx = conn.unchecked_transaction()?;
    tx.execute_logged(
        "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income, is_confirmed, periodicity, interval, group_id, op_type) \
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,1,'',0,0,0)",
        params![
            c.date, c.account_id, c.category_id, c.destination_id, c.address_id,
            c.contents, c.notes, c.sum, c.currency_id, c.is_income
        ],
    )?;
    let id = tx.last_insert_rowid();
    for f in &c.flags {
        let _ = tx.execute_logged(
            "INSERT OR IGNORE INTO operation_flags (operation_id, flag_id) VALUES (?1, ?2)",
            params![id, f],
        );
    }
    tx.commit()?;
    Ok(id)
}

// ---------- delete_op_group ----------
/// Удаляет все операции группы детализации.
pub fn delete_op_group(conn: &Connection, group_id: i64) {
    let _ = conn.execute_logged("DELETE FROM operations WHERE group_id = ?1", params![group_id]);
}

// ---------- delete_op ----------
/// Удаляет операцию по id.
pub fn delete_op(conn: &Connection, id: i64) {
    let _ = conn.execute_logged("DELETE FROM operations WHERE id = ?1", params![id]);
}

// ---------- delete_ops ----------
/// Удаляет две операции (перевод вместе с парной).
pub fn delete_ops(conn: &Connection, a: i64, b: i64) {
    let _ = conn.execute_logged("DELETE FROM operations WHERE id IN (?1, ?2)", params![a, b]);
}

// ---------- op_pair_id ----------
/// id парной операции перевода (0 — нет пары).
pub fn op_pair_id(conn: &Connection, id: i64) -> i64 {
    conn.query_row("SELECT pair_id FROM operations WHERE id = ?1", params![id], |r| r.get(0))
        .unwrap_or(0)
}

// ---------- first_account_id ----------
/// id первого счёта (0 — счетов нет).
pub fn first_account_id(conn: &Connection) -> i64 {
    conn.query_row("SELECT id FROM accounts ORDER BY id LIMIT 1", [], |r| r.get(0)).unwrap_or(0)
}

// ---------- other_account_id ----------
/// id первого счёта, отличного от указанного (0 — другого нет).
pub fn other_account_id(conn: &Connection, not_id: i64) -> i64 {
    conn.query_row("SELECT id FROM accounts WHERE id <> ?1 ORDER BY id LIMIT 1", params![not_id], |r| r.get(0))
        .unwrap_or(0)
}

// ---------- account_currency_id ----------
/// Валюта счёта (None — счёта нет).
pub fn account_currency_id(conn: &Connection, account_id: i64) -> Option<i64> {
    conn.query_row("SELECT currency_id FROM accounts WHERE id = ?1", params![account_id], |r| r.get(0)).ok()
}

// ---------- account_currency ----------
/// Валюта счёта; для отсутствующего счёта — национальная.
pub fn account_currency(conn: &Connection, account_id: i64) -> i64 {
    account_currency_id(conn, account_id)
        .unwrap_or_else(|| crate::store::refs::national_currency_id(conn))
}

// ---------- first_category_id ----------
/// id первой категории (0 — категорий нет).
pub fn first_category_id(conn: &Connection) -> i64 {
    conn.query_row("SELECT id FROM categories ORDER BY id LIMIT 1", [], |r| r.get(0)).unwrap_or(0)
}

// ---------- OpDraftRow ----------
/// Поля операции для диалога редактирования.
#[derive(Default)]
pub struct OpDraftRow {
    pub id: i64,
    pub account_id: i64,
    pub date: String,
    pub contents: String,
    pub notes: String,
    pub sum: f64,
    pub currency_id: i64,
    pub category_id: i64,
    pub destination_id: i64,
    pub address_id: i64,
    pub is_income: i64,
    pub periodicity: String,
    pub interval: i64,
    pub to_account_id: i64,
}

// ---------- draft_row ----------
/// Читает строку операции для драфта диалога.
pub fn draft_row(conn: &Connection, id: i64) -> Option<OpDraftRow> {
    conn.query_row(
        "SELECT id, account_id, date, contents, notes, sum, currency_id, category_id, destination_id, address_id, is_income, is_confirmed, periodicity, interval, to_account_id FROM operations WHERE id = ?1",
        params![id],
        |r| {
            Ok(OpDraftRow {
                id: r.get(0)?,
                account_id: r.get(1)?,
                date: r.get(2)?,
                contents: r.get(3)?,
                notes: r.get(4)?,
                sum: r.get(5)?,
                currency_id: r.get(6)?,
                category_id: r.get(7)?,
                destination_id: r.get(8)?,
                address_id: r.get(9)?,
                is_income: r.get(10)?,
                periodicity: r.get(12)?,
                interval: r.get(13)?,
                to_account_id: r.get(14)?,
            })
        },
    )
    .ok()
}

// ---------- pair_sum ----------
/// Сумма парной операции перевода (для восстановления курса).
pub fn pair_sum(conn: &Connection, id: i64) -> Option<f64> {
    conn.query_row("SELECT sum FROM operations WHERE pair_id = ?1 LIMIT 1", params![id], |r| r.get(0)).ok()
}

// ---------- save_rate ----------
/// Записывает курс перевода в таблицу rates, если одна из валют национальная.
pub fn save_rate(conn: &Connection, date: &str, cur_from: i64, cur_to: i64, sum: f64, target_sum: f64) {
    let national = crate::store::refs::national_currency_id(conn);
    let (cur, amount) = if cur_from == national && cur_to != national {
        (cur_to, sum / target_sum)
    } else if cur_to == national && cur_from != national {
        (cur_from, target_sum / sum)
    } else {
        return;
    };
    if amount <= 0.0 {
        return;
    }
    let existing: Option<i64> = conn
        .query_row(
            "SELECT id FROM rates WHERE currency_id = ?1 AND date = ?2 LIMIT 1",
            params![cur, date],
            |r| r.get(0),
        )
        .ok();
    match existing {
        Some(id) => {
            let _ = conn.execute_logged("UPDATE rates SET amount = ?1, nominal = 1 WHERE id = ?2", params![amount, id]);
        }
        None => {
            let _ = conn.execute_logged(
                "INSERT INTO rates (date, currency_id, amount, nominal) VALUES (?1, ?2, ?3, 1)",
                params![date, cur, amount],
            );
        }
    }
}

// ---------- round2 ----------
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

// ---------- create_transfer_pair ----------
/// Создаёт две связанные операции перевода: расход на счёте-источнике и
/// приход на счёте-получателе. replace_id — операция, которую заменяем
/// (правка перевода): её пара тоже удаляется.
#[allow(clippy::too_many_arguments)]
pub fn create_transfer_pair(
    conn: &Connection,
    date: &str,
    from: i64,
    to: i64,
    sum: f64,
    rate: f64,
    category_id: i64,
    destination_id: i64,
    address_id: i64,
    contents: &str,
    notes: &str,
    flags: &[i64],
    replace_id: i64,
) -> Result<(i64, i64), String> {
    if from <= 0 || to <= 0 {
        return Err("Выберите счёт-источник и счёт-получатель.".into());
    }
    if from == to {
        return Err("Счёт-источник и счёт-получатель совпадают.".into());
    }
    if sum <= 0.0 {
        return Err("Сумма перевода должна быть больше нуля.".into());
    }
    let cur_from = account_currency(conn, from);
    let cur_to = account_currency(conn, to);
    let rate = if rate > 0.0 { rate } else { 1.0 };
    let target_sum = if cur_from == cur_to { sum } else { round2(sum * rate) };

    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    if replace_id > 0 {
        let pair = op_pair_id(&tx, replace_id);
        delete_op(&tx, replace_id);
        if pair > 0 {
            delete_op(&tx, pair);
        }
    }
    let src_cat = if category_id > 0 { category_id } else { blank_category_id(&tx) };
    // Для перевода со счета приходная сторона получает категорию "Приход со счета".
    let src_cat_name = category_name(&tx, src_cat);
    let dst_cat = if src_cat_name == "Перевод со счета" {
        category_id_by_name(&tx, "Приход со счета").unwrap_or(src_cat)
    } else {
        src_cat
    };
    let text = if contents.trim().is_empty() { "Перевод" } else { contents };

    let _ = tx.execute_logged(
        "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, \
            is_income, is_confirmed, periodicity, interval, group_id, to_account_id, op_type) \
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,0,1,'',0,0,?10,0)",
        params![date, from, src_cat, destination_id, address_id, text, notes, sum, cur_from, to],
    );
    let src_id = tx.last_insert_rowid();
    let _ = tx.execute_logged(
        "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, \
            is_income, is_confirmed, periodicity, interval, group_id, to_account_id, pair_id, op_type) \
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,1,1,'',0,0,?10,?11,0)",
        params![date, to, dst_cat, destination_id, address_id, text, notes, target_sum, cur_to, from, src_id],
    );
    let dst_id = tx.last_insert_rowid();
    let _ = tx.execute_logged("UPDATE operations SET pair_id = ?1 WHERE id = ?2", params![dst_id, src_id]);
    for k in flags {
        for op in [src_id, dst_id] {
            let _ = tx.execute_logged(
                "INSERT OR IGNORE INTO operation_flags (operation_id, flag_id) VALUES (?1, ?2)",
                params![op, k],
            );
        }
    }
    save_rate(&tx, date, cur_from, cur_to, sum, target_sum);
    tx.commit().map_err(|e| e.to_string())?;
    Ok((src_id, dst_id))
}

// ---------- OpSaveRow ----------
/// Поля операции при сохранении из диалога.
pub struct OpSaveRow {
    pub date: String,
    pub account_id: i64,
    pub category_id: i64,
    pub destination_id: i64,
    pub address_id: i64,
    pub contents: String,
    pub notes: String,
    pub sum: f64,
    pub currency_id: i64,
    pub is_income: bool,
    pub periodicity: String,
    pub interval: i64,
    pub flags: Vec<i64>,
}

// ---------- save_op_row ----------
/// Сохраняет операцию (id=0 — вставка, иначе обновление) вместе с метками.
/// Возвращает id новой операции или 0 при обновлении.
pub fn save_op_row(conn: &Connection, id: i64, r: &OpSaveRow) -> StoreResult<i64> {
    let tx = conn.unchecked_transaction()?;
    let result_id;
    if id == 0 {
        tx.execute_logged(
            "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income, is_confirmed, periodicity, interval, op_type) \
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
            params![
                r.date, r.account_id, r.category_id, r.destination_id, r.address_id,
                r.contents, r.notes, r.sum, r.currency_id, r.is_income as i64, 1,
                r.periodicity, r.interval, 0
            ],
        )?;
        result_id = tx.last_insert_rowid();
        for k in &r.flags {
            let _ = tx.execute_logged("INSERT INTO operation_flags (operation_id, flag_id) VALUES (?1,?2)", params![result_id, k]);
        }
    } else {
        tx.execute_logged(
            "UPDATE operations SET date=?1, account_id=?2, category_id=?3, destination_id=?4, address_id=?5, contents=?6, notes=?7, sum=?8, currency_id=?9, is_income=?10, periodicity=?11, interval=?12 WHERE id=?13",
            params![
                r.date, r.account_id, r.category_id, r.destination_id, r.address_id,
                r.contents, r.notes, r.sum, r.currency_id, r.is_income as i64,
                r.periodicity, r.interval, id
            ],
        )?;
        let _ = tx.execute_logged("DELETE FROM operation_flags WHERE operation_id = ?1", params![id]);
        for k in &r.flags {
            let _ = tx.execute_logged("INSERT INTO operation_flags (operation_id, flag_id) VALUES (?1,?2)", params![id, k]);
        }
        result_id = 0;
    }
    tx.commit()?;
    Ok(result_id)
}

// ---------- op_flag_ids ----------
/// id меток операции.
pub fn op_flag_ids(conn: &Connection, op_id: i64) -> Vec<i64> {
    let Ok(mut st) = conn.prepare("SELECT flag_id FROM operation_flags WHERE operation_id = ?1") else {
        return Vec::new();
    };
    let Ok(rows) = st.query_map(params![op_id], |r| r.get::<_, i64>(0)) else {
        return Vec::new();
    };
    rows.flatten().collect()
}

// ---------- replace_op_flags ----------
/// Заменяет набор меток операции в одной транзакции.
pub fn replace_op_flags(conn: &Connection, op_id: i64, keys: &[i64]) {
    if let Ok(tx) = conn.unchecked_transaction() {
        let _ = tx.execute_logged("DELETE FROM operation_flags WHERE operation_id = ?1", params![op_id]);
        for k in keys {
            let _ = tx.execute_logged(
                "INSERT INTO operation_flags (operation_id, flag_id) VALUES (?1,?2)",
                params![op_id, k],
            );
        }
        let _ = tx.commit();
    }
}

// ---------- head_first_member ----------
/// id первой операции группы детализации.
pub fn head_first_member(conn: &Connection, group_id: i64) -> Option<i64> {
    conn.query_row(
        "SELECT id FROM operations WHERE group_id = ?1 ORDER BY id LIMIT 1",
        params![group_id],
        |r| r.get::<_, i64>(0),
    )
    .ok()
}

// ---------- OpPropsRow ----------
/// Данные окна «Свойства операции».
#[derive(Default)]
pub struct OpPropsRow {
    pub date: String,
    pub category: String,
    pub address: String,
    pub destination: String,
    pub periodicity: String,
    pub interval: i64,
    pub seq_flag_id: i64,
    pub seq_end: i64,
}

// ---------- op_props_row ----------
/// Читает данные свойств операции (подписи, периодичность, последовательность).
pub fn op_props_row(conn: &Connection, id: i64) -> Option<OpPropsRow> {
    let (date, category, address, destination) = conn
        .query_row(
            "SELECT o.date, COALESCE(c.name,''), COALESCE(ad.name,''), COALESCE(d.name,'') \
             FROM operations o \
             LEFT JOIN categories c ON c.id = o.category_id \
             LEFT JOIN addresses ad ON ad.id = o.address_id \
             LEFT JOIN destinations d ON d.id = o.destination_id WHERE o.id = ?1",
            params![id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?)),
        )
        .ok()?;
    let (periodicity, interval, seq_flag_id, seq_end) = conn
        .query_row(
            "SELECT periodicity, interval, seq_flag_id, seq_end FROM operations WHERE id = ?1",
            params![id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?, r.get::<_, i64>(3)?)),
        )
        .unwrap_or_default();
    Some(OpPropsRow { date, category, address, destination, periodicity, interval, seq_flag_id, seq_end })
}

// ---------- save_op_props ----------
/// Сохраняет свойства операции: периодичность и метки одной транзакцией.
pub fn save_op_props(conn: &Connection, id: i64, periodicity: &str, interval: i64, seq_flag: i64, seq_end: i64, keys: &[i64]) {
    if let Ok(tx) = conn.unchecked_transaction() {
        let _ = tx.execute_logged("DELETE FROM operation_flags WHERE operation_id = ?1", params![id]);
        for k in keys {
            let _ = tx.execute_logged(
                "INSERT INTO operation_flags (operation_id, flag_id) VALUES (?1,?2)",
                params![id, k],
            );
        }
        let _ = tx.execute_logged(
            "UPDATE operations SET periodicity = ?1, interval = ?2, seq_flag_id = ?3, seq_end = ?4 WHERE id = ?5",
            params![periodicity, interval, seq_flag, seq_end, id],
        );
        let _ = tx.commit();
    }
}

// ---------- category_id_by_name ----------
/// id категории по имени.
pub fn category_id_by_name(conn: &Connection, name: &str) -> Option<i64> {
    conn.query_row("SELECT id FROM categories WHERE name = ?1 LIMIT 1", params![name], |r| r.get(0)).ok()
}

// ---------- category_name ----------
/// Название категории по id (пустая строка, если не найдена).
pub fn category_name(conn: &Connection, id: i64) -> String {
    conn.query_row("SELECT name FROM categories WHERE id = ?1", params![id], |r| r.get(0)).unwrap_or_default()
}

// ---------- op_category_name ----------
/// Название категории операции.
pub fn op_category_name(conn: &Connection, id: i64) -> String {
    conn.query_row(
        "SELECT COALESCE(c.name, '') FROM operations o LEFT JOIN categories c ON c.id = o.category_id WHERE o.id = ?1",
        params![id],
        |r| r.get(0),
    )
    .unwrap_or_default()
}

// ---------- blank_category_id ----------
/// Служебная пустая категория: у операции обязателен внешний ключ на
/// категорию, а в таблице новая строка должна выглядеть пустой.
pub fn blank_category_id(conn: &Connection) -> i64 {
    if let Ok(id) = conn.query_row("SELECT id FROM categories WHERE name = '' LIMIT 1", [], |r| r.get::<_, i64>(0)) {
        return id;
    }
    let _ = conn.execute_logged(
        "INSERT INTO categories (name, parent_id, direction) VALUES ('', 0, 0)",
        [],
    );
    conn.last_insert_rowid()
}

// ---------- op_group_id ----------
/// group_id операции (0 — не в группе).
pub fn op_group_id(conn: &Connection, id: i64) -> i64 {
    conn.query_row("SELECT group_id FROM operations WHERE id = ?1", params![id], |r| r.get(0)).unwrap_or(0)
}

// ---------- next_group_id ----------
/// Следующий свободный group_id.
pub fn next_group_id(conn: &Connection) -> i64 {
    conn.query_row("SELECT COALESCE(MAX(group_id),0)+1 FROM operations", [], |r| r.get(0)).unwrap_or(1)
}

// ---------- detail_op ----------
/// Делит сумму операции пополам и создаёт вторую операцию группы
/// (с копией меток). Возвращает true, если операция детализирована.
pub fn detail_op(conn: &Connection, id: i64, new_g: i64) -> StoreResult<()> {
    let row = conn.query_row(
        "SELECT date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income, is_confirmed, periodicity, interval \
         FROM operations WHERE id = ?1",
        params![id],
        |r| Ok((
            r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?, r.get::<_, i64>(3)?,
            r.get::<_, i64>(4)?, r.get::<_, String>(5)?, r.get::<_, String>(6)?, r.get::<_, f64>(7)?,
            r.get::<_, i64>(8)?, r.get::<_, i64>(9)?, r.get::<_, i64>(10)?, r.get::<_, String>(11)?,
            r.get::<_, i64>(12)?,
        )),
    )?;
    let (date, acc, cat, dest, addr, contents, notes, sum, cur, inc, conf, per, inter) = row;
    let half = sum / 2.0;
    let rest = sum - half;
    let tx = conn.unchecked_transaction()?;
    let _ = tx.execute_logged("UPDATE operations SET group_id = ?1, sum = ?2 WHERE id = ?3", params![new_g, half, id]);
    let _ = tx.execute(
        "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income, is_confirmed, periodicity, interval, group_id, op_type) \
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,0)",
        params![date, acc, cat, dest, addr, contents, notes, rest, cur, inc, conf, per, inter, new_g],
    );
    let new_id = tx.last_insert_rowid();
    let _ = tx.execute_logged(
        "INSERT INTO operation_flags (operation_id, flag_id) SELECT ?1, flag_id FROM operation_flags WHERE operation_id = ?2",
        params![new_id, id],
    );
    tx.commit()?;
    Ok(())
}

// ---------- group_debt_rows ----------
/// Число долговых операций в группе (такую детализацию удалять нельзя).
pub fn group_debt_rows(conn: &Connection, g: i64) -> i64 {
    conn.query_row(
        "SELECT COUNT(*) FROM operations o LEFT JOIN categories c ON c.id = o.category_id \
         WHERE o.group_id = ?1 AND c.name IN ('Долг', 'Ссуда', 'Возврат долга', 'Возврат ссуды', \
         'Начисление % (расход)', 'Начисление % (доход)')",
        params![g],
        |r| r.get(0),
    )
    .unwrap_or(0)
}

// ---------- group_rows ----------
/// Операции группы (id, сумма) по порядку.
pub fn group_rows(conn: &Connection, g: i64) -> Vec<(i64, f64)> {
    let Ok(mut st) = conn.prepare("SELECT id, sum FROM operations WHERE group_id = ?1 ORDER BY id") else {
        return Vec::new();
    };
    let Ok(rows) = st.query_map(params![g], |r| Ok((r.get(0)?, r.get(1)?))) else {
        return Vec::new();
    };
    rows.collect::<Result<_, _>>().unwrap_or_default()
}

// ---------- undetail_group ----------
/// Сворачивает группу: возвращает сумму голове и удаляет остальные операции.
pub fn undetail_group(conn: &Connection, g: i64, head: i64, total: f64) {
    if let Ok(tx) = conn.unchecked_transaction() {
        let _ = tx.execute_logged(
            "UPDATE operations SET sum = ?1, group_id = 0 WHERE id = ?2",
            params![total, head],
        );
        let _ = tx.execute_logged(
            "DELETE FROM operations WHERE group_id = ?1 AND id != ?2",
            params![g, head],
        );
        let _ = tx.commit();
    }
}

// ---------- OpDetailRow ----------
/// Данные головной операции, нужные для добавления детали/возврата.
pub type OpDetailRow = (i64, i64, String, i64, i64, i64, i64, i64);

const DETAIL_SELECT: &str =
    "SELECT id, group_id, date, account_id, currency_id, is_confirmed, category_id, debt_id FROM operations";

fn map_detail_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<OpDetailRow> {
    Ok((
        r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?,
        r.get(5)?, r.get(6)?, r.get(7)?,
    ))
}

// ---------- find_detail_row ----------
/// Ищет строку по `group_id = key`, а при отсутствии — по `id = key`.
pub fn find_detail_row(conn: &Connection, key: i64) -> StoreResult<OpDetailRow> {
    conn.query_row(&format!("{DETAIL_SELECT} WHERE group_id = ?1 ORDER BY id LIMIT 1"), params![key], map_detail_row)
        .or_else(|_| conn.query_row(&format!("{DETAIL_SELECT} WHERE id = ?1"), params![key], map_detail_row))
}

// ---------- detail_row_by_id ----------
/// Строка головной операции по её id.
pub fn detail_row_by_id(conn: &Connection, id: i64) -> Option<OpDetailRow> {
    conn.query_row(&format!("{DETAIL_SELECT} WHERE id = ?1"), params![id], map_detail_row).ok()
}

// ---------- find_return_category ----------
/// id и признак прихода категории возврата по имени.
pub fn find_return_category(conn: &Connection, name: &str) -> Option<(i64, bool)> {
    conn.query_row("SELECT id, direction FROM categories WHERE name = ?1 LIMIT 1", params![name], |r| {
        Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)? == 0))
    })
    .ok()
}

// ---------- insert_detail_child ----------
/// Создаёт операцию-деталь (сумма 0) в группе головной строки.
/// Для «Долга»/«Ссуды» категория меняется на «Возврат долга»/«Возврат
/// ссуды», знак — на противоположный; возврат привязывается к `debt_id`.
/// Если `force_today`, дата — сегодня (для возвратов), иначе — дата головы.
/// Возвращает ключ группы, id новой операции и имя возврата (если было), либо None.
pub fn insert_detail_child(conn: &Connection, row: OpDetailRow, force_today: bool) -> Option<(i64, i64, Option<String>)> {
    let (op_id, op_group, date, acc, cur, conf, cat, debt_id) = row;
    let cat_name = category_name(conn, cat);
    let ret_name = match cat_name.as_str() {
        "Долг" => Some("Возврат долга"),
        "Ссуда" => Some("Возврат ссуды"),
        _ => None,
    };
    let date = if force_today { crate::helpers::today_rus() } else { date };
    let (child_cat, child_income) = match ret_name {
        Some(name) => match find_return_category(conn, name) {
            Some(v) => v,
            None => {
                crate::store::debts::ensure_categories(conn);
                find_return_category(conn, name).unwrap_or((cat, false))
            }
        },
        None => (cat, false),
    };
    // Долг/ссуда без группы: заводим группу с ключом = id головной строки и
    // переносим в неё все операции этого долга, чтобы возвраты были видны под ним.
    let g = if op_group > 0 {
        op_group
    } else if ret_name.is_some() {
        let _ = conn.execute_logged("UPDATE operations SET group_id = ?1 WHERE id = ?1", params![op_id]);
        if debt_id > 0 {
            let _ = conn.execute_logged(
                "UPDATE operations SET group_id = ?1 WHERE debt_id = ?2",
                params![op_id, debt_id],
            );
        }
        op_id
    } else {
        0
    };
    if g <= 0 {
        return None;
    }
    let debt_role = if debt_id > 0 && ret_name.is_some() { 1 } else { 0 };
    let mut new_id = 0;
    if let Ok(tx) = conn.unchecked_transaction() {
        let _ = tx.execute_logged(
            "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income, is_confirmed, periodicity, interval, group_id, debt_id, debt_role, op_type) \
             VALUES (?1,?2,?3,0,0,'','',0,?4,?7,?5,'',0,?6,?8,?9,0)",
            params![date, acc, child_cat, cur, conf, g, child_income, debt_id, debt_role],
        );
        new_id = tx.last_insert_rowid();
        let _ = tx.commit();
    }
    if new_id <= 0 {
        return None;
    }
    Some((g, new_id, ret_name.map(|s| s.to_string())))
}

// ---------- set_op_category_income ----------
/// Меняет категорию и направление операции (новая строка на закладке долгов).
pub fn set_op_category_income(conn: &Connection, id: i64, cat: i64, is_income: bool) {
    let _ = conn.execute_logged(
        "UPDATE operations SET category_id = ?1, is_income = ?2 WHERE id = ?3",
        params![cat, is_income, id],
    );
}

// ---------- create_blank_op ----------
/// Добавляет пустую операцию на счёт (дата — сегодня, остальное пусто).
/// Возвращает id новой строки или 0, если вставить не удалось.
pub fn create_blank_op(conn: &Connection, account_id: i64) -> i64 {
    let category_id = blank_category_id(conn);
    if category_id <= 0 {
        return 0;
    }
    let currency_id = account_currency(conn, account_id);
    let Ok(tx) = conn.unchecked_transaction() else { return 0 };
    let _ = tx.execute_logged(
        "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income, is_confirmed, periodicity, interval, group_id, op_type) \
         VALUES (?1,?2,?3,0,0,'','',0,?4,0,1,'',0,0,0)",
        params![crate::helpers::today_rus(), account_id, category_id, currency_id],
    );
    let id = tx.last_insert_rowid();
    let _ = tx.commit();
    id
}

// ---------- op_periodicity ----------
/// Периодичность операции (пустая строка — не периодическая).
pub fn op_periodicity(conn: &Connection, id: i64) -> String {
    conn.query_row("SELECT periodicity FROM operations WHERE id = ?1", params![id], |r| r.get(0)).unwrap_or_default()
}

// ---------- clear_op_periodicity ----------
/// Снимает периодичность и признак последовательности.
pub fn clear_op_periodicity(conn: &Connection, id: i64) {
    let _ = conn.execute_logged(
        "UPDATE operations SET periodicity = '', interval = 0, seq_flag_id = 0, seq_end = 0 WHERE id = ?1",
        params![id],
    );
}

// ---------------------------------------------------------------------------
// Инлайн-правка ячеек таблицы операций
// ---------------------------------------------------------------------------

// ---------- op_category_display ----------
/// Отображаемое имя категории операции.
pub fn op_category_display(conn: &Connection, id: i64) -> String {
    conn.query_row(
        "SELECT c.name FROM operations o LEFT JOIN categories c ON c.id = o.category_id WHERE o.id = ?1",
        params![id],
        |r| r.get::<_, Option<String>>(0),
    )
    .ok()
    .flatten()
    .unwrap_or_default()
}

// ---------- set_op_date ----------
/// Меняет дату операции.
pub fn set_op_date(conn: &Connection, id: i64, date: &str) {
    let _ = conn.execute_logged("UPDATE operations SET date = ?1 WHERE id = ?2", params![date, id]);
}

// ---------- set_op_contents ----------
/// Меняет содержание операции.
pub fn set_op_contents(conn: &Connection, id: i64, contents: &str) {
    let _ = conn.execute_logged("UPDATE operations SET contents = ?1 WHERE id = ?2", params![contents, id]);
}

// ---------- set_op_notes ----------
/// Меняет примечание операции.
pub fn set_op_notes(conn: &Connection, id: i64, notes: &str) {
    let _ = conn.execute_logged("UPDATE operations SET notes = ?1 WHERE id = ?2", params![notes, id]);
}

// ---------- set_op_sum_income ----------
/// Меняет сумму и направление операции.
pub fn set_op_sum_income(conn: &Connection, id: i64, sum: f64, is_income: bool) {
    let _ = conn.execute_logged(
        "UPDATE operations SET sum = ?1, is_income = ?2 WHERE id = ?3",
        params![sum, is_income, id],
    );
}

// ---------- set_op_ref_field ----------
/// Меняет ссылочное поле операции (только известные колонки).
pub fn set_op_ref_field(conn: &Connection, id: i64, field: &str, value: i64) {
    let field = match field {
        "category_id" | "destination_id" | "address_id" | "to_account_id" => field,
        _ => return,
    };
    let sql = format!("UPDATE operations SET {} = ?1 WHERE id = ?2", field);
    let _ = conn.execute_logged(&sql, params![value, id]);
}

// ---------- set_op_category_field ----------
/// Ставит категорию одной операции.
pub fn set_op_category(conn: &Connection, id: i64, category_id: i64) {
    set_op_ref_field(conn, id, "category_id", category_id);
}

// ---------- set_op_category_pair ----------
/// Ставит категорию двум операциям перевода.
pub fn set_op_category_pair(conn: &Connection, a: i64, b: i64, category_id: i64) {
    let _ = conn.execute_logged(
        "UPDATE operations SET category_id = ?1 WHERE id IN (?2, ?3)",
        params![category_id, a, b],
    );
}

// ---------- op_pair_info ----------
/// (pair_id, to_account_id) операции.
pub fn op_pair_info(conn: &Connection, id: i64) -> (i64, i64) {
    conn.query_row("SELECT pair_id, to_account_id FROM operations WHERE id = ?1", params![id], |r| {
        Ok((r.get(0)?, r.get(1)?))
    })
    .unwrap_or((0, 0))
}

// ---------- op_account_pair ----------
/// (account_id, pair_id) операции.
pub fn op_account_pair(conn: &Connection, id: i64) -> (i64, i64) {
    conn.query_row("SELECT account_id, pair_id FROM operations WHERE id = ?1", params![id], |r| {
        Ok((r.get(0)?, r.get(1)?))
    })
    .unwrap_or((0, 0))
}

// ---------- op_address_name ----------
/// Название адресата операции (пустая строка, если не задан).
pub fn op_address_name(conn: &Connection, id: i64) -> String {
    conn.query_row(
        "SELECT ad.name FROM operations o LEFT JOIN addresses ad ON ad.id = o.address_id WHERE o.id = ?1",
        params![id],
        |r| r.get::<_, Option<String>>(0),
    )
    .ok()
    .flatten()
    .unwrap_or_default()
}

// ---------- op_to_account_id ----------
/// Счёт-получатель перевода у операции (0 — не перевод).
pub fn op_to_account_id(conn: &Connection, id: i64) -> i64 {
    conn.query_row("SELECT to_account_id FROM operations WHERE id = ?1", params![id], |r| r.get(0)).unwrap_or(0)
}

// ---------- transfer_source_row ----------
/// Поля операции для создания парной стороны перевода.
pub struct TransferRow {
    pub id: i64,
    pub date: String,
    pub account_id: i64,
    pub currency_id: i64,
    pub category_id: i64,
    pub contents: String,
    pub notes: String,
    pub sum: f64,
}

// ---------- transfer_source_row ----------
/// Читает операцию как источник перевода.
pub fn transfer_source_row(conn: &Connection, op_id: i64) -> Option<TransferRow> {
    conn.query_row(
        "SELECT id, date, account_id, currency_id, category_id, contents, notes, sum, is_income FROM operations WHERE id = ?1",
        params![op_id],
        |r| Ok(TransferRow {
            id: r.get(0)?,
            date: r.get(1)?,
            account_id: r.get(2)?,
            currency_id: r.get(3)?,
            category_id: r.get(4)?,
            contents: r.get(5)?,
            notes: r.get(6)?,
            sum: r.get(7)?,
        }),
    )
    .ok()
}

// ---------- mark_transfer_source ----------
/// Делает операцию расходной стороной перевода на счёт `to`.
pub fn mark_transfer_source(conn: &Connection, id: i64, to: i64) {
    let _ = conn.execute_logged(
        "UPDATE operations SET is_income = 0, to_account_id = ?1, pair_id = 0 WHERE id = ?2",
        params![to, id],
    );
}

// ---------- insert_transfer_income ----------
/// Вставляет приходную сторону перевода. Возвращает id новой операции.
pub fn insert_transfer_income(
    conn: &Connection,
    row: &TransferRow,
    to: i64,
    dst_cat: i64,
) -> i64 {
    let _ = conn.execute_logged(
        "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income, is_confirmed, periodicity, interval, group_id, to_account_id, pair_id, op_type) \
         VALUES (?1,?2,?3,0,0,?4,?5,?6,?7,1,1,'',0,0,?8,?9,0)",
        params![row.date, to, dst_cat, row.contents, row.notes, row.sum, row.currency_id, row.account_id, row.id],
    );
    conn.last_insert_rowid()
}

// ---------- set_op_pair_id ----------
/// Проставляет pair_id одной операции.
pub fn set_op_pair_id(conn: &Connection, id: i64, pair_id: i64) {
    let _ = conn.execute_logged("UPDATE operations SET pair_id = ?1 WHERE id = ?2", params![pair_id, id]);
}

// ---------- set_transfer_partner ----------
/// Обновляет счёт-получатель у парной операции перевода.
pub fn set_transfer_partner(conn: &Connection, pair_id: i64, to: i64, from: i64) {
    let _ = conn.execute_logged(
        "UPDATE operations SET account_id = ?1, to_account_id = ?2 WHERE id = ?3",
        params![to, from, pair_id],
    );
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
