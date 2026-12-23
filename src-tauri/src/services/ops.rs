//! Сервисный слой — таблица операций: собирает строки главного окна из
//! данных хранилища. Бегущий баланс, «Рубли» по курсу на дату, группировка
//! детализации и расстановка меток — здесь; SQL — в [`crate::store::ops`],
//! перевод в модель окна — в адаптере [`crate::ops`].

use std::collections::{ HashMap, HashSet };
use rusqlite::Connection;
use crate::helpers::{ currency_map, format_amount_digits, national_currency_id, rub_rate_opt };
use crate::store::ops::{ self, OpFilter, OpFlagRef };
use crate::store::rates::RateRepo;

// ---------- UiOpRow ----------
/// Готовая строка таблицы операций (не зависит от интерфейса).
/// `detail_role`: 0 — обычная операция, 1 — заголовок группы детализации,
/// 2 — операция-деталь внутри раскрытой группы.
pub struct UiOpRow {
    pub id: i64,
    pub date: String,
    pub contents: String,
    pub notes: String,
    pub amount: String,
    pub expense: String,
    pub income: String,
    pub balance: String,
    /// Остаток долга/ссуды (только у головной строки долга).
    pub remain: String,
    /// Начисленные проценты по долгу (только у головной строки долга).
    pub remain_pct: String,
    pub is_income: bool,
    pub is_unconfirmed: bool,
    pub is_expanded: bool,
    pub is_selected: bool,
    pub category: String,
    pub destination: String,
    pub address: String,
    pub account: String,
    pub currency: String,
    pub rub: String,
    pub detail_role: i32,
    pub group_id: i64,
    pub child_count: i32,
    pub is_periodic: bool,
    pub flags: Vec<OpFlagRef>,
    pub is_auto: bool,
}

// ---------- Amounts ----------
/// Форматирование сумм и обозначения валют. Карта валют читается один раз,
/// поэтому суммы строк форматируются без запроса к БД на каждую строку.
struct Amounts {
    /// id валюты -> (число знаков, краткое обозначение)
    currencies: HashMap<i64, (i32, String)>,
    /// id национальной валюты
    national: i64,
}

impl Amounts {
    fn load(conn: &Connection) -> Self {
        Self { currencies: currency_map(conn), national: national_currency_id(conn) }
    }

    /// Сумма по числу знаков валюты.
    fn fmt(&self, v: f64, cur: i64) -> String {
        format_amount_digits(v, self.currencies.get(&cur).map(|c| c.0).unwrap_or(2))
    }

    /// Краткое обозначение валюты.
    fn name(&self, cur: i64) -> String {
        self.currencies.get(&cur).map(|c| c.1.clone()).unwrap_or_default()
    }
}

// ---------- GroupMeta ----------
/// Минимум по операции, нужный для группировки детализации после сборки
/// базовых строк: идентификатор группы, сумма, направление и валюта.
struct GroupMeta {
    group_id: i64,
    sum: f64,
    is_income: bool,
    currency_id: i64,
    category: String,
}

// ---------- build_rows ----------
/// Собирает строки таблицы по фильтру: загрузка из хранилища, бегущий
/// баланс, «Рубли», группы детализации (раскрытые — по `expanded`) и метки.
pub fn build_rows(conn: &Connection, filter: &OpFilter, expanded: &HashSet<i64>) -> Vec<UiOpRow> {
    build_rows_result(conn, filter, expanded).unwrap_or_default()
}

// ---------- build_rows_result ----------
/// То же, что [`build_rows`], но ошибка запроса возвращается вызывающему:
/// таблица не должна очищаться из-за сбоя чтения (например, «база занята»).
/// Шаги: загрузка -> базовые строки (баланс, «Рубли») -> группы -> метки.
pub fn build_rows_result(
    conn: &Connection,
    filter: &OpFilter,
    expanded: &HashSet<i64>,
) -> Result<Vec<UiOpRow>, String> {
    let list = ops::list_ops(conn, filter).map_err(|e| e.to_string())?;
    if list.is_empty() {
        return Ok(Vec::new());
    }

    let amounts = Amounts::load(conn);
    let (rows, rub_raw, metas) = base_rows(conn, list, &amounts, filter.sort_asc);
    let mut out = expand_groups(&metas, rows, &rub_raw, expanded, &amounts);
    attach_flags(conn, &mut out);
    Ok(out)
}

// ---------- base_rows ----------
/// Базовые строки без группировки: бегущий баланс, «Рубли» и данные для групп.
/// `list` потребляется, поэтому строки переезжают в строки таблицы без
/// клонирования. Возвращает строки, рублёвый эквивалент (None — курса нет)
/// и компактные данные для группировки.
fn base_rows(
    conn: &Connection,
    list: Vec<ops::RawOp>,
    amounts: &Amounts,
    asc: bool,
) -> (Vec<UiOpRow>, Vec<Option<f64>>, Vec<GroupMeta>) {
    let national = amounts.national;
    // «Рубли» и «Баланс» — в национальной валюте: суммы разных валют
    // складывать напрямую нельзя, поэтому каждая операция пересчитывается
    // по курсу на свою дату. Нет курса — нет и рублёвой цифры.
    let rates = RateRepo.rate_table(conn).unwrap_or_default();
    let to_national = |o: &ops::RawOp| -> Option<f64> {
        let signed = if o.is_income { o.sum } else { -o.sum };
        if o.currency_id == national {
            Some(signed)
        } else {
            rub_rate_opt(&rates, o.currency_id, &o.date).map(|r| signed * r)
        }
    };

    // бегущий баланс: при DESC (свежие сверху) идём от итога вниз, при ASC
    // (старые сверху) — накапливаем от нуля
    let total: f64 = list.iter().filter_map(to_national).sum();
    let mut running = if asc { 0.0 } else { total };

    let cap = list.len();
    let mut rows: Vec<UiOpRow> = Vec::with_capacity(cap);
    let mut rub_raw: Vec<Option<f64>> = Vec::with_capacity(cap);
    let mut metas: Vec<GroupMeta> = Vec::with_capacity(cap);
    for o in list {
        let signed = to_national(&o);
        if asc
            && let Some(v) = signed
        {
            running += v;
        }
        let balance = match signed {
            // отрицательный ноль печатать не надо
            Some(_) => amounts.fmt(if running == 0.0 { 0.0 } else { running }, national),
            None => String::new(),
        };
        if !asc
            && let Some(v) = signed
        {
            running -= v;
        }
        // сумма форматируется один раз; «Расход»/«Приход» делят готовое значение
        let amt = amounts.fmt(o.sum, o.currency_id);
        let (expense, income) = match (o.sum == 0.0, o.is_income) {
            // нулевую сумму не показываем: у новой строки возврата колонки пустые
            (true, _) => (String::new(), String::new()),
            (false, true) => (String::new(), amt.clone()),
            (false, false) => (amt.clone(), String::new()),
        };
        metas.push(GroupMeta {
            group_id: o.group_id,
            sum: o.sum,
            is_income: o.is_income,
            currency_id: o.currency_id,
            category: o.category.clone(),
        });
        rub_raw.push(signed);
        // Головная строка долга/ссуды: остаток долга и сумма начисленных процентов.
        let (remain, remain_pct) = if o.debt_id > 0 && o.debt_role == 0 {
            match crate::debts::get(conn, o.debt_id) {
                Some(d) => (
                    amounts.fmt(d.remaining, o.currency_id),
                    amounts.fmt(d.interest_total, o.currency_id),
                ),
                None => (String::new(), String::new()),
            }
        } else {
            (String::new(), String::new())
        };
        let is_auto = o.category.starts_with("Начисление %")
            || matches!(o.category.as_str(), "Возврат долга" | "Возврат ссуды" | "Приход со счета")
            || o.to_account_id > 0
            || o.pair_id > 0;
        let address = if (o.category == "Перевод со счета" || o.category == "Приход со счета")
            && !o.to_account_name.is_empty()
        {
            o.to_account_name.clone()
        } else {
            o.address.clone()
        };
        rows.push(UiOpRow {
            id: o.id,
            date: o.date,
            contents: o.contents,
            notes: o.notes,
            amount: amt,
            expense,
            income,
            balance,
            remain,
            remain_pct,
            is_income: o.is_income,
            is_unconfirmed: !o.is_confirmed,
            is_expanded: false,
            is_selected: false,
            category: o.category,
            destination: o.destination,
            address,
            account: o.account,
            currency: amounts.name(o.currency_id),
            // «Рубли» — рублёвый эквивалент самой суммы; направление показывают
            // колонки «Расход»/«Приход», поэтому знак здесь не дублируем
            rub: signed.map(|v| amounts.fmt(v.abs(), national)).unwrap_or_default(),
            detail_role: 0,
            group_id: o.group_id,
            child_count: 0,
            is_periodic: o.is_periodic,
            flags: Vec::new(),
            is_auto,
        });
    }
    (rows, rub_raw, metas)
}

// ---------- expand_groups ----------
/// Сворачивает детализацию: синтетический заголовок группы и (при раскрытии)
/// строки-детали под ним. Строки переносятся через слоты `Option`, поэтому
/// строка-заглушка больше не нужна.
fn expand_groups(
    metas: &[GroupMeta],
    rows: Vec<UiOpRow>,
    rub_raw: &[Option<f64>],
    expanded: &HashSet<i64>,
    amounts: &Amounts,
) -> Vec<UiOpRow> {
    let national = amounts.national;
    let mut slots: Vec<Option<UiOpRow>> = rows.into_iter().map(Some).collect();

    // индексы операций каждой группы детализации
    let mut groups: HashMap<i64, Vec<usize>> = HashMap::new();
    for (i, m) in metas.iter().enumerate() {
        if m.group_id > 0 {
            groups.entry(m.group_id).or_default().push(i);
        }
    }
    // Долговая группа показывается на месте строки выдачи, даже если в ней
    // есть более свежие возвраты/начисления процентов: иначе строка долга
    // «перескакивает» наверх списка при добавлении возврата.
    let mut debt_anchor: HashMap<i64, usize> = HashMap::new();
    for (i, m) in metas.iter().enumerate() {
        if m.group_id > 0
            && matches!(slots[i].as_ref().map(|r| r.category.as_str()), Some("Долг" | "Ссуда"))
        {
            debt_anchor.entry(m.group_id).or_insert(i);
        }
    }

    let mut emitted: HashSet<i64> = HashSet::new();
    let mut out: Vec<UiOpRow> = Vec::with_capacity(slots.len() + expanded.len());
    for i in 0..slots.len() {
        let g = metas[i].group_id;
        if g <= 0 {
            out.push(slots[i].take().expect("обычная строка переносится один раз"));
            continue;
        }
        if emitted.contains(&g) {
            continue;
        }
        // строки долговой группы до её заголовка пропускаем, не помечая группу
        if let Some(&anchor) = debt_anchor.get(&g)
            && anchor != i
        {
            continue;
        }
        emitted.insert(g);
        let members = &groups[&g];
        let exp: f64 = members.iter().map(|&k| if metas[k].is_income { 0.0 } else { metas[k].sum }).sum();
        let inc: f64 = members.iter().map(|&k| if metas[k].is_income { metas[k].sum } else { 0.0 }).sum();
        let cur = metas[members[0]].currency_id;
        let is_open = expanded.contains(&g);
        let head_sel = members.iter().any(|&k| slots[k].as_ref().is_some_and(|r| r.is_selected));
        // Долг/ссуда: заголовок группы — операция выдачи (не возврат);
        // она сохраняет все введённые поля (содержание, примечание, метки),
        // а детализация лишь раскрывает возвраты под ней.
        let debt_parent = members.iter().copied().find(|&k| {
            matches!(slots[k].as_ref().map(|r| r.category.as_str()), Some("Долг" | "Ссуда"))
        });
        let head = if let Some(pk) = debt_parent {
            let mut h = slots[pk].take().expect("строка долга переносится один раз");
            // У долгов/ссуд, заведённых прямо в таблице (без записи в `debts`),
            // остаток считаем по группе: выдача минус возвраты.
            if h.remain.is_empty() {
                let is_loan = h.category == "Ссуда";
                let (issue_cat, ret_cat) = if is_loan {
                    ("Ссуда", "Возврат ссуды")
                } else {
                    ("Долг", "Возврат долга")
                };
                let mut issued = 0.0;
                let mut returned = 0.0;
                for &k in members {
                    let m = &metas[k];
                    if m.category == issue_cat {
                        issued += m.sum;
                    } else if m.category == ret_cat {
                        returned += m.sum;
                    }
                }
                h.remain = amounts.fmt((issued - returned).max(0.0), metas[pk].currency_id);
            }
            // реальный id: строка долга/ссуды редактируется как обычная,
            // а группа нужна только для раскрытия возвратов
            h.is_selected = head_sel;
            h.is_expanded = is_open;
            h.detail_role = 1;
            h.group_id = g;
            h.child_count = (members.len() as i32) - 1;
            h
        } else {
            let first = slots[members[0]].as_ref().expect("строка группы ещё не перенесена");
            UiOpRow {
                id: -g,
                date: first.date.clone(),
                contents: String::new(),
                notes: String::new(),
                amount: String::new(),
                expense: if exp != 0.0 { amounts.fmt(exp, cur) } else { String::new() },
                income: if inc != 0.0 { amounts.fmt(inc, cur) } else { String::new() },
                balance: first.balance.clone(),
                remain: String::new(),
                remain_pct: String::new(),
                is_income: false,
                is_unconfirmed: false,
                is_expanded: is_open,
                is_selected: head_sel,
                category: "= Детализация =".into(),
                destination: String::new(),
                address: String::new(),
                account: first.account.clone(),
                currency: first.currency.clone(),
                // рублёвый итог группы: только строки с известным курсом
                rub: {
                    let known: Vec<f64> = members.iter().filter_map(|&k| rub_raw[k]).collect();
                    let sum: f64 = known.iter().sum();
                    if known.is_empty() { String::new() } else { amounts.fmt(if sum == 0.0 { 0.0 } else { sum }, national) }
                },
                detail_role: 1,
                group_id: g,
                child_count: members.len() as i32,
                is_periodic: false,
                flags: Vec::new(),
                is_auto: false,
            }
        };
        out.push(head);
        if is_open {
            for &k in members {
                // операция выдачи уже показана заголовком группы
                if Some(k) == debt_parent {
                    continue;
                }
                let mut child = slots[k].take().expect("строка-деталь переносится один раз");
                child.detail_role = 2;
                child.group_id = g;
                // Возвраты долга/ссуды показывают свою дату (по умолчанию — текущую),
                // остальные детали дату не отображают.
                if !matches!(child.category.as_str(), "Возврат долга" | "Возврат ссуды") {
                    child.date = String::new();
                }
                child.balance = String::new();
                child.remain = String::new();
                child.remain_pct = String::new();
                out.push(child);
            }
        }
    }
    out
}

// ---------- attach_flags ----------
/// Метки на строку (иконки/цвета): один запрос на пачку строк вместо запроса
/// на каждую операцию. Сбой чтения меток не роняет таблицу.
fn attach_flags(conn: &Connection, out: &mut [UiOpRow]) {
    let ids: Vec<i64> = out.iter().filter(|o| o.detail_role != 1).map(|o| o.id).collect();
    let Ok(flat) = ops::flags_for_ops(conn, &ids) else {
        return;
    };
    let mut flag_map: HashMap<i64, Vec<OpFlagRef>> = HashMap::new();
    for f in flat {
        flag_map.entry(f.operation_id).or_default().push(f);
    }
    for o in out.iter_mut() {
        if o.detail_role == 1 {
            continue;
        }
        if let Some(items) = flag_map.remove(&o.id) {
            o.flags = items;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::init_db;
    use rusqlite::{ params, Connection };

    /// In-memory база со счётом и категорией; возвращает (conn, счёт, категория, валюта).
    fn seeded() -> (Connection, i64, i64, i64) {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        init_db(&conn).unwrap();
        let a: i64 = conn.query_row("SELECT id FROM accounts LIMIT 1", [], |r| r.get(0)).unwrap();
        let cat: i64 = conn
            .query_row(
                "SELECT id FROM categories WHERE name NOT IN ('Долг','Ссуда','Возврат долга','Возврат ссуды') ORDER BY id LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        let cur: i64 = conn.query_row("SELECT currency_id FROM accounts WHERE id = ?1", params![a], |r| r.get(0)).unwrap();
        (conn, a, cat, cur)
    }

    fn insert_op(conn: &Connection, a: i64, cat: i64, cur: i64, date: &str, sum: f64, inc: bool) -> i64 {
        conn.execute(
            "INSERT INTO operations (date, account_id, category_id, currency_id, sum, is_income) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![date, a, cat, cur, sum, i64::from(inc)],
        )
        .unwrap();
        conn.last_insert_rowid()
    }

    #[test]
    fn running_balance_is_total_to_date_desc() {
        let (conn, a, cat, cur) = seeded();
        insert_op(&conn, a, cat, cur, "01.02.2026", 100.0, true);
        insert_op(&conn, a, cat, cur, "02.02.2026", 30.0, false);
        let rows = build_rows(&conn, &OpFilter::default(), &HashSet::new());
        assert_eq!(rows.len(), 2);
        // свежая операция сверху: её баланс — весь итог
        assert_eq!(rows[0].date, "02.02.2026");
        assert_eq!(rows[0].balance, "70,00");
        assert_eq!(rows[0].expense, "30,00");
        assert_eq!(rows[0].income, "");
        assert_eq!(rows[1].balance, "100,00");
        assert_eq!(rows[1].expense, "");
        assert_eq!(rows[1].income, "100,00");
    }

    #[test]
    fn running_balance_ascending_accumulates_from_zero() {
        let (conn, a, cat, cur) = seeded();
        insert_op(&conn, a, cat, cur, "01.02.2026", 100.0, true);
        insert_op(&conn, a, cat, cur, "02.02.2026", 30.0, false);
        let f = OpFilter { sort_asc: true, ..Default::default() };
        let rows = build_rows(&conn, &f, &HashSet::new());
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].date, "01.02.2026");
        assert_eq!(rows[0].balance, "100,00");
        assert_eq!(rows[1].date, "02.02.2026");
        assert_eq!(rows[1].balance, "70,00");
    }

    #[test]
    fn rub_uses_last_known_rate() {
        let (conn, _a, cat, _cur) = seeded();
        let usd: i64 = conn
            .query_row("SELECT id FROM currencies WHERE is_national = 0 ORDER BY id LIMIT 1", [], |r| r.get(0))
            .unwrap();
        conn.execute(
            "INSERT INTO accounts (name, currency_id, open_date) VALUES ('Доллары', ?1, '01.01.2026')",
            params![usd],
        )
        .unwrap();
        let acc_usd = conn.last_insert_rowid();
        // курс: 01.02 — 90, 10.02 — 100
        for (date, amount) in [("01.02.2026", 90.0), ("10.02.2026", 100.0)] {
            conn.execute(
                "INSERT INTO rates (date, currency_id, amount, nominal) VALUES (?1, ?2, ?3, 1)",
                params![date, usd, amount],
            )
            .unwrap();
        }
        insert_op(&conn, acc_usd, cat, usd, "05.02.2026", 10.0, true);
        let rows = build_rows(&conn, &OpFilter::default(), &HashSet::new());
        // для операции 05.02 берётся последний курс не позже даты — 90
        assert_eq!(rows[0].rub, "900,00");
    }

    /// Долларовая и рублёвая операции в одном списке: сальдо считается в рублях.
    #[test]
    fn balance_mixes_currencies_in_national_units() {
        let (conn, a, cat, cur) = seeded();
        let usd: i64 = conn
            .query_row("SELECT id FROM currencies WHERE is_national = 0 ORDER BY id LIMIT 1", [], |r| r.get(0))
            .unwrap();
        conn.execute(
            "INSERT INTO accounts (name, currency_id, open_date) VALUES ('Доллары', ?1, '01.01.2026')",
            params![usd],
        )
        .unwrap();
        let acc_usd = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO rates (date, currency_id, amount, nominal) VALUES ('01.02.2026', ?1, 90, 1)",
            params![usd],
        )
        .unwrap();
        insert_op(&conn, a, cat, cur, "01.02.2026", 100.0, true);
        insert_op(&conn, acc_usd, cat, usd, "02.02.2026", 10.0, false);

        let rows = build_rows(&conn, &OpFilter::default(), &HashSet::new());
        // сверху 10 $ = 900 ₽ расхода; итог 100 − 900 = −800 ₽
        assert_eq!(rows[0].rub, "900,00");
        assert_eq!(rows[0].balance, "-800,00");
        assert_eq!(rows[1].rub, "100,00");
        assert_eq!(rows[1].balance, "100,00");
    }

    /// Нет курса валюты — рублёвая цифра не выдумывается «1 к 1».
    #[test]
    fn missing_rate_leaves_rubles_empty() {
        let (conn, _a, cat, _cur) = seeded();
        let usd: i64 = conn
            .query_row("SELECT id FROM currencies WHERE is_national = 0 ORDER BY id LIMIT 1", [], |r| r.get(0))
            .unwrap();
        conn.execute(
            "INSERT INTO accounts (name, currency_id, open_date) VALUES ('Доллары', ?1, '01.01.2026')",
            params![usd],
        )
        .unwrap();
        let acc_usd = conn.last_insert_rowid();
        insert_op(&conn, acc_usd, cat, usd, "05.02.2026", 10.0, true);

        let rows = build_rows(&conn, &OpFilter::default(), &HashSet::new());
        assert_eq!(rows[0].rub, "");
        assert_eq!(rows[0].balance, "");
    }

    #[test]
    fn detail_group_shows_head_and_open_children() {
        let (conn, a, cat, cur) = seeded();
        let id = insert_op(&conn, a, cat, cur, "01.02.2026", 100.0, false);
        conn.execute("UPDATE operations SET group_id = 5, sum = 40 WHERE id = ?1", params![id]).unwrap();
        insert_op(&conn, a, cat, cur, "01.02.2026", 60.0, false);
        conn.execute("UPDATE operations SET group_id = 5 WHERE date = '01.02.2026' AND id != ?1", params![id]).unwrap();

        // группа закрыта: только заголовок с суммой группы
        let closed = build_rows(&conn, &OpFilter::default(), &HashSet::new());
        assert_eq!(closed.len(), 1);
        assert_eq!(closed[0].detail_role, 1);
        assert_eq!(closed[0].child_count, 2);
        assert_eq!(closed[0].expense, "100,00");

        // группа раскрыта: заголовок + две детали без даты и баланса
        let open = build_rows(&conn, &OpFilter::default(), &HashSet::from([5i64]));
        assert_eq!(open.len(), 3);
        assert_eq!(open[0].detail_role, 1);
        assert!(open[0].is_expanded);
        assert_eq!(open[1].detail_role, 2);
        assert_eq!(open[1].date, "");
        assert_eq!(open[1].balance, "");
        assert_eq!(open[2].detail_role, 2);
    }

    #[test]
    fn debt_group_keeps_head_position() {
        let (conn, a, cat, cur) = seeded();
        crate::debts::ensure_categories(&conn);
        let debt_cat: i64 = conn.query_row("SELECT id FROM categories WHERE name = 'Долг'", [], |r| r.get(0)).unwrap();
        let ret_cat: i64 = conn.query_row("SELECT id FROM categories WHERE name = 'Возврат долга'", [], |r| r.get(0)).unwrap();
        let head = insert_op(&conn, a, debt_cat, cur, "01.02.2026", 100.0, true);
        let ret = insert_op(&conn, a, ret_cat, cur, "05.02.2026", 30.0, false);
        insert_op(&conn, a, cat, cur, "03.02.2026", 10.0, false);
        conn.execute(
            "UPDATE operations SET group_id = ?1 WHERE id IN (?1, ?2)",
            params![head, ret],
        ).unwrap();

        let rows = build_rows(&conn, &OpFilter::default(), &HashSet::new());
        // возврат от 05.02 не тянет группу наверх: заголовок остаётся на месте 01.02
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].date, "03.02.2026");
        assert_eq!(rows[1].category, "Долг");
        assert_eq!(rows[1].detail_role, 1);
        assert_eq!(rows[1].child_count, 1);
        assert_eq!(rows[1].remain, "70,00");
    }

    #[test]
    fn expanded_debt_return_keeps_date() {
        let (conn, a, _cat, cur) = seeded();
        crate::debts::ensure_categories(&conn);
        let debt_cat: i64 = conn.query_row("SELECT id FROM categories WHERE name = 'Долг'", [], |r| r.get(0)).unwrap();
        let ret_cat: i64 = conn
            .query_row("SELECT id FROM categories WHERE name = 'Возврат долга'", [], |r| r.get(0))
            .unwrap();
        let head = insert_op(&conn, a, debt_cat, cur, "01.02.2026", 100.0, true);
        let ret = insert_op(&conn, a, ret_cat, cur, "23.12.2026", 100.0, false);
        conn.execute(
            "UPDATE operations SET group_id = ?1 WHERE id IN (?1, ?2)",
            params![head, ret],
        ).unwrap();

        let rows = build_rows(&conn, &OpFilter::default(), &HashSet::from([head]));
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].detail_role, 1);
        assert_eq!(rows[1].detail_role, 2);
        assert_eq!(rows[1].category, "Возврат долга");
        assert_eq!(rows[1].date, "23.12.2026");
    }

    #[test]
    fn filter_selects_only_matching_ops() {
        let (conn, a, cat, cur) = seeded();
        insert_op(&conn, a, cat, cur, "01.02.2026", 10.0, true);
        insert_op(&conn, a, cat, cur, "02.02.2026", 20.0, false);
        let f = OpFilter { direction: 1, ..Default::default() };
        let rows = build_rows(&conn, &f, &HashSet::new());
        assert_eq!(rows.len(), 1);
        assert!(rows[0].is_income);
    }
}
