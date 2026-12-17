//! Декарт 2026 — окно настройки фильтра закладки.
//!
//! Диалог задаёт период, список объектов (счета, категории, назначения,
//! адреса, флаги), сумму и валюту фильтра; хранит его сериализованным в
//! поле `filter` закладки или раздела и управляет шаблонами фильтра.

use crate::ui_model::ListModel;
use rusqlite::{params, Connection};
use chrono::{Datelike, Duration, NaiveDate};
use crate::{ComboItem, FilterSettings, MainWindow};
use crate::db::{ open_db, ExecLogger };
use crate::helpers::{build_calendar, cal_date, cal_shift, name_by_id, to_ss};

// ---------- Сериализация фильтра ----------
/// Сериализует настройки фильтра в строку с префиксом `FS`.
fn fs_serialize(f: &FilterSettings) -> String {
    format!("FS|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
        f.period, f.from, f.to, f.direction, f.currency_id,
        if f.sum_enabled { 1 } else { 0 }, f.sum_from, f.sum_to, f.list_type,
        if f.exclude_all { 1 } else { 0 }, if f.add_new_accounts { 1 } else { 0 }, f.sel)
}

/// Разбирает строку фильтра; возвращает `None` при неверном формате.
pub fn fs_deserialize(s: &str) -> Option<FilterSettings> {
    let p: Vec<&str> = s.split('|').collect();
    if p.len() < 13 || p[0] != "FS" {
        return None;
    }
    let f = FilterSettings {
        period: p[1].parse().ok()?,
        from: to_ss(p[2]),
        to: to_ss(p[3]),
        direction: p[4].parse().ok()?,
        currency_id: p[5].parse().ok()?,
        sum_enabled: p[6].parse::<i32>().ok()? != 0,
        sum_from: to_ss(p[7]),
        sum_to: to_ss(p[8]),
        list_type: p[9].parse().ok()?,
        exclude_all: p[10].parse::<i32>().ok()? != 0,
        add_new_accounts: p[11].parse::<i32>().ok()? != 0,
        sel: to_ss(p[12]),
        ..FilterSettings::default()
    };
    Some(f)
}

// ---------- refresh_filter_templates ----------
/// Перечитывает список шаблонов фильтра из БД в модель UI.
fn refresh_filter_templates(ui: &MainWindow, conn: &Connection) {
    let tm: Vec<ComboItem> = conn
        .prepare("SELECT id, name FROM templates ORDER BY name")
        .unwrap()
        .query_map([], |r| Ok(ComboItem { id: r.get(0)?, text: to_ss(&r.get::<_, String>(1)?) }))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    ui.set_filter_templates(ListModel::from(tm));
    ui.set_filter_template_idx(-1);
}

// ---------- load_fs_currencies ----------
/// Загружает валюты (национальная — первой) и выбирает `need_id`.
fn load_fs_currencies(ui: &MainWindow, conn: &Connection, need_id: i32) {
    let rows: Vec<ComboItem> = conn
        .prepare("SELECT id, name FROM currencies ORDER BY is_national DESC, name")
        .unwrap()
        .query_map([], |r| Ok(ComboItem { id: r.get(0)?, text: to_ss(&r.get::<_, String>(1)?) }))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    let idx = rows.iter().position(|c| c.id == need_id).unwrap_or(0);
    ui.set_filter_currencies(ListModel::from(rows));
    ui.set_filter_currency_idx(idx as i32);
}

// ---------- sel_to_set / set_to_sel ----------
/// Разбирает список id из строки через запятую в множество.
fn sel_to_set(s: &str) -> std::collections::HashSet<i64> {
    s.split(',')
        .filter_map(|v| v.trim().parse::<i64>().ok())
        .collect()
}

/// Собирает id в строку через запятую.
fn set_to_sel(ids: &[i64]) -> String {
    ids.iter()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

/// Разбирает строку выбранных id в отсортированный список (для фильтра таблицы).
pub fn fs_parse_sel(s: &str) -> Vec<i64> {
    let mut v: Vec<i64> = sel_to_set(s).into_iter().collect();
    v.sort_unstable();
    v
}

// ---------- fs_label ----------
/// Текстовая подпись сохранённого фильтра закладки для строки статуса.
pub fn fs_label(conn: &Connection, f: &FilterSettings) -> String {
    let mut parts = Vec::new();
    let from = f.from.trim();
    let to = f.to.trim();
    if !from.is_empty() || !to.is_empty() {
        parts.push(format!(
            "период {} — {}",
            if from.is_empty() { "…" } else { from },
            if to.is_empty() { "…" } else { to },
        ));
    }
    match f.direction {
        1 => parts.push("расходы".into()),
        2 => parts.push("доходы".into()),
        _ => {}
    }
    if f.currency_id > 0 {
        let name = name_by_id(conn, "currencies", f.currency_id as i64)
            .unwrap_or_else(|| format!("#{}", f.currency_id));
        parts.push(format!("валюта: {name}"));
    }
    if f.sum_enabled {
        let a = f.sum_from.trim();
        let b = f.sum_to.trim();
        if !a.is_empty() || !b.is_empty() {
            parts.push(format!(
                "сумма {} — {}",
                if a.is_empty() { "…" } else { a },
                if b.is_empty() { "…" } else { b },
            ));
        }
    }
    let ids = fs_parse_sel(&f.sel);
    if !ids.is_empty() {
        let table = match f.list_type {
            1 => "categories",
            2 => "destinations",
            3 => "addresses",
            4 => "flags",
            _ => "accounts",
        };
        let names: Vec<String> = ids
            .iter()
            .map(|id| name_by_id(conn, table, *id).unwrap_or_else(|| format!("#{id}")))
            .collect();
        let what = match f.list_type {
            1 => "категории",
            2 => "назначения",
            3 => "адресаты",
            4 => "метки",
            _ => "счета",
        };
        parts.push(format!(
            "{}{}: {}",
            what,
            if f.exclude_all { ", кроме" } else { "" },
            names.join(", "),
        ));
    }
    if parts.is_empty() {
        "Фильтр: нет".into()
    } else {
        format!("Фильтр: {}", parts.join("; "))
    }
}

// ---------- list_items ----------
/// Список объектов фильтра по типу: 0 — счета, 1 — категории, 2 — назначения,
/// 3 — адреса, 4 — флаги.
fn list_items(conn: &Connection, t: i32) -> Vec<ComboItem> {
    let table = match t {
        1 => "categories",
        2 => "destinations",
        3 => "addresses",
        4 => "flags",
        _ => "accounts",
    };
    let sql = format!("SELECT id, name FROM {} ORDER BY name", table);
    conn.prepare(&sql)
        .unwrap()
        .query_map([], |r| Ok(ComboItem { id: r.get(0)?, text: to_ss(&r.get::<_, String>(1)?) }))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default()
}

// ---------- rebuild_fs_list ----------
/// Перестраивает список объектов и отметки выбранных в UI.
fn rebuild_fs_list(ui: &MainWindow, conn: &Connection) {
    let f = ui.get_filter_settings();
    let items = list_items(conn, f.list_type);
    let set = sel_to_set(&f.sel);
    let checked: Vec<bool> = items.iter().map(|it| set.contains(&(it.id as i64)) || set.is_empty()).collect();
    ui.set_filter_list(ListModel::from(items));
    ui.set_filter_checked(ListModel::from(checked));
}

// ---------- sync_sel ----------
/// Переносит отметки списка в строку выбранных id фильтра.
fn sync_sel(ui: &MainWindow) {
    let list: Vec<ComboItem> = ui.get_filter_list().iter().collect();
    let checked: Vec<bool> = ui.get_filter_checked().iter().collect();
    let ids: Vec<i64> = list
        .iter()
        .enumerate()
        .filter(|(i, _)| *i < checked.len() && checked[*i])
        .map(|(_, it)| it.id as i64)
        .collect();
    let mut f = ui.get_filter_settings();
    f.sel = to_ss(&set_to_sel(&ids));
    ui.set_filter_settings(f);
}

// ---------- open_filter_settings ----------
/// Открывает диалог: грузит фильтр текущей закладки/раздела, валюты и список.
pub fn open_filter_settings(ui: &MainWindow) {
    let conn = open_db().unwrap();
    refresh_filter_templates(ui, &conn);
    let mut f = FilterSettings::default();
    if ui.get_settings_tab() == 1 {
        let sec = ui.get_settings_section_draft();
        if sec.id > 0
            && let Ok(stored) = conn.query_row(
                "SELECT filter FROM sections WHERE id = ?1",
                params![sec.id as i64],
                |r| r.get::<_, String>(0),
            )
                && let Some(v) = fs_deserialize(&stored) {
                    f = v;
                }
    } else {
        let bm = ui.get_settings_bookmark_draft();
        if bm.id > 0
            && let Ok(stored) = conn.query_row(
                "SELECT filter FROM bookmarks WHERE id = ?1",
                params![bm.id as i64],
                |r| r.get::<_, String>(0),
            )
                && let Some(v) = fs_deserialize(&stored) {
                    f = v;
                }
    }
    load_fs_currencies(ui, &conn, f.currency_id);
    // текущая позиция курса валют в черновике по умолчанию
    let cur_list: Vec<ComboItem> = ui.get_filter_currencies().iter().collect();
    let cur_idx = cur_list.iter().position(|c| c.id == f.currency_id)
        .map(|i| i as i32)
        .unwrap_or(0);
    f.currency_idx = cur_idx;
    ui.set_filter_settings(f.clone());
    ui.set_filter_period_idx(f.period);
    ui.set_filter_currency_idx(cur_idx);
    rebuild_fs_list(ui, &conn);
    ui.set_filter_settings_visible(true);
}

// ---------- Периоды ----------
/// Форматирует дату как ДД.ММ.ГГГГ.
fn fmt_nd(d: NaiveDate) -> String {
    format!("{:02}.{:02}.{:04}", d.day(), d.month(), d.year())
}

/// Границы периода (ДД.ММ.ГГГГ) по индексу UI: 0 — всё время, 2 — сегодня,
/// 4–5 — текущая/прошлая неделя, 6–7 — месяц, 8–9 — квартал, 10–11 — год,
/// 12–16 — будущие периоды, 17 — до сегодня (иначе — от сегодня).
fn compute_period(idx: i32) -> (String, String) {
    let today = chrono::Local::now().date_naive();
    let wd = today.weekday().num_days_from_monday();
    match idx {
        0 | 1 => (String::new(), String::new()),
        2 => { let s = fmt_nd(today); (s.clone(), s) }
        3 => { let s = fmt_nd(today - Duration::days(1)); (s.clone(), s) }
        4 => {
            let from = today - Duration::days(wd as i64);
            (fmt_nd(from), fmt_nd(from + Duration::days(6)))
        }
        5 => {
            let from = today - Duration::days(wd as i64 + 7);
            (fmt_nd(from), fmt_nd(from + Duration::days(6)))
        }
        6 => {
            let from = NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap();
            let to = if today.month() == 12 {
                NaiveDate::from_ymd_opt(today.year() + 1, 1, 1).unwrap() - Duration::days(1)
            } else {
                NaiveDate::from_ymd_opt(today.year(), today.month() + 1, 1).unwrap() - Duration::days(1)
            };
            (fmt_nd(from), fmt_nd(to))
        }
        7 => {
            let (ym, mm) = if today.month() == 1 { (today.year() - 1, 12) } else { (today.year(), today.month() - 1) };
            let from = NaiveDate::from_ymd_opt(ym, mm, 1).unwrap();
            let to = NaiveDate::from_ymd_opt(today.year(), today.month(), 1).unwrap() - Duration::days(1);
            (fmt_nd(from), fmt_nd(to))
        }
        8 => {
            let q = ((today.month() - 1) / 3) * 3 + 1;
            let from = NaiveDate::from_ymd_opt(today.year(), q, 1).unwrap();
            let to = if q + 3 > 12 {
                NaiveDate::from_ymd_opt(today.year() + 1, 1, 1).unwrap() - Duration::days(1)
            } else {
                NaiveDate::from_ymd_opt(today.year(), q + 3, 1).unwrap() - Duration::days(1)
            };
            (fmt_nd(from), fmt_nd(to))
        }
        9 => {
            let cur_q = (today.month() - 1) / 3 + 1;
            let (yq, qq) = if cur_q == 1 { (today.year() - 1, 10) } else { (today.year(), (cur_q - 2) * 3 + 1) };
            let from = NaiveDate::from_ymd_opt(yq, qq, 1).unwrap();
            let to = NaiveDate::from_ymd_opt(yq, qq + 3, 1).unwrap() - Duration::days(1);
            (fmt_nd(from), fmt_nd(to))
        }
        10 => {
            (fmt_nd(NaiveDate::from_ymd_opt(today.year(), 1, 1).unwrap()),
                fmt_nd(NaiveDate::from_ymd_opt(today.year(), 12, 31).unwrap()))
        }
        11 => {
            (fmt_nd(NaiveDate::from_ymd_opt(today.year() - 1, 1, 1).unwrap()),
                fmt_nd(NaiveDate::from_ymd_opt(today.year() - 1, 12, 31).unwrap()))
        }
        12 => { let s = fmt_nd(today + Duration::days(1)); (s.clone(), s) }
        13 => {
            let from = today + Duration::days(7 - wd as i64);
            (fmt_nd(from), fmt_nd(from + Duration::days(6)))
        }
        14 => {
            let (ym, mm) = if today.month() == 12 { (today.year() + 1, 1) } else { (today.year(), today.month() + 1) };
            let from = NaiveDate::from_ymd_opt(ym, mm, 1).unwrap();
            let to = if mm == 12 {
                NaiveDate::from_ymd_opt(ym + 1, 1, 1).unwrap() - Duration::days(1)
            } else {
                NaiveDate::from_ymd_opt(ym, mm + 1, 1).unwrap() - Duration::days(1)
            };
            (fmt_nd(from), fmt_nd(to))
        }
        15 => {
            let cur_q = (today.month() - 1) / 3 + 1;
            let (yq, qq) = if cur_q == 4 { (today.year() + 1, 1) } else { (today.year(), cur_q * 3 + 1) };
            let from = NaiveDate::from_ymd_opt(yq, qq, 1).unwrap();
            let to = if qq + 3 > 12 {
                NaiveDate::from_ymd_opt(yq + 1, 1, 1).unwrap() - Duration::days(1)
            } else {
                NaiveDate::from_ymd_opt(yq, qq + 3, 1).unwrap() - Duration::days(1)
            };
            (fmt_nd(from), fmt_nd(to))
        }
        16 => {
            (fmt_nd(NaiveDate::from_ymd_opt(today.year() + 1, 1, 1).unwrap()),
                fmt_nd(NaiveDate::from_ymd_opt(today.year() + 1, 12, 31).unwrap()))
        }
        17 => (String::new(), fmt_nd(today)),
        _ => (fmt_nd(today), String::new()),
    }
}

// ---------- period_changed ----------
/// Применяет выбранный период: пересчитывает даты «с» и «по».
pub fn fs_period_changed(ui: &MainWindow, id: i32) {
    let (from, to) = compute_period(id);
    let mut f = ui.get_filter_settings();
    f.period = id;
    f.from = to_ss(&from);
    f.to = to_ss(&to);
    ui.set_filter_settings(f);
}

// ---------- currency_changed ----------
/// Переключает валюту фильтра и синхронизирует индекс списка.
pub fn fs_currency_changed(ui: &MainWindow, id: i32) {
    let list: Vec<ComboItem> = ui.get_filter_currencies().iter().collect();
    let idx = list.iter().position(|c| c.id == id).unwrap_or(0) as i32;
    let mut f = ui.get_filter_settings();
    f.currency_id = id;
    f.currency_idx = idx;
    ui.set_filter_settings(f);
    ui.set_filter_currency_idx(idx);
}

// ---------- list_type_changed ----------
/// Переключает тип списка объектов и перестраивает его.
pub fn fs_list_type_changed(ui: &MainWindow, t: i32) {
    let mut f = ui.get_filter_settings();
    f.list_type = t;
    ui.set_filter_settings(f);
    let conn = open_db().unwrap();
    rebuild_fs_list(ui, &conn);
}

// ---------- check_toggled ----------
/// Обновляет отметку элемента списка и пересобирает строку выбранных id.
pub fn fs_check_toggled(ui: &MainWindow, idx: i32, checked: bool) {
    let mut cv: Vec<bool> = ui.get_filter_checked().iter().collect();
    if idx >= 0 && (idx as usize) < cv.len() {
        cv[idx as usize] = checked;
    }
    ui.set_filter_checked(ListModel::from(cv));
    sync_sel(ui);
}

// ---------- select_all / clear_all ----------
/// Отмечает все элементы списка.
pub fn fs_select_all(ui: &MainWindow) {
    let list: Vec<ComboItem> = ui.get_filter_list().iter().collect();
    ui.set_filter_checked(ListModel::from(vec![true; list.len()]));
    let ids: Vec<i64> = list.iter().map(|it| it.id as i64).collect();
    let mut f = ui.get_filter_settings();
    f.sel = to_ss(&set_to_sel(&ids));
    ui.set_filter_settings(f);
}

/// Снимает отметки со всех элементов списка.
pub fn fs_clear_all(ui: &MainWindow) {
    let list: Vec<ComboItem> = ui.get_filter_list().iter().collect();
    ui.set_filter_checked(ListModel::from(vec![false; list.len()]));
    let mut f = ui.get_filter_settings();
    f.sel = to_ss("");
    ui.set_filter_settings(f);
}

// ---------- Шаблоны ----------
/// Загружает настройки выбранного шаблона в диалог.
pub fn fs_template_selected(ui: &MainWindow, id: i32) {
    let conn = open_db().unwrap();
    let Ok(settings) = conn.query_row(
        "SELECT settings FROM templates WHERE id = ?1",
        params![id as i64],
        |r| r.get::<_, String>(0),
    ) else {
        return;
    };
    let mut f = if settings.is_empty() {
        FilterSettings::default()
    } else {
        fs_deserialize(&settings).unwrap_or_default()
    };
    load_fs_currencies(ui, &conn, f.currency_id);
    let cur_list: Vec<ComboItem> = ui.get_filter_currencies().iter().collect();
    let cur_idx = cur_list.iter().position(|c| c.id == f.currency_id)
        .map(|i| i as i32)
        .unwrap_or(0);
    f.currency_idx = cur_idx;
    ui.set_filter_settings(f.clone());
    ui.set_filter_period_idx(f.period);
    ui.set_filter_currency_idx(cur_idx);
    ui.set_filter_template_idx(id);
    rebuild_fs_list(ui, &conn);
}

/// Сохраняет текущие настройки в выбранный шаблон.
pub fn fs_template_save(ui: &MainWindow) {
    let idx = ui.get_filter_template_idx();
    if idx < 0 {
        return;
    }
    let Some(t) = ui.get_filter_templates().row_data(idx as usize) else {
        return;
    };
    let conn = open_db().unwrap();
    let f = ui.get_filter_settings();
    let _ = conn.execute_logged(
        "UPDATE templates SET settings = ?1 WHERE id = ?2",
        params![fs_serialize(&f), t.id as i64],
    );
}

/// Создаёт новый пустой шаблон и выбирает его.
pub fn fs_template_new(ui: &MainWindow) {
    let conn = open_db().unwrap();
    let n: i64 = conn.query_row("SELECT COUNT(*) FROM templates", [], |r| r.get(0)).unwrap_or(0);
    let name = format!("Шаблон {}", n + 1);
    let Ok(_) = conn.execute("INSERT INTO templates (name, settings) VALUES (?1, '')", params![name]) else {
        return;
    };
    let new_id: i64 = conn.last_insert_rowid();
    refresh_filter_templates(ui, &conn);
    let list: Vec<ComboItem> = ui.get_filter_templates().iter().collect();
    let idx = list.iter().position(|t| t.id as i64 == new_id).unwrap_or(0) as i32;
    ui.set_filter_template_idx(idx);
}

/// Удаляет выбранный шаблон.
pub fn fs_template_delete(ui: &MainWindow) {
    let idx = ui.get_filter_template_idx();
    if idx < 0 {
        return;
    }
    let Some(t) = ui.get_filter_templates().row_data(idx as usize) else {
        return;
    };
    let conn = open_db().unwrap();
    let _ = conn.execute_logged("DELETE FROM templates WHERE id = ?1", params![t.id as i64]);
    refresh_filter_templates(ui, &conn);
}

// ---------- Календарь ----------
/// Перестраивает сетку календаря фильтра по текущим году и месяцу.
pub fn update_fs_cal(ui: &MainWindow) {
    let y = ui.get_fs_cal_year();
    let m = ui.get_fs_cal_month();
    let (cells, today) = build_calendar(y, m as u32);
    ui.set_fs_cal_cells(ListModel::from(cells));
    ui.set_fs_cal_today(today);
}

/// Записывает выбранный день календаря в «с» (target=0) или «по».
pub fn fs_cal_day(ui: &MainWindow, target: i32, idx: i32) {
    let y = ui.get_fs_cal_year();
    let m = ui.get_fs_cal_month() as u32;
    if let Some(s) = cal_date(y, m, idx) {
        let mut f = ui.get_filter_settings();
        if target == 0 {
            f.from = to_ss(&s);
        } else {
            f.to = to_ss(&s);
        }
        ui.set_filter_settings(f);
    }
}

/// Листает календарь на месяц назад.
pub fn fs_cal_prev(ui: &MainWindow) {
    let (y, m) = cal_shift(ui.get_fs_cal_year(), ui.get_fs_cal_month(), -1);
    ui.set_fs_cal_month(m);
    ui.set_fs_cal_year(y);
    update_fs_cal(ui);
}

/// Листает календарь на месяц вперёд.
pub fn fs_cal_next(ui: &MainWindow) {
    let (y, m) = cal_shift(ui.get_fs_cal_year(), ui.get_fs_cal_month(), 1);
    ui.set_fs_cal_month(m);
    ui.set_fs_cal_year(y);
    update_fs_cal(ui);
}

/// Прямой выбор месяца и года в календаре фильтра.
pub fn fs_cal_period(ui: &MainWindow, year: i32, month: i32) {
    ui.set_fs_cal_year(year);
    ui.set_fs_cal_month(month.clamp(1, 12));
    update_fs_cal(ui);
}

// ---------- fs_save / fs_cancel ----------
/// Записывает сериализованный фильтр в текущую закладку или раздел и
/// закрывает диалог.
pub fn fs_save(ui: &MainWindow) {
    let f = ui.get_filter_settings();
    let conn = open_db().unwrap();
    if ui.get_settings_tab() == 1 {
        let sec = ui.get_settings_section_draft();
        if sec.id > 0 {
            let _ = conn.execute_logged(
                "UPDATE sections SET filter = ?1 WHERE id = ?2",
                params![fs_serialize(&f), sec.id as i64],
            );
        }
    } else {
        let bm = ui.get_settings_bookmark_draft();
        if bm.id > 0 {
            let _ = conn.execute_logged(
                "UPDATE bookmarks SET filter = ?1 WHERE id = ?2",
                params![fs_serialize(&f), bm.id as i64],
            );
            // если эта закладка открыта активной вкладкой — перестраиваем таблицу
            // и подпись фильтра в строке статуса
            let active = ui
                .get_tabs()
                .iter()
                .any(|t| t.is_selected && t.is_bookmark && t.id as i64 == bm.id as i64);
            if active {
                crate::ops::refresh_ops(ui);
            }
        }
    }
    ui.set_filter_settings_visible(false);
}

/// Закрывает диалог без сохранения.
pub fn fs_cancel(ui: &MainWindow) {
    ui.set_filter_settings_visible(false);
}