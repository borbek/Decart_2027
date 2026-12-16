//! Декарт 2026 — адаптер отчётов: перевод данных из хранилища в модель Slint,
//! диаграммы, шаблоны и экспорт.
//!
//! SQL-выборки отчётов — в [`crate::store::reports`]; здесь сборка строк,
//! столбцов диаграмм, экспорт в CSV/HTML/Word/Excel и печать.

use rusqlite::{params, Connection};
use slint::{ SharedString, ModelRc, Model };
use chrono::{Datelike, Timelike};
use crate::{ MainWindow, ComboItem, ReportSettingsDraft, ReportRow, ChartBar, ChartSlice };
use crate::db::{ open_db, ExecLogger };
use crate::helpers::{ angle_point, date_to_key, date_to_rus, days_in_month, f64_to_str, format_amount, national_currency_id, parse_f64, to_ss };
use crate::menus::{ info_dialog };
use crate::store::reports as reports_store;
use crate::store::reports::ReportFilter;

// ---------- filter_list ----------
/// Элементы списка фильтра отчёта по типу: 0 счета, 1 категории,
/// 2 назначения, 3 адреса, 4 метки.
fn filter_list(conn: &Connection, t: i32) -> Vec<ComboItem> {
    let sql = match t {
        0 => "SELECT id, name FROM accounts ORDER BY name",
        1 => "SELECT id, name FROM categories ORDER BY name",
        2 => "SELECT id, name FROM destinations ORDER BY name",
        3 => "SELECT id, name FROM addresses ORDER BY name",
        _ => "SELECT id, name FROM flags ORDER BY name",
    };
    let Ok(mut st) = conn.prepare(sql) else { return Vec::new() };
    st.query_map([], |r| {
        Ok(ComboItem {
            id: r.get(0)?,
            text: to_ss(&r.get::<_, String>(1)?),
        })
    })
    .map(|rows| rows.flatten().collect())
    .unwrap_or_default()
}

// ---------- filter_sel / set_filter_sel ----------
/// Строка выбора фильтра для указанного типа.
fn filter_sel(d: &ReportSettingsDraft, t: i32) -> String {
    match t {
        0 => d.accounts.to_string(),
        1 => d.categories.to_string(),
        2 => d.destinations.to_string(),
        3 => d.addresses.to_string(),
        _ => d.flags.to_string(),
    }
}

/// Записывает строку выбора фильтра в настройку.
fn set_filter_sel(d: &mut ReportSettingsDraft, t: i32, v: String) {
    match t {
        0 => d.accounts = v.into(),
        1 => d.categories = v.into(),
        2 => d.destinations = v.into(),
        3 => d.addresses = v.into(),
        _ => d.flags = v.into(),
    }
}

// ---------- report_filter_refresh ----------
/// Заполняет список и отметки фильтра отчёта по текущему выбору.
pub fn report_filter_refresh(ui: &MainWindow, conn: &Connection, t: i32) {
    let d = ui.get_report_draft();
    let sel = filter_sel(&d, t);
    let items = filter_list(conn, t);
    let ids: Vec<i64> = sel
        .split(',')
        .filter_map(|x| x.trim().parse::<i64>().ok())
        .collect();
    let all = sel.trim() == "a";
    let checked: Vec<bool> = items
        .iter()
        .map(|i| all || ids.contains(&(i.id as i64)))
        .collect();
    ui.set_report_filter_items(ModelRc::new(slint::VecModel::from(items)));
    ui.set_report_filter_checked(ModelRc::new(slint::VecModel::from(checked)));
}

// ---------- report_filter_store ----------
/// Переносит отметки списка в строку выбора настройки отчёта.
fn report_filter_store(ui: &MainWindow) {
    let t = ui.get_report_filter_type();
    let items: Vec<ComboItem> = ui.get_report_filter_items().iter().collect();
    let checked: Vec<bool> = ui.get_report_filter_checked().iter().collect();
    let total = items.len();
    let on = checked.iter().filter(|c| **c).count();
    let sel = if total == 0 || on == 0 {
        String::new()
    } else if on == total {
        "a".to_string()
    } else {
        items
            .iter()
            .zip(checked.iter())
            .filter(|(_, c)| **c)
            .map(|(i, _)| i.id.to_string())
            .collect::<Vec<_>>()
            .join(",")
    };
    let mut d = ui.get_report_draft();
    set_filter_sel(&mut d, t, sel);
    ui.set_report_draft(d);
}

// ---------- report_open ----------
/// Открывает диалог отчётов и готовит список фильтра.
pub fn report_open(ui: &MainWindow) {
    let conn = open_db().unwrap();
    crate::reports::refresh_templates(ui, &conn);
    let t = ui.get_report_filter_type().max(0);
    ui.set_report_filter_type(t);
    report_filter_refresh(ui, &conn, t);
    ui.set_report_dialog_visible(true);
}

// ---------- report_filter_type ----------
/// Смена типа списка фильтра.
pub fn report_filter_type(ui: &MainWindow, t: i32) {
    ui.set_report_filter_type(t);
    let conn = open_db().unwrap();
    report_filter_refresh(ui, &conn, t);
}

// ---------- report_filter_check ----------
/// Отметка одного элемента списка фильтра.
pub fn report_filter_check(ui: &MainWindow, idx: i32, val: bool) {
    let mut checked: Vec<bool> = ui.get_report_filter_checked().iter().collect();
    if idx < 0 || idx as usize >= checked.len() {
        return;
    }
    checked[idx as usize] = val;
    ui.set_report_filter_checked(ModelRc::new(slint::VecModel::from(checked)));
    report_filter_store(ui);
}

// ---------- report_filter_all / report_filter_clear ----------
/// «Выбрать всё»: отметить весь список фильтра.
pub fn report_filter_all(ui: &MainWindow) {
    let n = ui.get_report_filter_items().row_count();
    ui.set_report_filter_checked(ModelRc::new(slint::VecModel::from(vec![true; n])));
    report_filter_store(ui);
}

/// «Очистить»: снять все отметки фильтра.
pub fn report_filter_clear(ui: &MainWindow) {
    let n = ui.get_report_filter_items().row_count();
    ui.set_report_filter_checked(ModelRc::new(slint::VecModel::from(vec![false; n])));
    report_filter_store(ui);
}

// ---------- report_currency_enabled ----------
/// Флажок «Валюта отчёта»: включает и выключает пересчёт в валюту.
pub fn report_currency_enabled(ui: &MainWindow, on: bool) {
    let mut d = ui.get_report_draft();
    if on {
        if d.currency_id == 0 {
            let conn = open_db().unwrap();
            d.currency_id = crate::helpers::national_currency_id(&conn) as i32;
        }
    } else {
        d.currency_id = 0;
    }
    ui.set_report_draft(d);
}

// ---------- report_save ----------
/// Сохраняет настройки, строит отчёт по типу из черновика и открывает
/// просмотрщик отчёта.
pub fn report_save(ui: &MainWindow) {
    let conn = open_db().unwrap();
    let d = ui.get_report_draft();
    build_report(ui, &conn, &d, d.report_type);
    ui.set_report_dialog_visible(false);
    ui.set_report_viewer_visible(true);
    ui.set_report_title(report_title(&d));
    ui.set_report_tab(0);
}

// ---------- report_title ----------
/// Человекочитаемое название отчёта по его типу.
pub fn report_title(d: &ReportSettingsDraft) -> SharedString {
    let name = match d.report_type {
        0 => "Выписка по счету",
        1 => "Динамика операций",
        2 => "Структура операций",
        4 => "Раскладка",
        _ => "Общий баланс",
    };
    to_ss(name)
}

// ---------- report_period_picked ----------
/// Пересчитывает границы периода (месяц, квартал, год) от текущей даты.
pub fn report_period_picked(ui: &MainWindow, id: i32) {
    let mut d = ui.get_report_draft();
    d.period = id;
    // период: 1 месяц, 2 квартал, 3 год
    let now = chrono::Local::now();
    match id {
        1 => {
            d.from = to_ss(&date_to_rus(now.year(), now.month(), 1));
            let last = days_in_month(now.year(), now.month());
            d.to = to_ss(&date_to_rus(now.year(), now.month(), last));
        }
        2 => {
            let q = (now.month() - 1) / 3;
            let m0 = q * 3 + 1;
            d.from = to_ss(&date_to_rus(now.year(), m0, 1));
            d.to = to_ss(&date_to_rus(now.year(), m0 + 2, days_in_month(now.year(), m0 + 2)));
        }
        3 => {
            d.from = to_ss(&date_to_rus(now.year(), 1, 1));
            d.to = to_ss(&date_to_rus(now.year(), 12, 31));
        }
        _ => {
            d.from = SharedString::default();
            d.to = SharedString::default();
        }
    }
    ui.set_report_draft(d);
}

// ---------- build_report ----------
/// Диспетчер построения: выбирает конкретный отчёт по `report_type`.
pub fn build_report(ui: &MainWindow, conn: &Connection, d: &ReportSettingsDraft, report_type: i32) {
    match report_type {
        0 => report_statement(ui, conn, d),
        1 => report_dynamics(ui, conn, d),
        2 => report_structure(ui, conn, d),
        4 => report_layout(ui, conn, d),
        _ => report_total(ui, conn, d),
    }
}

// ---------- to_filter ----------
/// Переводит драфт настроек отчёта в фильтр слоя хранения.
fn to_filter(d: &ReportSettingsDraft) -> ReportFilter {
    ReportFilter {
        from: d.from.to_string(),
        to: d.to.to_string(),
        accounts: d.accounts.to_string(),
        categories: d.categories.to_string(),
        destinations: d.destinations.to_string(),
        addresses: d.addresses.to_string(),
        flags: d.flags.to_string(),
        account_id: d.account_id as i64,
        category_id: d.category_id as i64,
        destination_id: d.destination_id as i64,
        address_id: d.address_id as i64,
        flag_id: d.flag_id as i64,
        direction: d.direction,
        sum_from: d.sum_from.to_string(),
        sum_to: d.sum_to.to_string(),
        include_unconfirmed: d.include_unconfirmed,
        chart_dim: d.chart_dim,
        chart_period: d.chart_period,
    }
}

// ---------- report_statement ----------
/// Выписка по счёту: построчный список операций и итог по сумме.
pub fn report_statement(ui: &MainWindow, conn: &Connection, d: &ReportSettingsDraft) {
    let rows_db = reports_store::statement_rows(conn, &to_filter(d)).unwrap_or_default();
    let mut rows: Vec<ReportRow> = Vec::with_capacity(rows_db.len() + 1);
    let mut total = 0.0f64;
    for r in &rows_db {
        // доход прибавляем к итогу, расход вычитаем
        total += if r.is_income { r.sum } else { -r.sum };
        rows.push(ReportRow {
            c1: to_ss(&r.date),
            c2: to_ss(&r.contents),
            c3: to_ss(&f64_to_str(r.sum)),
            c4: to_ss(&r.category),
            c5: to_ss(&r.destination),
            c6: to_ss(&r.address),
        });
    }
    rows.push(ReportRow {
        c1: to_ss("Итого"),
        c2: SharedString::default(),
        c3: to_ss(&f64_to_str(total)),
        c4: SharedString::default(),
        c5: SharedString::default(),
        c6: SharedString::default(),
    });
    ui.set_report_rows(ModelRc::new(slint::VecModel::from(rows)));
    ui.set_report_bars(ModelRc::new(slint::VecModel::from(Vec::<ChartBar>::new())));
    ui.set_report_slices(ModelRc::new(slint::VecModel::from(Vec::<ChartSlice>::new())));
}

// ---------- ym_parts ----------
/// Год и месяц из ключа ГГГГММ; при мусоре в данных — (0, 1).
fn ym_parts(ym: &str) -> (i32, u32) {
    let y = ym.get(0..4).and_then(|s| s.parse().ok()).unwrap_or(0);
    let m = ym.get(4..6).and_then(|s| s.parse().ok()).unwrap_or(1);
    (y, m.clamp(1, 12))
}

// ---------- dynamics_bars ----------
/// Столбцы диаграммы динамики по строкам (ключ ГГГГММ, доход, расход).
/// Возвращает подписи со значениями и максимум по оси.
fn dynamics_bars(data: &[(String, f64, f64)]) -> (Vec<(String, f32)>, f32) {
    let months = ["Янв", "Фев", "Мар", "Апр", "Май", "Июн", "Июл", "Авг", "Сен", "Окт", "Ноя", "Дек"];
    let mut bars: Vec<(String, f32)> = Vec::new();
    let mut max_val = 0.0f64;
    let (Some(first), Some(last)) = (data.first(), data.last()) else {
        return (bars, 0.0);
    };
    // Год в подписи нужен только если период охватывает несколько лет.
    let with_year = first.0.get(0..4) != last.0.get(0..4);
    let (y0, m0) = ym_parts(&first.0);
    let (y1, m1) = ym_parts(&last.0);
    let by_key: std::collections::HashMap<&str, (f64, f64)> =
        data.iter().map(|(k, i, e)| (k.as_str(), (*i, *e))).collect();
    // Идём по всем месяцам диапазона: месяцы без операций дают нулевые столбцы.
    let (mut y, mut m) = (y0, m0);
    while (y, m) <= (y1, m1) {
        let key = format!("{:04}{:02}", y, m);
        let (inc, exp) = by_key.get(key.as_str()).copied().unwrap_or((0.0, 0.0));
        let label = if with_year {
            format!("{} {}", months[m as usize - 1], y % 100)
        } else {
            months[m as usize - 1].to_string()
        };
        let val = inc.max(exp);
        if val > max_val {
            max_val = val;
        }
        bars.push((label, val as f32));
        m += 1;
        if m > 12 {
            m = 1;
            y += 1;
        }
    }
    (bars, max_val as f32)
}

// ---------- report_dynamics ----------
/// Динамика операций: помесячные суммы доходов и расходов столбцами.
pub fn report_dynamics(ui: &MainWindow, conn: &Connection, d: &ReportSettingsDraft) {
    let data = reports_store::dynamics_rows(conn, &to_filter(d)).unwrap_or_default();
    let (bars, max_val) = dynamics_bars(&data);
    let bars: Vec<ChartBar> = bars
        .into_iter()
        .map(|(label, value)| ChartBar {
            label: to_ss(&label),
            value,
            color: slint::Color::from_rgb_u8(0x3D, 0x5A, 0x80),
        })
        .collect();
    ui.set_report_max_value(max_val);
    ui.set_report_rows(ModelRc::new(slint::VecModel::from(Vec::<ReportRow>::new())));
    ui.set_report_bars(ModelRc::new(slint::VecModel::from(bars)));
    ui.set_report_slices(ModelRc::new(slint::VecModel::from(Vec::<ChartSlice>::new())));
}

// ---------- report_structure ----------
/// Структура операций: доли категорий (сначала расходы, при их отсутствии —
/// доходы) в круговой диаграмме.
pub fn report_structure(ui: &MainWindow, conn: &Connection, d: &ReportSettingsDraft) {
    // палитра долей круговой диаграммы (12 цветов по кругу)
    let colors: [(u8, u8, u8); 12] = [
        (0x3D, 0x5A, 0x80), (0xEE, 0x6C, 0x4D), (0x1E, 0x8E, 0x3E), (0xD9, 0x30, 0x25),
        (0x8E, 0x6C, 0xB7), (0x2A, 0x9D, 0x8F), (0xE0, 0xA8, 0x00), (0x5C, 0x6B, 0xC0),
        (0xC0, 0x5F, 0x6B), (0x7F, 0x8C, 0x8D), (0xA5, 0xBE, 0x00), (0x4D, 0x6B, 0xF6),
    ];
    let data: Vec<(String, f64)> = reports_store::structure_rows(conn, &to_filter(d)).unwrap_or_default();
    let total: f64 = data.iter().map(|(_, s)| *s).sum();
    let mut acc_angle = 0.0f64;
    let mut slices: Vec<ChartSlice> = Vec::new();
    for (i, (name, sum)) in data.iter().enumerate().take(12) {
        let angle = if total > 0.0 { sum / total * 360.0 } else { 0.0 };
        let (x1, y1) = angle_point(acc_angle);
        let (x2, y2) = angle_point(acc_angle + angle);
        slices.push(ChartSlice {
            label: to_ss(name),
            value: *sum as f32,
            color: slint::Color::from_rgb_u8(colors[i % 12].0, colors[i % 12].1, colors[i % 12].2),
            x1, y1, x2, y2,
            large: angle > 180.0,
            sweep: true,
            show: true,
            text: to_ss(&if total > 0.0 { format!("{:.0}%", sum / total * 100.0) } else { "0%".into() }),
        });
        acc_angle += angle;
    }
    ui.set_report_slices(ModelRc::new(slint::VecModel::from(slices)));
    ui.set_report_rows(ModelRc::new(slint::VecModel::from(Vec::<ReportRow>::new())));
    ui.set_report_bars(ModelRc::new(slint::VecModel::from(Vec::<ChartBar>::new())));
}

// ---------- floor_interval ----------
/// Начало интервала, в который попадает дата (для подписей строк «Раскладки»).
fn floor_interval(date: &str, interval: i32) -> Option<String> {
    let (y, m, d) = crate::helpers::parse_date_rus(date)?;
    let nd = chrono::NaiveDate::from_ymd_opt(y, m, d)?;
    match interval {
        4 => Some(format!("01.01.{:04}", y)),
        3 => {
            let q = (m - 1) / 3 * 3 + 1;
            Some(format!("01.{:02}.{:04}", q, y))
        }
        2 => Some(format!("01.{:02}.{:04}", m, y)),
        1 => {
            let wd = nd.weekday().num_days_from_monday() as i64;
            let mon = nd - chrono::Duration::days(wd);
            Some(format!("{:02}.{:02}.{:04}", mon.day(), mon.month(), mon.year()))
        }
        _ => Some(format!("{:02}.{:02}.{:04}", d, m, y)),
    }
}

// ---------- interval_unit ----------
/// Вид периода для periodic::add_period по индексу интервала.
fn interval_unit(interval: i32) -> &'static str {
    match interval {
        4 => "year",
        3 => "quarter",
        2 => "month",
        1 => "week",
        _ => "day",
    }
}

// ---------- date_buckets ----------
/// Начала интервалов от from до to включительно (не более 60 строк).
fn date_buckets(from: &str, to: &str, interval: i32) -> Vec<String> {
    let mut out = Vec::new();
    let Some(mut cur) = floor_interval(from, interval) else { return out };
    let Some(to_key) = date_to_key(to) else { return out };
    for _ in 0..60 {
        let Some(key) = date_to_key(&cur) else { break };
        if key > to_key {
            break;
        }
        out.push(cur.clone());
        let Some(next) = crate::periodic::add_period(&cur, interval_unit(interval), 1) else { break };
        cur = next;
    }
    out
}

// ---------- nice_step ----------
/// Округлённый шаг градации: 1/2/5 × 10^n (не меньше 1).
fn nice_step(raw: f64) -> f64 {
    if raw <= 0.0 {
        return 1.0;
    }
    let exp = raw.log10().floor();
    let base = 10f64.powf(exp);
    let v = raw / base;
    let m = if v <= 1.0 { 1.0 } else if v <= 2.0 { 2.0 } else if v <= 5.0 { 5.0 } else { 10.0 };
    (m * base).max(1.0)
}

// ---------- report_layout ----------
/// «Раскладка»: диапазоны дат на диапазоны сумм. Строки и столбцы можно
/// поменять местами (`layout_split`), интервал дат и шаг градации настраиваются.
pub fn report_layout(ui: &MainWindow, conn: &Connection, d: &ReportSettingsDraft) {
    let mut ops: Vec<(String, f64, i64)> = reports_store::layout_rows(conn, &to_filter(d)).unwrap_or_default();
    // Раскладка строится по расходам; при фильтре «Доходы» — по доходам.
    let want_income = d.direction == 1;
    ops.retain(|(_, _, inc)| (*inc == 1) == want_income);

    let now = chrono::Local::now();
    let from = if d.from.trim().is_empty() {
        ops.first().map(|x| x.0.clone()).unwrap_or_else(|| date_to_rus(now.year(), 1, 1))
    } else {
        d.from.to_string()
    };
    let to = if d.to.trim().is_empty() {
        ops.last().map(|x| x.0.clone()).unwrap_or_else(|| date_to_rus(now.year(), 12, 31))
    } else {
        d.to.to_string()
    };
    let interval = d.layout_interval.clamp(0, 4);
    let buckets = date_buckets(&from, &to, interval);
    let count = d.layout_count.clamp(2, 5) as usize;
    let max_sum = ops.iter().map(|x| x.1).fold(0.0f64, f64::max);
    let mut step = parse_f64(d.layout_step.as_ref());
    if step <= 0.0 {
        step = nice_step(max_sum / count as f64);
    }
    let currency = if d.currency_id > 0 { d.currency_id as i64 } else { national_currency_id(conn) };

    let labels: Vec<String> = (0..count)
        .map(|i| {
            let lo = step * i as f64;
            let hi = step * (i + 1) as f64;
            if i + 1 == count {
                format!("≥ {}", f64_to_str(lo))
            } else {
                format!("{}–{}", f64_to_str(lo), f64_to_str(hi))
            }
        })
        .collect();

    // матрица «интервал дат × градация суммы»
    let mut cells = vec![vec![0.0f64; count]; buckets.len()];
    let keys: Vec<String> = buckets.iter().filter_map(|b| date_to_key(b)).collect();
    for (date, sum, _) in &ops {
        let Some(k) = date_to_key(date) else { continue };
        let bi = keys.iter().rposition(|bk| *bk <= k).unwrap_or(0);
        let si = ((sum / step).floor() as usize).min(count - 1);
        if bi < cells.len() {
            cells[bi][si] += sum;
        }
    }

    let empty = || [String::new(), String::new(), String::new(), String::new(), String::new(), String::new()];
    let mut table: Vec<[String; 6]> = Vec::new();
    if d.layout_split == 1 {
        // строки — градации суммы, столбцы — интервалы дат (до 5 столбцов)
        let shown = buckets.len().min(5);
        let mut head = empty();
        head[0] = "Сумма \\ Дата".into();
        for j in 0..shown {
            head[j + 1] = if j + 1 == shown && buckets.len() > shown {
                "…".into()
            } else {
                buckets[j].clone()
            };
        }
        table.push(head);
        for i in 0..count {
            let mut row = empty();
            row[0] = labels[i].clone();
            for j in 0..shown {
                let v = if j + 1 == shown && buckets.len() > shown {
                    (j..buckets.len()).map(|k| cells[k][i]).sum::<f64>()
                } else {
                    cells[j][i]
                };
                if v != 0.0 {
                    row[j + 1] = format_amount(conn, v, currency);
                }
            }
            table.push(row);
        }
        let mut total = empty();
        total[0] = "Итого".into();
        for j in 0..shown {
            let v = if j + 1 == shown && buckets.len() > shown {
                (j..buckets.len()).map(|k| cells[k].iter().sum::<f64>()).sum::<f64>()
            } else {
                cells[j].iter().sum::<f64>()
            };
            if v != 0.0 {
                total[j + 1] = format_amount(conn, v, currency);
            }
        }
        table.push(total);
    } else {
        // строки — интервалы дат, столбцы — градации суммы
        let mut head = empty();
        head[0] = "Дата \\ Сумма".into();
        for (i, label) in labels.iter().enumerate() {
            head[i + 1] = label.clone();
        }
        table.push(head);
        for (b, bucket) in buckets.iter().enumerate() {
            let mut row = empty();
            row[0] = bucket.clone();
            for i in 0..count {
                if cells[b][i] != 0.0 {
                    row[i + 1] = format_amount(conn, cells[b][i], currency);
                }
            }
            table.push(row);
        }
        let mut total = empty();
        total[0] = "Итого".into();
        for i in 0..count {
            let v: f64 = cells.iter().map(|r| r[i]).sum();
            if v != 0.0 {
                total[i + 1] = format_amount(conn, v, currency);
            }
        }
        table.push(total);
    }

    let rows: Vec<ReportRow> = table
        .into_iter()
        .map(|r| ReportRow {
            c1: to_ss(&r[0]),
            c2: to_ss(&r[1]),
            c3: to_ss(&r[2]),
            c4: to_ss(&r[3]),
            c5: to_ss(&r[4]),
            c6: to_ss(&r[5]),
        })
        .collect();
    ui.set_report_rows(ModelRc::new(slint::VecModel::from(rows)));
    ui.set_report_bars(ModelRc::new(slint::VecModel::from(Vec::<ChartBar>::new())));
    ui.set_report_slices(ModelRc::new(slint::VecModel::from(Vec::<ChartSlice>::new())));
}

// ---------- report_total ----------
/// Общий баланс: доходы, расходы и сальдо по категориям с итоговой строкой.
pub fn report_total(ui: &MainWindow, conn: &Connection, d: &ReportSettingsDraft) {
    let data = reports_store::total_rows(conn, &to_filter(d)).unwrap_or_default();
    let mut rows = Vec::with_capacity(data.len() + 1);
    let mut inc_total = 0.0f64;
    let mut exp_total = 0.0f64;
    for (name, inc, exp_) in data {
        inc_total += inc;
        exp_total += exp_;
        rows.push(ReportRow {
            c1: to_ss(&name),
            c2: to_ss(&f64_to_str(inc)),
            c3: to_ss(&f64_to_str(exp_)),
            c4: to_ss(&f64_to_str(inc - exp_)),
            c5: SharedString::default(),
            c6: SharedString::default(),
        });
    }
    rows.push(ReportRow {
        c1: to_ss("Итого"),
        c2: to_ss(&f64_to_str(inc_total)),
        c3: to_ss(&f64_to_str(exp_total)),
        c4: to_ss(&f64_to_str(inc_total - exp_total)),
        c5: SharedString::default(),
        c6: SharedString::default(),
    });
    ui.set_report_rows(ModelRc::new(slint::VecModel::from(rows)));
    ui.set_report_bars(ModelRc::new(slint::VecModel::from(Vec::<ChartBar>::new())));
    ui.set_report_slices(ModelRc::new(slint::VecModel::from(Vec::<ChartSlice>::new())));
}

// ---------- report_settings_to_str ----------
/// Сериализует настройки отчёта в строку для хранения в шаблоне.
pub fn report_settings_to_str(d: &ReportSettingsDraft) -> String {
    format!(
        "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
        d.report_type, d.period, d.from, d.to, d.currency_id,
        if d.include_unconfirmed { 1 } else { 0 }, d.account_id, d.category_id, d.destination_id,
        d.address_id, d.flag_id, d.direction, d.sum_from, d.sum_to, d.accounts, d.categories,
        d.destinations, d.addresses, d.flags,
        if d.add_new_accounts { 1 } else { 0 },
        d.layout_split, d.layout_interval, d.layout_count, d.layout_step,
        d.chart_dim, d.chart_period
    )
}

// ---------- report_settings_from_str ----------
/// Разбирает строку настроек отчёта; при неверном формате возвращает `None`.
pub fn report_settings_from_str(s: &str) -> Option<ReportSettingsDraft> {
    let p: Vec<&str> = s.split('|').collect();
    if p.len() < 11 {
        return None;
    }
    // Старые шаблоны (11 полей) читаются с настройками по умолчанию
    // для множественного выбора.
    let at = |i: usize| p.get(i).copied().unwrap_or("");
    let d = ReportSettingsDraft {
        report_type: p[0].parse().ok()?,
        period: p[1].parse().ok()?,
        from: to_ss(p[2]),
        to: to_ss(p[3]),
        currency_id: p[4].parse().ok()?,
        include_unconfirmed: p[5].parse::<i32>().ok()? != 0,
        account_id: p[6].parse().ok()?,
        category_id: p[7].parse().ok()?,
        destination_id: p[8].parse().ok()?,
        address_id: p[9].parse().ok()?,
        flag_id: p[10].parse().ok()?,
        direction: at(11).parse().unwrap_or(0),
        sum_from: to_ss(at(12)),
        sum_to: to_ss(at(13)),
        accounts: to_ss(at(14)),
        categories: to_ss(at(15)),
        destinations: to_ss(at(16)),
        addresses: to_ss(at(17)),
        flags: to_ss(at(18)),
        add_new_accounts: at(19).parse::<i32>().unwrap_or(0) != 0,
        layout_split: at(20).parse().unwrap_or(0),
        layout_interval: at(21).parse().unwrap_or(2),
        layout_count: at(22).parse().unwrap_or(5),
        layout_step: to_ss(at(23)),
        chart_dim: at(24).parse().unwrap_or(0),
        chart_period: at(25).parse().unwrap_or(0),
    };
    Some(d)
}

// ---------- report_open_template ----------
/// Открывает диалог отчётов с настройками выбранного шаблона
/// (пункт меню «Отчеты → N Название»).
pub fn report_open_template(ui: &MainWindow, id: i64) {
    let conn = open_db().unwrap();
    if let Ok(settings) = conn.query_row(
        "SELECT settings FROM templates WHERE id = ?1",
        params![id],
        |r| r.get::<_, String>(0),
    ) && let Some(d) = report_settings_from_str(&settings)
    {
        ui.set_report_draft(d);
    }
    ui.set_report_dialog_visible(true);
}

// ---------- report_template_action ----------
/// Выполняет действие над шаблоном отчёта: save, delete или load.
pub fn report_template_action(ui: &MainWindow, action: String) {
    let conn = open_db().unwrap();
    match action.as_str() {
        "save" => {
            let d = ui.get_report_draft();
            let name = default_template_name();
            let _ = conn.execute_logged("INSERT INTO templates (name, settings) VALUES (?1, ?2)",
                params![name, report_settings_to_str(&d)]);
        }
        "delete" => {
            let idx = ui.get_report_idx_template();
            if idx >= 0
                && let Some(t) = ui.get_templates().row_data(idx as usize) {
                    let _ = conn.execute_logged("DELETE FROM templates WHERE id = ?1", params![t.id as i64]);
                }
        }
        "new" => {
            // «Новый» — сброс настройки к значениям по умолчанию
            ui.set_report_idx_template(-1);
            ui.set_report_draft(ReportSettingsDraft::default());
        }
        "load" => {
            let idx = ui.get_report_idx_template();
            if idx >= 0
                && let Some(t) = ui.get_templates().row_data(idx as usize)
                    && let Ok(settings) = conn.query_row(
                        "SELECT settings FROM templates WHERE id = ?1",
                        params![t.id as i64],
                        |r| r.get::<_, String>(0),
                    )
                        && let Some(d) = report_settings_from_str(&settings) {
                            ui.set_report_draft(d);
                        }
        }
        _ => {}
    }
    refresh_templates(ui, &conn);
}

// ---------- refresh_templates ----------
/// Перечитывает список шаблонов отчёта из БД в модель UI.
pub fn refresh_templates(ui: &MainWindow, conn: &Connection) {
    let tm: Vec<ComboItem> = conn
        .prepare("SELECT id, name FROM templates ORDER BY name")
        .unwrap()
        .query_map([], |r| Ok(ComboItem { id: r.get(0)?, text: to_ss(&r.get::<_, String>(1)?) }))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    ui.set_templates(ModelRc::new(slint::VecModel::from(tm)));
}

// ---------- default_template_name ----------
/// Имя нового шаблона по текущей дате и времени.
pub fn default_template_name() -> String {
    let now = chrono::Local::now();
    format!("Шаблон от {:02}.{:02}.{:04} {:02}:{:02}", now.day(), now.month(), now.year(), now.hour(), now.minute())
}

// ---------- report_export_csv ----------
/// Экспортирует строки отчёта в файл CSV.
pub fn report_export_csv(ui: &MainWindow) {
    let mut csv = String::from("Колонка1;Колонка2;Колонка3;Колонка4;Колонка5;Колонка6\r\n");
    for r in ui.get_report_rows().iter() {
        csv.push_str(&format!("{};{};{};{};{};{}\r\n",
            csv_field(&r.c1), csv_field(&r.c2), csv_field(&r.c3),
            csv_field(&r.c4), csv_field(&r.c5), csv_field(&r.c6)));
    }
    save_export(ui, "CSV", "csv", &csv);
}

// ---------- csv_field ----------
// Разделитель и кавычки внутри значения ломают разметку, поэтому поля с ними
// берутся в кавычки, а внутренние кавычки удваиваются.
fn csv_field(s: &SharedString) -> String {
    let t = s.to_string();
    if t.contains(';') || t.contains('"') || t.contains('\n') || t.contains('\r') {
        format!("\"{}\"", t.replace('"', "\"\""))
    } else {
        t
    }
}

// ---------- report_export_html ----------
/// Экспортирует строки отчёта в HTML-таблицу.
pub fn report_export_html(ui: &MainWindow) {
    let mut html = String::from("<html><head><meta charset=\"utf-8\"></head><body><table border=\"1\">");
    for r in ui.get_report_rows().iter() {
        html.push_str(&format!("<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            html_escape(&r.c1), html_escape(&r.c2), html_escape(&r.c3),
            html_escape(&r.c4), html_escape(&r.c5), html_escape(&r.c6)));
    }
    html.push_str("</table></body></html>");
    save_export(ui, "HTML", "html", &html);
}

// ---------- report_export_word ----------
/// Экспортирует строки отчёта в документ Word (.docx).
pub fn report_export_word(ui: &MainWindow) {
    let Some(path) = export_path("Word", "docx") else { return };
    let rows = collect_rows(ui);
    let title = ui.get_report_title().to_string();
    match write_docx(&path, &title, &rows) {
        Ok(()) => info_dialog(ui, "Экспорт", &format!("Отчёт сохранён в {}", path.display())),
        Err(e) => info_dialog(ui, "Экспорт", &format!("Не удалось сохранить файл: {}", e)),
    }
}

// ---------- report_export_excel ----------
/// Экспортирует строки отчёта в книгу Excel (.xlsx).
pub fn report_export_excel(ui: &MainWindow) {
    let Some(path) = export_path("Excel", "xlsx") else { return };
    let rows = collect_rows(ui);
    let title = ui.get_report_title().to_string();
    match write_xlsx(&path, &title, &rows) {
        Ok(()) => info_dialog(ui, "Экспорт", &format!("Отчёт сохранён в {}", path.display())),
        Err(e) => info_dialog(ui, "Экспорт", &format!("Не удалось сохранить файл: {}", e)),
    }
}

// ---------- collect_rows ----------
/// Строки отчёта как массивы из шести текстовых колонок.
fn collect_rows(ui: &MainWindow) -> Vec<[String; 6]> {
    ui.get_report_rows()
        .iter()
        .map(|r| [
            r.c1.to_string(),
            r.c2.to_string(),
            r.c3.to_string(),
            r.c4.to_string(),
            r.c5.to_string(),
            r.c6.to_string(),
        ])
        .collect()
}

// ---------- write_docx ----------
/// Собирает .docx: заголовок отчёта и таблица шести колонок.
fn write_docx(path: &std::path::Path, title: &str, rows: &[[String; 6]]) -> Result<(), String> {
    use docx_rs::{ Docx, Paragraph, Run, Table, TableCell, TableRow };

    let mut table = Table::new(Vec::<TableRow>::new());
    for row in rows {
        let cells: Vec<TableCell> = row
            .iter()
            .map(|text| TableCell::new().add_paragraph(Paragraph::new().add_run(Run::new().add_text(text.clone()))))
            .collect();
        table = table.add_row(TableRow::new(cells));
    }
    let docx = Docx::new()
        .add_paragraph(Paragraph::new().add_run(Run::new().add_text(title.to_string()).bold()))
        .add_table(table);
    let file = std::fs::File::create(path).map_err(|e| e.to_string())?;
    docx.build().pack(file).map_err(|e| e.to_string())
}

// ---------- write_xlsx ----------
/// Собирает .xlsx: заголовок, шапка колонок и строки отчёта.
fn write_xlsx(path: &std::path::Path, title: &str, rows: &[[String; 6]]) -> Result<(), String> {
    use rust_xlsxwriter::{ Format, Workbook };

    let mut book = Workbook::new();
    let sheet = book.add_worksheet();
    let bold = Format::new().set_bold();
    sheet.write_string_with_format(0, 0, title, &bold).map_err(|e| e.to_string())?;
    for (c, head) in ["Колонка1", "Колонка2", "Колонка3", "Колонка4", "Колонка5", "Колонка6"]
        .iter()
        .enumerate()
    {
        sheet
            .write_string_with_format(1, c as u16, *head, &bold)
            .map_err(|e| e.to_string())?;
        sheet.set_column_width(c as u16, 18.0).map_err(|e| e.to_string())?;
    }
    for (r, row) in rows.iter().enumerate() {
        for (c, text) in row.iter().enumerate() {
            let row_idx = (r + 2) as u32;
            match as_number(text) {
                Some(n) => sheet.write_number(row_idx, c as u16, n).map_err(|e| e.to_string())?,
                None => sheet
                    .write_string(row_idx, c as u16, text)
                    .map_err(|e| e.to_string())?,
            };
        }
    }
    book.save(path).map_err(|e| e.to_string())
}

// ---------- as_number ----------
/// Число из строки отчёта (пробелы и запятая допускаются), иначе None.
fn as_number(s: &str) -> Option<f64> {
    let t = s.trim().replace(' ', "").replace(',', ".");
    if t.is_empty() || !t.chars().all(|c| c.is_ascii_digit() || c == '.' || c == '-') {
        return None;
    }
    t.parse().ok()
}

// ---------- export_path ----------
/// Диалог выбора файла для экспорта; None — пользователь отменил.
fn export_path(kind: &str, ext: &str) -> Option<std::path::PathBuf> {
    let default_name = format!("report_{}.{}", chrono::Local::now().format("%Y%m%d_%H%M%S"), ext);
    rfd::FileDialog::new()
        .set_title(format!("Экспорт отчёта в {}", kind))
        .set_file_name(&default_name)
        .add_filter(kind, &[ext])
        .save_file()
}

// ---------- html_escape_str ----------
/// Экранирует HTML-спецсимволы в обычной строке.
fn html_escape_str(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

// ---------- report_print_html ----------
/// Печатная HTML-форма отчёта: A4 landscape, заголовок и таблица.
fn report_print_html(ui: &MainWindow) -> String {
    let title = ui.get_report_title().to_string();
    let mut html = String::from("<!DOCTYPE html><html lang=\"ru\"><head><meta charset=\"utf-8\"><title>");
    html.push_str(&html_escape_str(&title));
    html.push_str(
        "</title><style>@page{size:A4 landscape;margin:12mm}\
         body{font-family:Arial,Helvetica,sans-serif;font-size:10pt;color:#1F2933}\
         h1{font-size:14pt;margin:0 0 8px 0}\
         table{border-collapse:collapse;width:100%}\
         td,th{border:1px solid #999;padding:4px 6px;vertical-align:top}\
         th{background:#E4EAF1;text-align:left}</style></head><body>",
    );
    html.push_str(&format!("<h1>{}</h1>", html_escape_str(&title)));
    html.push_str(
        "<table><thead><tr><th>Колонка1</th><th>Колонка2</th><th>Колонка3</th>\
         <th>Колонка4</th><th>Колонка5</th><th>Колонка6</th></tr></thead><tbody>",
    );
    for r in ui.get_report_rows().iter() {
        html.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
            html_escape(&r.c1),
            html_escape(&r.c2),
            html_escape(&r.c3),
            html_escape(&r.c4),
            html_escape(&r.c5),
            html_escape(&r.c6),
        ));
    }
    html.push_str("</tbody></table></body></html>");
    html
}

// ---------- report_print_pdf ----------
/// Печать отчёта: HTML-форма конвертируется в PDF headless-браузером.
pub fn report_print_pdf(ui: &MainWindow) {
    let default_name = format!("report_{}.pdf", chrono::Local::now().format("%Y%m%d_%H%M%S"));
    let Some(path) = rfd::FileDialog::new()
        .set_title("Печать отчёта в PDF")
        .set_file_name(&default_name)
        .add_filter("PDF", &["pdf"])
        .save_file()
    else {
        return;
    };
    let html = report_print_html(ui);
    match html_to_pdf(&html, &path) {
        Ok(()) => info_dialog(ui, "Печать", &format!("PDF сохранён в {}", path.display())),
        Err(e) => info_dialog(ui, "Печать", &e),
    }
}

// ---------- html_to_pdf ----------
/// Сохраняет HTML во временный файл и печатает его в PDF через Edge/Chrome.
fn html_to_pdf(html: &str, pdf: &std::path::Path) -> Result<(), String> {
    let html_path = std::env::temp_dir().join(format!("decart_report_{}.html", std::process::id()));
    std::fs::write(&html_path, html).map_err(|e| format!("Не удалось записать HTML: {}", e))?;
    let url = format!("file:///{}", html_path.to_string_lossy().replace('\\', "/"));
    let Some(browser) = find_browser() else {
        let _ = open_file(&html_path);
        return Err(format!(
            "Не найден браузер для печати PDF. HTML открыт: {}",
            html_path.display()
        ));
    };
    let out = format!("--print-to-pdf={}", pdf.display());
    let status = std::process::Command::new(&browser)
        .args(["--headless", "--disable-gpu", "--no-pdf-header-footer", &out, &url])
        .status()
        .map_err(|e| format!("Не удалось запустить браузер: {}", e))?;
    let _ = std::fs::remove_file(&html_path);
    if !status.success() || !pdf.exists() {
        return Err("Браузер не создал PDF. Попробуйте ещё раз.".into());
    }
    Ok(())
}

// ---------- find_browser ----------
/// Ищет Edge/Chrome для headless-печати: известные пути, затем PATH.
fn find_browser() -> Option<std::path::PathBuf> {
    let candidates = [
        r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
        r"C:\Program Files\Google\Chrome\Application\chrome.exe",
        r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
        "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
    ];
    for c in candidates {
        let p = std::path::PathBuf::from(c);
        if p.exists() {
            return Some(p);
        }
    }
    for name in ["msedge", "chrome", "google-chrome", "chromium", "chromium-browser"] {
        if std::process::Command::new(name).arg("--version").output().is_ok() {
            return Some(std::path::PathBuf::from(name));
        }
    }
    None
}

// ---------- open_file ----------
/// Открывает файл программой по умолчанию (запасной вариант без PDF).
fn open_file(path: &std::path::Path) -> std::io::Result<()> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("cmd").args(["/C", "start", "", &path.to_string_lossy()]).spawn()?;
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg(path).spawn()?;
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open").arg(path).spawn()?;
    }
    Ok(())
}

// ---------- html_escape ----------
/// Экранирует HTML-спецсимволы для безопасной вставки в разметку.
fn html_escape(s: &SharedString) -> String {
    s.to_string()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

// ---------- save_export ----------
// Путь выбирает пользователь; отказ от диалога не считается ошибкой.
fn save_export(ui: &MainWindow, kind: &str, ext: &str, data: &str) {
    let default_name = format!("report_{}.{}", chrono::Local::now().format("%Y%m%d_%H%M%S"), ext);
    let file = rfd::FileDialog::new()
        .set_title(format!("Экспорт отчёта в {}", kind))
        .set_file_name(&default_name)
        .add_filter(kind, &[ext])
        .save_file();
    let Some(path) = file else {
        return;
    };
    match std::fs::write(&path, data) {
        Ok(()) => info_dialog(ui, "Экспорт", &format!("Отчёт сохранён в {}", path.display())),
        Err(e) => info_dialog(ui, "Экспорт", &format!("Не удалось сохранить файл: {}", e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(ym: &str, inc: f64, exp: f64) -> (String, f64, f64) {
        (ym.to_string(), inc, exp)
    }

    #[test]
    fn print_html_escapes_special_chars() {
        assert_eq!(html_escape_str("<Итого &>"), "&lt;Итого &amp;&gt;");
    }

    #[test]
    fn layout_intervals_are_floored_to_period_start() {
        assert_eq!(floor_interval("15.02.2026", 2).as_deref(), Some("01.02.2026"));
        assert_eq!(floor_interval("15.02.2026", 3).as_deref(), Some("01.01.2026"));
        assert_eq!(floor_interval("15.02.2026", 4).as_deref(), Some("01.01.2026"));
        // 15.02.2026 — воскресенье, начало недели 09.02.2026
        assert_eq!(floor_interval("15.02.2026", 1).as_deref(), Some("09.02.2026"));
    }

    #[test]
    fn layout_buckets_cover_the_range() {
        let b = date_buckets("15.01.2026", "20.03.2026", 2);
        assert_eq!(b, vec!["01.01.2026", "01.02.2026", "01.03.2026"]);
        let q = date_buckets("15.02.2026", "15.11.2026", 3);
        assert_eq!(q, vec!["01.01.2026", "01.04.2026", "01.07.2026", "01.10.2026"]);
    }

    #[test]
    fn layout_step_is_rounded_nicely() {
        assert_eq!(nice_step(246.8), 500.0);
        assert_eq!(nice_step(1234.0), 2000.0);
        assert_eq!(nice_step(0.0), 1.0);
    }

    #[test]
    fn docx_export_produces_zip_package() {
        let path = std::env::temp_dir().join(format!("decart_export_{}.docx", std::process::id()));
        let rows = vec![["Дата".to_string(), "Сумма".to_string(), "100".to_string(), "".to_string(), "".to_string(), "Итог".to_string()]];
        write_docx(&path, "Отчёт", &rows).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(&bytes[0..2], b"PK", "docx — это zip-контейнер");
        assert!(bytes.len() > 1000);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn xlsx_export_produces_zip_package() {
        let path = std::env::temp_dir().join(format!("decart_export_{}.xlsx", std::process::id()));
        let rows = vec![["Дата".to_string(), "Сумма".to_string(), "100".to_string(), "".to_string(), "".to_string(), "Итог".to_string()]];
        write_xlsx(&path, "Отчёт", &rows).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(&bytes[0..2], b"PK", "xlsx — это zip-контейнер");
        assert!(bytes.len() > 1000);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn as_number_accepts_russian_amounts() {
        assert_eq!(as_number("1 234,50"), Some(1234.5));
        assert_eq!(as_number("-7"), Some(-7.0));
        assert_eq!(as_number("12.03.2026"), None);
        assert_eq!(as_number("Итого"), None);
    }

    #[test]
    fn dynamics_splits_same_month_of_different_years() {
        // Было багом: 03.2024 и 03.2025 схлопывались в один столбец «Мар».
        let data = vec![row("202403", 100.0, 0.0), row("202503", 0.0, 200.0)];
        let (bars, max) = dynamics_bars(&data);
        assert_eq!(bars.len(), 13, "должны идти все месяцы между мартами");
        assert_eq!(bars[0].0, "Мар 24");
        assert_eq!(bars[12].0, "Мар 25");
        assert_eq!(max, 200.0);
    }

    #[test]
    fn dynamics_fills_gaps_with_zero() {
        let data = vec![row("202601", 50.0, 0.0), row("202603", 0.0, 70.0)];
        let (bars, _) = dynamics_bars(&data);
        assert_eq!(bars.len(), 3);
        assert_eq!(bars[1].1, 0.0, "февраль без операций — нулевой столбец");
    }

    #[test]
    fn dynamics_within_one_year_omits_year() {
        let data = vec![row("202601", 50.0, 0.0), row("202602", 0.0, 60.0)];
        let (bars, _) = dynamics_bars(&data);
        assert_eq!(bars[0].0, "Янв");
        assert_eq!(bars[1].0, "Фев");
    }

    #[test]
    fn dynamics_handles_empty_and_garbage() {
        let (bars, max) = dynamics_bars(&[]);
        assert!(bars.is_empty());
        assert_eq!(max, 0.0);

        let (bars, _) = dynamics_bars(&[row("", 1.0, 2.0)]);
        assert_eq!(bars.len(), 1);
        assert_eq!(bars[0].0, "Янв");
    }

    #[test]
    fn dynamics_uses_max_of_income_and_expense() {
        let (bars, _) = dynamics_bars(&[row("202601", 10.0, 30.0)]);
        assert_eq!(bars[0].1, 30.0);
    }

    #[test]
    fn settings_roundtrip_keeps_multiselect() {
        let d = ReportSettingsDraft {
            report_type: 2,
            accounts: "1,2".into(),
            flags: "a".into(),
            direction: 1,
            sum_from: "10".into(),
            add_new_accounts: true,
            ..Default::default()
        };
        let back = report_settings_from_str(&report_settings_to_str(&d)).unwrap();
        assert_eq!(back.accounts, "1,2");
        assert_eq!(back.flags, "a");
        assert_eq!(back.direction, 1);
        assert_eq!(back.sum_from, "10");
        assert!(back.add_new_accounts);
    }

    #[test]
    fn old_template_format_still_parses() {
        let d = report_settings_from_str("1|2|01.01.2020|31.12.2020|3|1|5|0|0|0|0").unwrap();
        assert_eq!(d.report_type, 1);
        assert_eq!(d.currency_id, 3);
        assert!(d.include_unconfirmed);
        assert_eq!(d.accounts, "");
        assert_eq!(d.direction, 0);
    }
}
