//! Адаптер раздела настроек «Валюты» и курсы.
//!
//! Переводит драфты интерфейса ([`CurrencyDraft`], [`CurRateRow`]) в модели
//! [`Currency`]/[`Rate`] и вызывает [`CurrencyRepo`]/[`RateRepo`].
//! SQL здесь нет — он в `store/currencies.rs` и `store/rates.rs`.

use crate::ui_model::ListModel;
use rusqlite::Connection;
use crate::{ ComboItem, CurRateRow, CurrencyDraft, MainWindow };
use crate::db::open_db;
use crate::helpers::{ parse_f64, to_ss, today_rus };
use crate::model::{ Currency, Rate };
use crate::store::{ CurrencyRepo, RateRepo, Repository };
use crate::tabs::refresh_tabs;

/// Репозиторий валют.
const CUR_REPO: CurrencyRepo = CurrencyRepo;
/// Репозиторий курсов.
const RATE_REPO: RateRepo = RateRepo;

// ---------- Раздел «Валюты» (таб 6) ----------

// ---------- cur_items ----------
/// id и имена валют для выпадающего списка.
fn cur_items(conn: &Connection) -> Vec<ComboItem> {
    CUR_REPO.list_summaries(conn)
        .unwrap_or_default()
        .into_iter()
        .map(|(id, name)| ComboItem { id: id as i32, text: to_ss(&name) })
        .collect()
}

// ---------- refresh_settings_currencies ----------
/// Перечитывает список валют и загружает выбранную с её курсами в уже
/// открытом соединении — чтобы обработчику не приходилось открывать базу повторно.
pub fn refresh_settings_currencies(ui: &MainWindow, conn: &Connection) {
    let list = cur_items(conn);
    ui.set_settings_cur_list(ListModel::from(list.clone()));

    let sel = ui.get_settings_cur_select();
    let idx = if sel >= 0 && (sel as usize) < list.len() {
        sel
    } else if list.is_empty() {
        -1
    } else {
        0
    };
    ui.set_settings_cur_select(idx);
    if idx >= 0 {
        load_cur(ui, conn, list[idx as usize].id as i64);
    } else {
        reset_cur_draft(ui);
        ui.set_settings_cur_rates(ListModel::from(Vec::<CurRateRow>::new()));
    }
}

// ---------- refresh_cur_names ----------
/// Обновляет только список имён (после переименования).
fn refresh_cur_names(ui: &MainWindow) {
    let conn = open_db().unwrap();
    ui.set_settings_cur_list(ListModel::from(cur_items(&conn)));
}

// ---------- reset_cur_draft ----------
/// Сбрасывает карточку валюты в пустой черновик.
fn reset_cur_draft(ui: &MainWindow) {
    let d = CurrencyDraft { name: to_ss(""), ..CurrencyDraft::default() };
    ui.set_settings_cur_draft(d);
}

// ---------- rate_fmt ----------
// Число курса с 4 знаками, лишние нули отбрасываются.
fn rate_fmt(v: f64) -> String {
    let mut s = format!("{:.4}", v);
    while s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.pop();
    }
    s.replace('.', ",")
}

// ---------- refresh_cur_rates ----------
/// Загружает курсы валюты в таблицу (свежие — сверху).
fn refresh_cur_rates(ui: &MainWindow, conn: &Connection, currency_id: i64) {
    let rows: Vec<CurRateRow> = if currency_id > 0 {
        RATE_REPO
            .list_for_currency(conn, currency_id)
            .unwrap_or_default()
            .into_iter()
            .map(|r| CurRateRow {
                id: r.id as i32,
                date: to_ss(&r.date),
                nominal: to_ss(&r.nominal.to_string()),
                rub: to_ss(&rate_fmt(r.amount)),
            })
            .collect()
    } else {
        Vec::new()
    };
    ui.set_settings_cur_rates(ListModel::from(rows));
}

// ---------- draft_to_currency ----------
/// Модель валюты из черновика карточки (все поля есть в драфте).
fn draft_to_currency(id: i64, d: &CurrencyDraft) -> Currency {
    Currency {
        id,
        name: d.name.to_string(),
        iso: parse_f64(d.iso.as_ref()) as i64,
        digits: parse_f64(d.digits.as_ref()) as i64,
        is_national: d.is_national,
        disabled: d.disabled,
        denominate: d.denominate,
        symbol: d.symbol.to_string(),
        notes: d.notes.to_string(),
    }
}

// ---------- load_cur ----------
/// Загружает поля валюты в черновик и её курсы в таблицу.
fn load_cur(ui: &MainWindow, conn: &Connection, id: i64) {
    if let Some(c) = CUR_REPO.get(conn, id).unwrap_or(None) {
        let d = CurrencyDraft {
            id: c.id as i32,
            name: to_ss(&c.name),
            iso: to_ss(&c.iso.to_string()),
            digits: to_ss(&c.digits.to_string()),
            is_national: c.is_national,
            disabled: c.disabled,
            denominate: c.denominate,
            symbol: to_ss(&c.symbol),
            notes: to_ss(&c.notes),
        };
        ui.set_settings_cur_draft(d);
    }
    refresh_cur_rates(ui, conn, id);
}

// ---------- persist_cur_edit ----------
/// Пишет правки карточки валюты в БД (только для редактирования).
fn persist_cur_edit(ui: &MainWindow) {
    if ui.get_settings_cur_adding() {
        return;
    }
    let d = ui.get_settings_cur_draft();
    if d.id == 0 {
        return;
    }
    let conn = open_db().unwrap();
    let c = draft_to_currency(d.id as i64, &d);
    let _ = CUR_REPO.update(&conn, &c);
}

// ---------- settings_cur_selected ----------
/// Выбор строки списка (индекс): загружает карточку валюты и её курсы.
pub fn settings_cur_selected(ui: &MainWindow, idx: i32) {
    if ui.get_settings_cur_adding() || idx < 0 {
        return;
    }
    let list: Vec<ComboItem> = ui.get_settings_cur_list().iter().collect();
    let Some(item) = list.get(idx as usize) else { return };
    ui.set_settings_cur_select(idx);
    let conn = open_db().unwrap();
    load_cur(ui, &conn, item.id as i64);
}

// ---------- settings_cur_field_changed ----------
/// Сохраняет правку поля; при смене имени — пересортировка списка.
pub fn settings_cur_field_changed(ui: &MainWindow, field: String) {
    persist_cur_edit(ui);
    if field.as_str() == "name" {
        refresh_cur_names(ui);
    }
}

// ---------- settings_cur_add ----------
/// Переводит карточку в режим добавления валюты.
pub fn settings_cur_add(ui: &MainWindow) {
    if ui.get_settings_tab() != 6 {
        // содержимое прочих разделов будет реализовано на следующем этапе
        return;
    }
    ui.set_settings_cur_adding(true);
    ui.set_settings_cur_select(-1);
    reset_cur_draft(ui);
}

// ---------- settings_cur_cancel ----------
/// Отменяет добавление и возвращает выбранную валюту.
pub fn settings_cur_cancel(ui: &MainWindow) {
    ui.set_settings_cur_adding(false);
    let conn = open_db().unwrap();
    let list: Vec<ComboItem> = ui.get_settings_cur_list().iter().collect();
    let idx = ui.get_settings_cur_select();
    if idx >= 0 && (idx as usize) < list.len() {
        load_cur(ui, &conn, list[idx as usize].id as i64);
    } else if list.is_empty() {
        reset_cur_draft(ui);
    } else {
        ui.set_settings_cur_select(0);
        load_cur(ui, &conn, list[0].id as i64);
    }
}

// ---------- settings_cur_save ----------
/// Создаёт валюту из черновика; обновляет комбобоксы и табы.
pub fn settings_cur_save(ui: &MainWindow) {
    let d = ui.get_settings_cur_draft();
    if d.name.to_string().trim().is_empty() {
        return;
    }
    let conn = open_db().unwrap();
    let c = draft_to_currency(0, &d);
    let new_id = CUR_REPO.insert(&conn, &c).unwrap_or(0);
    ui.set_settings_cur_adding(false);
    refresh_settings_currencies(ui, &conn);
    let list: Vec<ComboItem> = ui.get_settings_cur_list().iter().collect();
    if let Some(idx) = list.iter().position(|x| x.id as i64 == new_id) {
        ui.set_settings_cur_select(idx as i32);
        load_cur(ui, &conn, new_id);
    }
    crate::combos::load_combos(ui, &conn);
    refresh_tabs(ui, &conn);
}

// ---------- settings_cur_delete ----------
/// Удаляет валюту вместе с её курсами; обновляет комбобоксы и табы.
pub fn settings_cur_delete(ui: &MainWindow) {
    if ui.get_settings_tab() != 6 {
        // содержимое прочих разделов будет реализовано на следующем этапе
        return;
    }
    let d = ui.get_settings_cur_draft();
    if d.id > 0 {
        let conn = open_db().unwrap();
        let _ = CUR_REPO.delete_rates(&conn, d.id as i64);
        let _ = CUR_REPO.delete(&conn, d.id as i64);
        ui.set_settings_cur_select(-1);
        ui.set_settings_cur_rate_select(-1);
        refresh_settings_currencies(ui, &conn);
        crate::combos::load_combos(ui, &conn);
        refresh_tabs(ui, &conn);
    }
}

// ---------- settings_cur_rate_selected ----------
/// Запоминает выбранную строку курса.
pub fn settings_cur_rate_selected(ui: &MainWindow, idx: i32) {
    ui.set_settings_cur_rate_select(idx);
}

// ---------- settings_cur_rate_add ----------
/// Добавляет пустую строку курса сверху (сохранится при вводе).
pub fn settings_cur_rate_add(ui: &MainWindow) {
    if ui.get_settings_tab() != 6 {
        // содержимое прочих разделов будет реализовано на следующем этапе
        return;
    }
    let mut rows: Vec<CurRateRow> = ui.get_settings_cur_rates().iter().collect();
    let r = CurRateRow { nominal: to_ss("1"), ..CurRateRow::default() };
    rows.insert(0, r);
    ui.set_settings_cur_rates(ListModel::from(rows));
    ui.set_settings_cur_rate_select(0);
}

// ---------- settings_cur_rate_delete ----------
/// Удаляет выбранный курс (из БД и из таблицы).
pub fn settings_cur_rate_delete(ui: &MainWindow) {
    if ui.get_settings_tab() != 6 {
        // содержимое прочих разделов будет реализовано на следующем этапе
        return;
    }
    let idx = ui.get_settings_cur_rate_select();
    let mut rows: Vec<CurRateRow> = ui.get_settings_cur_rates().iter().collect();
    if idx >= 0 && (idx as usize) < rows.len() {
        let r = rows.remove(idx as usize);
        let conn = open_db().unwrap();
        if r.id > 0 {
            let _ = RATE_REPO.delete(&conn, r.id as i64);
        }
        ui.set_settings_cur_rates(ListModel::from(rows));
        ui.set_settings_cur_rate_select(-1);
    }
}

// ---------- settings_cur_rate_cell_changed ----------
/// Правка ячейки курса: обновляет строку и делает INSERT либо UPDATE.
pub fn settings_cur_rate_cell_changed(ui: &MainWindow, row: i32, col: i32, val: String) {
    let mut rows: Vec<CurRateRow> = ui.get_settings_cur_rates().iter().collect();
    if row < 0 || (row as usize) >= rows.len() {
        return;
    }
    let v = val.to_string();
    match col {
        0 => rows[row as usize].date = to_ss(&v),
        1 => rows[row as usize].nominal = to_ss(&v),
        2 => rows[row as usize].rub = to_ss(&v),
        _ => return,
    }
    ui.set_settings_cur_rates(ListModel::from(rows.clone()));
    let d = ui.get_settings_cur_draft();
    let cur_id = d.id as i64;
    if cur_id <= 0 {
        return;
    }
    let conn = open_db().unwrap();
    let rate = Rate {
        id: rows[row as usize].id as i64,
        date: rows[row as usize].date.to_string(),
        currency_id: cur_id,
        nominal: parse_f64(rows[row as usize].nominal.as_ref()) as i64,
        amount: parse_f64(rows[row as usize].rub.as_ref()),
    };
    if rate.id == 0 {
        let new_id = RATE_REPO.insert(&conn, &rate).unwrap_or(0) as i32;
        let mut rows2: Vec<CurRateRow> = ui.get_settings_cur_rates().iter().collect();
        if (row as usize) < rows2.len() {
            rows2[row as usize].id = new_id;
        }
        ui.set_settings_cur_rates(ListModel::from(rows2));
    } else {
        let _ = RATE_REPO.update(&conn, &rate);
    }
}

// ---------- settings_cur_rate_load ----------
/// Асинхронно тянет курсы с сайта ЦБ в отдельном потоке.
pub fn settings_cur_rate_load(ui: &MainWindow) {
    if ui.get_settings_tab() != 6 {
        // содержимое прочих разделов будет реализовано на следующем этапе
        return;
    }
    ui.set_settings_cur_rate_loading(true);
    ui.set_settings_cur_status(to_ss("Загрузка курсов..."));
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let result = crate::cbr::fetch_daily();
        let _ = weak.upgrade_in_event_loop(move |ui| {
            apply_cbr_result(&ui, result);
        });
    });
}

// ---------- apply_cbr_result ----------
/// Применяет ответ ЦБ: создаёт новые валюты, обновляет существующие,
/// помечает «не использовать» всё, кроме KEEP_CODES, и пишет курсы.
fn apply_cbr_result(ui: &MainWindow, result: Result<(String, Vec<crate::cbr::CbrRate>), String>) {
    ui.set_settings_cur_rate_loading(false);
    match result {
        Err(e) => {
            ui.set_settings_cur_status(to_ss(&e));
        }
        Ok((date, rates)) => {
            let date = if date.trim().is_empty() {
                today_rus()
            } else {
                date
            };
            let conn = open_db().unwrap();
            // Коды валют, которые остаются доступными («не использовать» не ставим):
            // Доллар США, Евро, Английский фунт, Китайский юань, Японская иена.
            const KEEP_CODES: [i64; 5] = [840, 978, 826, 156, 392];
            let mut count = 0;
            let mut created = 0;
            let mut updated = 0;
            for r in &rates {
                if r.num_code <= 0 {
                    continue;
                }
                let disabled = !KEEP_CODES.contains(&r.num_code);
                let cid = match CUR_REPO.find_id_by_iso(&conn, r.num_code).unwrap_or(None) {
                    Some(id) => {
                        // уже есть в базе — только помечаем заметкой «не использовать»
                        if CUR_REPO.set_disabled_if_changed(&conn, id, disabled) > 0 {
                            updated += 1;
                        }
                        id
                    }
                    None => {
                        // новой валюты в базе нет — создаём со значениями из ЦБ
                        let c = Currency {
                            id: 0,
                            name: r.name.clone(),
                            iso: r.num_code,
                            digits: 2,
                            is_national: false,
                            disabled,
                            denominate: false,
                            symbol: r.char_code.clone(),
                            notes: String::new(),
                        };
                        let id = CUR_REPO.insert(&conn, &c).unwrap_or(0);
                        created += 1;
                        id
                    }
                };
                let _ = RATE_REPO.delete_for_currency_date(&conn, cid, &date);
                let rate = Rate {
                    id: 0,
                    date: date.clone(),
                    currency_id: cid,
                    nominal: r.nominal,
                    amount: r.value,
                };
                let _ = RATE_REPO.insert(&conn, &rate);
                count += 1;
            }
            ui.set_settings_cur_status(to_ss(&format!(
                "Загружено курсов: {} за {} (создано валют: {}, помечено «не использовать»: {})",
                count, date, created, updated
            )));
            let d = ui.get_settings_cur_draft();
            refresh_cur_rates(ui, &conn, d.id as i64);
            refresh_settings_currencies(ui, &conn);
        }
    }
}

// ---------- settings_rates_toggled ----------
/// Переключение режима «Курсы»; при включении перечитывает таблицу.
pub fn settings_rates_toggled(ui: &MainWindow, v: bool) {
    ui.set_settings_rates(v);
    if v {
        let d = ui.get_settings_cur_draft();
        let conn = open_db().unwrap();
        refresh_cur_rates(ui, &conn, d.id as i64);
    }
}
