//! Адаптер раздела настроек «Адресаты».
//!
//! Переводит драфт интерфейса ([`AddrSettingsDraft`]) в модель [`Address`] и
//! вызывает [`AddressRepo`]. SQL здесь нет — он в `store/addresses.rs`.

use crate::ui_model::ListModel;
use rusqlite::Connection;
use crate::{ AddrSettingsDraft, ComboItem, MainWindow };
use crate::db::open_db;
use crate::helpers::to_ss;
use crate::model::Address;
use crate::store::{ AddressRepo, Repository };

/// Репозиторий адресатов.
const REPO: AddressRepo = AddressRepo;

// ---------- addr_items ----------
/// id и имена адресатов для выпадающего списка.
fn addr_items(conn: &Connection) -> Vec<ComboItem> {
    REPO.list_summaries(conn)
        .unwrap_or_default()
        .into_iter()
        .map(|(id, name)| ComboItem { id: id as i32, text: to_ss(&name) })
        .collect()
}

// ---------- refresh_settings_addrs ----------
/// Перечитывает список адресатов и загружает выбранного в уже открытом
/// соединении — чтобы обработчику не приходилось открывать базу повторно.
pub fn refresh_settings_addrs(ui: &MainWindow, conn: &Connection) {
    let list = addr_items(conn);
    ui.set_settings_addrs(ListModel::from(list.clone()));

    let sel = ui.get_settings_addr_select();
    let idx = if sel >= 0 && (sel as usize) < list.len() {
        sel
    } else if list.is_empty() {
        -1
    } else {
        0
    };
    ui.set_settings_addr_select(idx);
    if idx >= 0 {
        load_addr(ui, conn, list[idx as usize].id as i64);
    } else {
        reset_addr_draft(ui);
    }
}

// ---------- refresh_addr_names ----------
/// Обновляет только список имён (после переименования).
fn refresh_addr_names(ui: &MainWindow) {
    let conn = open_db().unwrap();
    ui.set_settings_addrs(ListModel::from(addr_items(&conn)));
}

// ---------- reset_addr_draft ----------
/// Сбрасывает карточку адресата в пустой черновик.
fn reset_addr_draft(ui: &MainWindow) {
    ui.set_settings_addr_draft(AddrSettingsDraft::default());
}

// ---------- draft_to_address ----------
/// Модель адресата из карточки; родитель вычисляется по имени,
/// если стоит признак подуровня.
fn draft_to_address(conn: &Connection, id: i64, d: &AddrSettingsDraft) -> Address {
    let parent = if d.sublevel { REPO.resolve_parent(conn, d.belongs_to.as_ref()) } else { 0 };
    Address {
        id,
        name: d.name.to_string(),
        parent_id: parent,
        is_sub: d.sublevel,
        notes: d.notes.to_string(),
        full_name: d.full_name.to_string(),
        number: d.number.to_string(),
        inn: d.inn.to_string(),
        korr: d.korr.to_string(),
        bik: d.bik.to_string(),
        bank: d.bank.to_string(),
        okonh: d.okonh.to_string(),
        okpo: d.okpo.to_string(),
        legal_address: d.legal_address.to_string(),
        phone: d.phone.to_string(),
        fax: d.fax.to_string(),
    }
}

// ---------- load_addr ----------
/// Загружает поля адресата и имя его родителя в черновик.
fn load_addr(ui: &MainWindow, conn: &Connection, id: i64) {
    if let Some(a) = REPO.get(conn, id).unwrap_or(None) {
        let parent_name = REPO.parent_name(conn, a.parent_id);
        let d = AddrSettingsDraft {
            id: a.id as i32,
            name: to_ss(&a.name),
            sublevel: a.is_sub,
            notes: to_ss(&a.notes),
            full_name: to_ss(&a.full_name),
            number: to_ss(&a.number),
            inn: to_ss(&a.inn),
            korr: to_ss(&a.korr),
            bik: to_ss(&a.bik),
            bank: to_ss(&a.bank),
            okonh: to_ss(&a.okonh),
            okpo: to_ss(&a.okpo),
            legal_address: to_ss(&a.legal_address),
            phone: to_ss(&a.phone),
            fax: to_ss(&a.fax),
            belongs_to: to_ss(&parent_name),
        };
        ui.set_settings_addr_draft(d);
    }
}

// ---------- persist_addr_edit ----------
/// Пишет правки карточки адресата в БД (только для редактирования).
fn persist_addr_edit(ui: &MainWindow) {
    if ui.get_settings_addr_adding() {
        return;
    }
    let d = ui.get_settings_addr_draft();
    if d.id == 0 {
        return;
    }
    let conn = open_db().unwrap();
    let a = draft_to_address(&conn, d.id as i64, &d);
    let _ = REPO.update(&conn, &a);
}

// ---------- settings_addr_selected ----------
/// Выбор строки списка (индекс): загружает карточку адресата.
pub fn settings_addr_selected(ui: &MainWindow, idx: i32) {
    if ui.get_settings_addr_adding() || idx < 0 {
        return;
    }
    let list: Vec<ComboItem> = ui.get_settings_addrs().iter().collect();
    let Some(item) = list.get(idx as usize) else { return };
    ui.set_settings_addr_select(idx);
    let conn = open_db().unwrap();
    load_addr(ui, &conn, item.id as i64);
}

// ---------- settings_addr_field_changed ----------
/// Сохраняет правку поля; при смене имени — пересортировка списка.
pub fn settings_addr_field_changed(ui: &MainWindow, field: String) {
    if ui.get_settings_addr_adding() {
        return;
    }
    persist_addr_edit(ui);
    if field.as_str() == "name" {
        refresh_addr_names(ui);
    }
    let conn = open_db().unwrap();
    crate::combos::load_combos(ui, &conn);
    if field.as_str() == "name" || field.as_str() == "sublevel" || field.as_str() == "belongs-to" {
        crate::ops::refresh_ops(ui);
    }
}

// ---------- settings_addr_add ----------
/// Переводит карточку в режим добавления адресата.
pub fn settings_addr_add(ui: &MainWindow) {
    if ui.get_settings_tab() != 4 {
        return;
    }
    ui.set_settings_addr_adding(true);
    ui.set_settings_addr_select(-1);
    reset_addr_draft(ui);
}

// ---------- settings_addr_cancel ----------
/// Отменяет добавление и возвращает карточку выбранного адресата.
pub fn settings_addr_cancel(ui: &MainWindow) {
    ui.set_settings_addr_adding(false);
    let conn = open_db().unwrap();
    let list: Vec<ComboItem> = ui.get_settings_addrs().iter().collect();
    let idx = ui.get_settings_addr_select();
    if idx >= 0 && (idx as usize) < list.len() {
        load_addr(ui, &conn, list[idx as usize].id as i64);
    } else if list.is_empty() {
        reset_addr_draft(ui);
    } else {
        ui.set_settings_addr_select(0);
        load_addr(ui, &conn, list[0].id as i64);
    }
}

// ---------- settings_addr_save ----------
/// Создаёт адресата из черновика и обновляет список.
pub fn settings_addr_save(ui: &MainWindow) {
    let d = ui.get_settings_addr_draft();
    if d.name.to_string().trim().is_empty() {
        return;
    }
    let conn = open_db().unwrap();
    let a = draft_to_address(&conn, 0, &d);
    let new_id = REPO.insert(&conn, &a).unwrap_or(0);
    ui.set_settings_addr_adding(false);
    refresh_settings_addrs(ui, &conn);
    let list: Vec<ComboItem> = ui.get_settings_addrs().iter().collect();
    if let Some(idx) = list.iter().position(|x| x.id as i64 == new_id) {
        ui.set_settings_addr_select(idx as i32);
        load_addr(ui, &conn, new_id);
    }
    crate::combos::load_combos(ui, &conn);
    crate::ops::refresh_ops(ui);
}

// ---------- settings_addr_delete ----------
/// Удаляет адресата и обновляет список.
pub fn settings_addr_delete(ui: &MainWindow) {
    if ui.get_settings_tab() != 4 {
        return;
    }
    let d = ui.get_settings_addr_draft();
    if d.id > 0 {
        let conn = open_db().unwrap();
        let _ = REPO.delete(&conn, d.id as i64);
        ui.set_settings_addr_select(-1);
        refresh_settings_addrs(ui, &conn);
        crate::combos::load_combos(ui, &conn);
        crate::ops::refresh_ops(ui);
    }
}
