//! Адаптер раздела настроек «Счета».
//!
//! Переводит драфт интерфейса ([`AccSettingsDraft`]) в модель [`Account`] и
//! вызывает [`AccountRepo`]. SQL здесь нет — он в `store/accounts.rs`.

use crate::ui_model::ListModel;
use rusqlite::Connection;
use crate::{ AccSettingsDraft, ComboItem, MainWindow };
use crate::db::open_db;
use crate::helpers::{ build_calendar, cal_date, cal_shift, f64_to_str, parse_f64, to_ss, today_ym };
use crate::model::Account;
use crate::store::{ AccountRepo, Repository };
use crate::tabs::refresh_tabs;

/// Репозиторий счетов.
const REPO: AccountRepo = AccountRepo;

// ---------- acc_items ----------
/// id и имена счетов для выпадающего списка.
fn acc_items(conn: &Connection) -> Vec<ComboItem> {
    REPO.list_summaries(conn)
        .unwrap_or_default()
        .into_iter()
        .map(|(id, name)| ComboItem { id: id as i32, text: to_ss(&name) })
        .collect()
}

// ---------- refresh_settings_accs ----------
/// Перечитывает список счетов и загружает карточку выбранного в уже
/// открытом соединении — чтобы обработчику не приходилось открывать базу повторно.
pub fn refresh_settings_accs(ui: &MainWindow, conn: &Connection) {
    let list = acc_items(conn);
    ui.set_settings_accs(ListModel::from(list.clone()));

    let sel = ui.get_settings_acc_select();
    let idx = if sel >= 0 && (sel as usize) < list.len() {
        sel
    } else if list.is_empty() {
        -1
    } else {
        0
    };
    ui.set_settings_acc_select(idx);
    if idx >= 0 {
        load_acc(ui, conn, list[idx as usize].id as i64);
    } else {
        reset_acc_draft(ui);
    }
}

// ---------- refresh_acc_names ----------
/// Обновляет только список имён (после переименования).
fn refresh_acc_names(ui: &MainWindow) {
    let conn = open_db().unwrap();
    ui.set_settings_accs(ListModel::from(acc_items(&conn)));
}

// ---------- reset_acc_draft ----------
/// Сбрасывает карточку счёта в пустой черновик.
fn reset_acc_draft(ui: &MainWindow) {
    ui.set_settings_acc_draft(AccSettingsDraft::default());
    ui.set_settings_acc_idx_currency(-1);
    ui.set_settings_acc_idx_owner(-1);
}

// ---------- draft_to_account ----------
/// Модель счёта из карточки. Поля, редактируемые в других местах
/// (parent_id, accrue_last, group_id), берутся из существующей записи.
fn draft_to_account(base: &Account, d: &AccSettingsDraft) -> Account {
    let accrue_from = if d.accrue_from.trim().is_empty() && d.accrue {
        if !base.accrue_last.is_empty() {
            base.accrue_last.clone()
        } else if !d.open_date.trim().is_empty() {
            d.open_date.to_string()
        } else {
            base.open_date.clone()
        }
    } else {
        d.accrue_from.to_string()
    };
    Account {
        id: base.id,
        name: d.name.to_string(),
        currency_id: d.currency_id as i64,
        open_date: d.open_date.to_string(),
        open_sum: parse_f64(d.open_sum.as_ref()),
        parent_id: base.parent_id,
        number: d.number.to_string(),
        bik: d.bik.to_string(),
        korr: d.korr.to_string(),
        bank: d.bank.to_string(),
        is_card: d.is_card,
        belongs_to: d.belongs_to.to_string(),
        notes: d.notes.to_string(),
        accrue_interest: d.accrue,
        interest_rate: parse_f64(d.rate.as_ref()),
        rate_period: d.rate_period as i64,
        accrue_period: d.accrue_period as i64,
        accrue_num: d.accrue_num.to_string(),
        accrue_from,
        accrue_to: d.accrue_to.to_string(),
        accrue_last: base.accrue_last.clone(),
        group_id: base.group_id,
    }
}

// ---------- load_acc ----------
/// Загружает поля счёта в черновик и находит индекс его валюты.
fn load_acc(ui: &MainWindow, conn: &Connection, id: i64) {
    if let Some(a) = REPO.get(conn, id).unwrap_or(None) {
        let d = AccSettingsDraft {
            id: a.id as i32,
            name: to_ss(&a.name),
            open_date: to_ss(&a.open_date),
            open_sum: to_ss(&f64_to_str(a.open_sum)),
            currency_id: a.currency_id as i32,
            is_card: a.is_card,
            belongs_to: to_ss(&a.belongs_to),
            notes: to_ss(&a.notes),
            number: to_ss(&a.number),
            bik: to_ss(&a.bik),
            korr: to_ss(&a.korr),
            bank: to_ss(&a.bank),
            accrue: a.accrue_interest,
            rate: to_ss(&f64_to_str(a.interest_rate)),
            rate_period: a.rate_period as i32,
            accrue_num: to_ss(&a.accrue_num),
            accrue_period: a.accrue_period as i32,
            // «Начислять с»: дата последнего начисления процентов,
            // иначе явно заданное начало, иначе дата открытия счёта.
            accrue_from: if !a.accrue_last.is_empty() {
                to_ss(&a.accrue_last)
            } else if !a.accrue_from.is_empty() {
                to_ss(&a.accrue_from)
            } else {
                to_ss(&a.open_date)
            },
            accrue_to: to_ss(&a.accrue_to),
        };
        ui.set_settings_acc_draft(d);
        let cur: Vec<ComboItem> = ui.get_currencies().iter().collect();
        let cidx = cur.iter().position(|c| c.id == a.currency_id as i32).map(|i| i as i32).unwrap_or(-1);
        ui.set_settings_acc_idx_currency(cidx);
        // «Относится к» — счёт-владелец карты (в belongs_to хранится его id)
        let owner: i32 = a.belongs_to.trim().parse().unwrap_or(0);
        let accs: Vec<ComboItem> = ui.get_settings_accs().iter().collect();
        let oidx = accs.iter().position(|c| c.id == owner).map(|i| i as i32).unwrap_or(-1);
        ui.set_settings_acc_idx_owner(oidx);
    }
}

// ---------- refresh_settings_acc_calendar ----------
/// Строит календарь выбора дат для текущего месяца.
pub fn refresh_settings_acc_calendar(ui: &MainWindow) {
    let (y, m) = today_ym();
    ui.set_as_cal_year(y);
    ui.set_as_cal_month(m);
    redraw_settings_acc_calendar(ui);
}

/// Перестраивает сетку по уже выбранным году и месяцу (без сброса на сегодня).
fn redraw_settings_acc_calendar(ui: &MainWindow) {
    let y = ui.get_as_cal_year();
    let m = ui.get_as_cal_month();
    let (cells, today) = build_calendar(y, m as u32);
    ui.set_as_cal_cells(ListModel::from(cells));
    ui.set_as_cal_today(today);
}

// ---------- persist_acc_edit ----------
/// Пишет правки карточки в БД (только для режима редактирования).
fn persist_acc_edit(ui: &MainWindow) {
    if ui.get_settings_acc_adding() {
        return;
    }
    let d = ui.get_settings_acc_draft();
    if d.id == 0 {
        return;
    }
    let conn = open_db().unwrap();
    if let Some(base) = REPO.get(&conn, d.id as i64).unwrap_or(None) {
        let a = draft_to_account(&base, &d);
        let _ = REPO.update(&conn, &a);
    }
}

// ---------- settings_acc_selected ----------
/// Выбор строки списка (индекс): загружает карточку счёта.
pub fn settings_acc_selected(ui: &MainWindow, idx: i32) {
    if ui.get_settings_acc_adding() || idx < 0 {
        return;
    }
    let list: Vec<ComboItem> = ui.get_settings_accs().iter().collect();
    let Some(item) = list.get(idx as usize) else { return };
    ui.set_settings_acc_select(idx);
    let conn = open_db().unwrap();
    load_acc(ui, &conn, item.id as i64);
}

// ---------- settings_acc_field_changed ----------
/// Сохраняет правку поля; при смене имени — пересортировка списка.
pub fn settings_acc_field_changed(ui: &MainWindow, field: String) {
    if ui.get_settings_acc_adding() {
        return;
    }
    persist_acc_edit(ui);
    if field.as_str() == "name" {
        // пересорт списка после переименования
        refresh_acc_names(ui);
    }
}

// ---------- settings_acc_currency_changed ----------
/// Смена валюты счёта в выпадающем списке.
pub fn settings_acc_currency_changed(ui: &MainWindow, id: i32) {
    if ui.get_settings_acc_adding() {
        return;
    }
    let mut d = ui.get_settings_acc_draft();
    d.currency_id = id;
    ui.set_settings_acc_draft(d);
    let cur: Vec<ComboItem> = ui.get_currencies().iter().collect();
    let cidx = cur.iter().position(|c| c.id == id).map(|i| i as i32).unwrap_or(-1);
    ui.set_settings_acc_idx_currency(cidx);
    persist_acc_edit(ui);
}

// ---------- settings_acc_owner_changed ----------
/// Счёт-владелец карты: сохраняем его id в belongs_to.
pub fn settings_acc_owner_changed(ui: &MainWindow, id: i32) {
    let mut d = ui.get_settings_acc_draft();
    d.belongs_to = to_ss(&if id > 0 { id.to_string() } else { String::new() });
    ui.set_settings_acc_draft(d);
    let accs: Vec<ComboItem> = ui.get_settings_accs().iter().collect();
    let oidx = accs.iter().position(|c| c.id == id).map(|i| i as i32).unwrap_or(-1);
    ui.set_settings_acc_idx_owner(oidx);
    if !ui.get_settings_acc_adding() {
        persist_acc_edit(ui);
    }
}

// ---------- settings_acc_rate_period_changed ----------
/// Смена периода начисления процентов по вкладу.
pub fn settings_acc_rate_period_changed(ui: &MainWindow, p: i32) {
    if ui.get_settings_acc_adding() {
        return;
    }
    let mut d = ui.get_settings_acc_draft();
    d.rate_period = p;
    ui.set_settings_acc_draft(d);
    persist_acc_edit(ui);
}

// ---------- settings_acc_accrue_period_changed ----------
/// Смена периода собственно начисления процентов.
pub fn settings_acc_accrue_period_changed(ui: &MainWindow, p: i32) {
    if ui.get_settings_acc_adding() {
        return;
    }
    let mut d = ui.get_settings_acc_draft();
    d.accrue_period = p;
    ui.set_settings_acc_draft(d);
    persist_acc_edit(ui);
}

// ---------- settings_acc_cal_day ----------
/// Клик по дню календаря: пишет дату в открытие счёта или период начисления.
pub fn settings_acc_cal_day(ui: &MainWindow, target: i32, idx: i32) {
    let y = ui.get_as_cal_year();
    let m = ui.get_as_cal_month() as u32;
    if let Some(s) = cal_date(y, m, idx) {
        let mut dr = ui.get_settings_acc_draft();
        if target == 0 {
            dr.open_date = to_ss(&s);
        } else if target == 1 {
            dr.accrue_from = to_ss(&s);
        } else {
            dr.accrue_to = to_ss(&s);
        }
        ui.set_settings_acc_draft(dr);
        persist_acc_edit(ui);
    }
}

// ---------- settings_acc_cal_prev / next ----------
/// Листание месяца календаря счёта на один назад.
pub fn settings_acc_cal_prev(ui: &MainWindow) {
    let (y, m) = cal_shift(ui.get_as_cal_year(), ui.get_as_cal_month(), -1);
    ui.set_as_cal_month(m);
    ui.set_as_cal_year(y);
    redraw_settings_acc_calendar(ui);
}

/// Листание месяца календаря счёта на один вперёд.
pub fn settings_acc_cal_next(ui: &MainWindow) {
    let (y, m) = cal_shift(ui.get_as_cal_year(), ui.get_as_cal_month(), 1);
    ui.set_as_cal_month(m);
    ui.set_as_cal_year(y);
    redraw_settings_acc_calendar(ui);
}

/// Прямой выбор месяца и года в календаре счёта.
pub fn settings_acc_cal_period(ui: &MainWindow, year: i32, month: i32) {
    ui.set_as_cal_year(year);
    ui.set_as_cal_month(month.clamp(1, 12));
    redraw_settings_acc_calendar(ui);
}

// ---------- settings_acc_add ----------
/// Переводит карточку в режим добавления нового счёта.
pub fn settings_acc_add(ui: &MainWindow) {
    if ui.get_settings_tab() != 2 {
        return;
    }
    ui.set_settings_acc_adding(true);
    ui.set_settings_acc_select(-1);
    reset_acc_draft(ui);
}

// ---------- settings_acc_cancel ----------
/// Отменяет добавление и возвращает карточку выбранного счёта.
pub fn settings_acc_cancel(ui: &MainWindow) {
    ui.set_settings_acc_adding(false);
    let conn = open_db().unwrap();
    let list: Vec<ComboItem> = ui.get_settings_accs().iter().collect();
    let idx = ui.get_settings_acc_select();
    if idx >= 0 && (idx as usize) < list.len() {
        load_acc(ui, &conn, list[idx as usize].id as i64);
    } else if list.is_empty() {
        reset_acc_draft(ui);
    } else {
        ui.set_settings_acc_select(0);
        load_acc(ui, &conn, list[0].id as i64);
    }
}

// ---------- settings_acc_save ----------
/// Создаёт новый счёт из черновика (валюта по умолчанию — национальная).
pub fn settings_acc_save(ui: &MainWindow) {
    let d = ui.get_settings_acc_draft();
    if d.name.to_string().trim().is_empty() {
        return;
    }
    let mut currency_id = d.currency_id as i64;
    let conn = open_db().unwrap();
    // валюта не выбрана — подставляем национальную
    if currency_id <= 0 {
        currency_id = crate::helpers::national_currency_id(&conn);
    }
    let base = Account {
        name: d.name.to_string(),
        currency_id,
        open_date: d.open_date.to_string(),
        open_sum: parse_f64(d.open_sum.as_ref()),
        number: d.number.to_string(),
        bik: d.bik.to_string(),
        korr: d.korr.to_string(),
        bank: d.bank.to_string(),
        is_card: d.is_card,
        belongs_to: d.belongs_to.to_string(),
        notes: d.notes.to_string(),
        accrue_interest: d.accrue,
        interest_rate: parse_f64(d.rate.as_ref()),
        rate_period: d.rate_period as i64,
        accrue_period: d.accrue_period as i64,
        accrue_num: d.accrue_num.to_string(),
        accrue_from: if d.accrue_from.trim().is_empty() && d.accrue {
            d.open_date.to_string()
        } else {
            d.accrue_from.to_string()
        },
        accrue_to: d.accrue_to.to_string(),
        ..Account::default()
    };
    let new_id = REPO.insert(&conn, &base).unwrap_or(0);
    ui.set_settings_acc_adding(false);
    refresh_settings_accs(ui, &conn);
    let list: Vec<ComboItem> = ui.get_settings_accs().iter().collect();
    if let Some(idx) = list.iter().position(|x| x.id as i64 == new_id) {
        ui.set_settings_acc_select(idx as i32);
        load_acc(ui, &conn, new_id);
    }
    refresh_tabs(ui, &conn);
}

// ---------- settings_acc_delete ----------
/// Удаляет счёт и обновляет список и табы.
pub fn settings_acc_delete(ui: &MainWindow) {
    if ui.get_settings_tab() != 2 {
        return;
    }
    let d = ui.get_settings_acc_draft();
    if d.id > 0 {
        let conn = open_db().unwrap();
        let _ = REPO.delete(&conn, d.id as i64);
        ui.set_settings_acc_select(-1);
        refresh_settings_accs(ui, &conn);
        refresh_tabs(ui, &conn);
    }
}
