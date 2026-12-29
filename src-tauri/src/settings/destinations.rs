//! Адаптер раздела настроек «Назначения».
//!
//! Переводит драфт интерфейса ([`DestSettingsDraft`]) в модель [`Destination`] и
//! вызывает [`DestinationRepo`]. SQL здесь нет — он в `store/destinations.rs`.

use crate::ui_model::ListModel;
use rusqlite::Connection;
use crate::{ ComboItem, DestSettingsDraft, MainWindow };
use crate::db::open_db;
use crate::helpers::to_ss;
use crate::model::Destination;
use crate::store::{ DestinationRepo, Repository };

/// Репозиторий назначений.
const REPO: DestinationRepo = DestinationRepo;

// ---------- dest_items ----------
/// id и имена назначений для выпадающего списка.
fn dest_items(conn: &Connection) -> Vec<ComboItem> {
    REPO.list_summaries(conn)
        .unwrap_or_default()
        .into_iter()
        .map(|(id, name)| ComboItem { id: id as i32, text: to_ss(&name) })
        .collect()
}

// ---------- refresh_settings_dests ----------
/// Перечитывает список назначений и загружает выбранное в уже открытом
/// соединении — чтобы обработчику не приходилось открывать базу повторно.
pub fn refresh_settings_dests(ui: &MainWindow, conn: &Connection) {
    let list = dest_items(conn);
    ui.set_settings_dests(ListModel::from(list.clone()));

    let sel = ui.get_settings_dest_select();
    let idx = if sel >= 0 && (sel as usize) < list.len() {
        sel
    } else if list.is_empty() {
        -1
    } else {
        0
    };
    ui.set_settings_dest_select(idx);
    if idx >= 0 {
        load_dest(ui, conn, list[idx as usize].id as i64);
    } else {
        reset_dest_draft(ui);
    }
}

// ---------- refresh_dest_names ----------
/// Обновляет только список имён (после переименования).
fn refresh_dest_names(ui: &MainWindow) {
    let conn = open_db().unwrap();
    ui.set_settings_dests(ListModel::from(dest_items(&conn)));
}

// ---------- reset_dest_draft ----------
/// Сбрасывает карточку назначения в пустой черновик.
fn reset_dest_draft(ui: &MainWindow) {
    ui.set_settings_dest_draft(DestSettingsDraft::default());
}

// ---------- draft_to_destination ----------
/// Модель назначения из карточки; родитель вычисляется по имени,
/// если стоит признак подуровня.
fn draft_to_destination(conn: &Connection, id: i64, d: &DestSettingsDraft) -> Destination {
    let parent = if d.sublevel { REPO.resolve_parent(conn, d.belongs_to.as_ref()) } else { 0 };
    Destination {
        id,
        name: d.name.to_string(),
        parent_id: parent,
        is_sub: d.sublevel,
        notes: d.notes.to_string(),
    }
}

// ---------- load_dest ----------
/// Загружает поля назначения и имя его родителя в черновик.
fn load_dest(ui: &MainWindow, conn: &Connection, id: i64) {
    if let Some(d) = REPO.get(conn, id).unwrap_or(None) {
        let parent_name = REPO.parent_name(conn, d.parent_id);
        let draft = DestSettingsDraft {
            id: d.id as i32,
            name: to_ss(&d.name),
            sublevel: d.is_sub,
            notes: to_ss(&d.notes),
            belongs_to: to_ss(&parent_name),
        };
        ui.set_settings_dest_draft(draft);
    }
}

// ---------- persist_dest_edit ----------
/// Пишет правки карточки назначения в БД (только для редактирования).
fn persist_dest_edit(ui: &MainWindow) {
    if ui.get_settings_dest_adding() {
        return;
    }
    let d = ui.get_settings_dest_draft();
    if d.id == 0 {
        return;
    }
    let conn = open_db().unwrap();
    let dest = draft_to_destination(&conn, d.id as i64, &d);
    let _ = REPO.update(&conn, &dest);
}

// ---------- settings_dest_selected ----------
/// Выбор строки списка (индекс): загружает карточку назначения.
pub fn settings_dest_selected(ui: &MainWindow, idx: i32) {
    if ui.get_settings_dest_adding() || idx < 0 {
        return;
    }
    let list: Vec<ComboItem> = ui.get_settings_dests().iter().collect();
    let Some(item) = list.get(idx as usize) else { return };
    ui.set_settings_dest_select(idx);
    let conn = open_db().unwrap();
    load_dest(ui, &conn, item.id as i64);
}

// ---------- settings_dest_field_changed ----------
/// Сохраняет правку поля; при смене имени — пересортировка списка.
pub fn settings_dest_field_changed(ui: &MainWindow, field: String) {
    if ui.get_settings_dest_adding() {
        return;
    }
    persist_dest_edit(ui);
    if field.as_str() == "name" {
        refresh_dest_names(ui);
    }
    let conn = open_db().unwrap();
    crate::combos::load_combos(ui, &conn);
    if field.as_str() == "name" || field.as_str() == "sublevel" || field.as_str() == "belongs-to" {
        crate::ops::refresh_ops(ui);
    }
}

// ---------- settings_dest_add ----------
/// Переводит карточку в режим добавления назначения.
pub fn settings_dest_add(ui: &MainWindow) {
    if ui.get_settings_tab() != 5 {
        return;
    }
    ui.set_settings_dest_adding(true);
    ui.set_settings_dest_select(-1);
    reset_dest_draft(ui);
}

// ---------- settings_dest_cancel ----------
/// Отменяет добавление и возвращает выбранное назначение.
pub fn settings_dest_cancel(ui: &MainWindow) {
    ui.set_settings_dest_adding(false);
    let conn = open_db().unwrap();
    let list: Vec<ComboItem> = ui.get_settings_dests().iter().collect();
    let idx = ui.get_settings_dest_select();
    if idx >= 0 && (idx as usize) < list.len() {
        load_dest(ui, &conn, list[idx as usize].id as i64);
    } else if list.is_empty() {
        reset_dest_draft(ui);
    } else {
        ui.set_settings_dest_select(0);
        load_dest(ui, &conn, list[0].id as i64);
    }
}

// ---------- settings_dest_save ----------
/// Создаёт назначение из черновика и обновляет список.
pub fn settings_dest_save(ui: &MainWindow) {
    let d = ui.get_settings_dest_draft();
    if d.name.to_string().trim().is_empty() {
        return;
    }
    let conn = open_db().unwrap();
    let dest = draft_to_destination(&conn, 0, &d);
    let new_id = REPO.insert(&conn, &dest).unwrap_or(0);
    ui.set_settings_dest_adding(false);
    refresh_settings_dests(ui, &conn);
    let list: Vec<ComboItem> = ui.get_settings_dests().iter().collect();
    if let Some(idx) = list.iter().position(|x| x.id as i64 == new_id) {
        ui.set_settings_dest_select(idx as i32);
        load_dest(ui, &conn, new_id);
    }
    crate::combos::load_combos(ui, &conn);
    crate::ops::refresh_ops(ui);
}

// ---------- settings_dest_delete ----------
/// Удаляет назначение и обновляет список.
pub fn settings_dest_delete(ui: &MainWindow) {
    if ui.get_settings_tab() != 5 {
        return;
    }
    let d = ui.get_settings_dest_draft();
    if d.id > 0 {
        let conn = open_db().unwrap();
        let _ = REPO.delete(&conn, d.id as i64);
        ui.set_settings_dest_select(-1);
        refresh_settings_dests(ui, &conn);
        crate::combos::load_combos(ui, &conn);
        crate::ops::refresh_ops(ui);
    }
}
