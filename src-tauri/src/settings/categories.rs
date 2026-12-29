//! Адаптер раздела настроек «Категории».
//!
//! Переводит драфт интерфейса ([`CatSettingsDraft`]) в модель [`Category`] и
//! вызывает [`CategoryRepo`]. SQL здесь нет — он в `store/categories.rs`.

use crate::ui_model::ListModel;
use rusqlite::Connection;
use crate::{ CatSettingsDraft, ComboItem, MainWindow };
use crate::db::open_db;
use crate::helpers::to_ss;
use crate::model::Category;
use crate::store::{ CategoryRepo, Repository };

/// Репозиторий категорий.
const REPO: CategoryRepo = CategoryRepo;

// ---------- cat_items ----------
/// id и имена категорий, отсортированные по направлению и имени.
fn cat_items(conn: &Connection) -> Vec<ComboItem> {
    REPO.list_summaries_by_direction(conn)
        .unwrap_or_default()
        .into_iter()
        .map(|(id, name)| ComboItem { id: id as i32, text: to_ss(&name) })
        .collect()
}

// ---------- refresh_settings_cats ----------
/// Перечитывает список категорий и загружает выбранную в уже открытом
/// соединении — чтобы обработчику не приходилось открывать базу повторно.
pub fn refresh_settings_cats(ui: &MainWindow, conn: &Connection) {
    let list = cat_items(conn);
    ui.set_settings_cats(ListModel::from(list.clone()));

    let sel = ui.get_settings_cat_select();
    let idx = if sel >= 0 && (sel as usize) < list.len() {
        sel
    } else if list.is_empty() {
        -1
    } else {
        0
    };
    ui.set_settings_cat_select(idx);
    if idx >= 0 {
        load_cat(ui, conn, list[idx as usize].id as i64);
    } else {
        reset_cat_draft(ui);
    }
}

// ---------- refresh_cat_names ----------
/// Обновляет только список имён (после переименования).
fn refresh_cat_names(ui: &MainWindow) {
    let conn = open_db().unwrap();
    ui.set_settings_cats(ListModel::from(cat_items(&conn)));
}

// ---------- reset_cat_draft ----------
/// Сбрасывает карточку категории в пустой черновик.
fn reset_cat_draft(ui: &MainWindow) {
    ui.set_settings_cat_draft(CatSettingsDraft::default());
}

// ---------- draft_to_category ----------
/// Модель категории из карточки; родитель вычисляется по имени,
/// если стоит признак подуровня.
fn draft_to_category(conn: &Connection, id: i64, d: &CatSettingsDraft) -> Category {
    let parent = if d.sublevel { REPO.resolve_parent(conn, d.belongs_to.as_ref()) } else { 0 };
    Category {
        id,
        name: d.name.to_string(),
        parent_id: parent,
        direction: d.direction as i64,
        is_sub: d.sublevel,
        notes: d.notes.to_string(),
    }
}

// ---------- load_cat ----------
/// Загружает поля категории и имя её родителя в черновик.
fn load_cat(ui: &MainWindow, conn: &Connection, id: i64) {
    if let Some(c) = REPO.get(conn, id).unwrap_or(None) {
        let parent_name = REPO.parent_name(conn, c.parent_id);
        let d = CatSettingsDraft {
            id: c.id as i32,
            name: to_ss(&c.name),
            direction: c.direction as i32,
            sublevel: c.is_sub,
            notes: to_ss(&c.notes),
            belongs_to: to_ss(&parent_name),
        };
        ui.set_settings_cat_draft(d);
    }
}

// ---------- persist_cat_edit ----------
/// Пишет правки карточки категории в БД (только для редактирования).
fn persist_cat_edit(ui: &MainWindow) {
    if ui.get_settings_cat_adding() {
        return;
    }
    let d = ui.get_settings_cat_draft();
    if d.id == 0 {
        return;
    }
    let conn = open_db().unwrap();
    let c = draft_to_category(&conn, d.id as i64, &d);
    let _ = REPO.update(&conn, &c);
}

// ---------- settings_cat_selected ----------
/// Выбор строки списка (индекс): загружает карточку категории.
pub fn settings_cat_selected(ui: &MainWindow, idx: i32) {
    if ui.get_settings_cat_adding() || idx < 0 {
        return;
    }
    let list: Vec<ComboItem> = ui.get_settings_cats().iter().collect();
    let Some(item) = list.get(idx as usize) else { return };
    ui.set_settings_cat_select(idx);
    let conn = open_db().unwrap();
    load_cat(ui, &conn, item.id as i64);
}

// ---------- settings_cat_field_changed ----------
/// Сохраняет правку поля; при смене имени — пересортировка списка.
pub fn settings_cat_field_changed(ui: &MainWindow, field: String) {
    if ui.get_settings_cat_adding() {
        return;
    }
    persist_cat_edit(ui);
    if field.as_str() == "name" {
        refresh_cat_names(ui);
    }
    let conn = open_db().unwrap();
    crate::combos::load_combos(ui, &conn);
    if field.as_str() == "name" || field.as_str() == "sublevel" || field.as_str() == "belongs-to" {
        crate::ops::refresh_ops(ui);
    }
}

// ---------- settings_cat_direction_changed ----------
/// Смена направления категории (доход/расход/перевод).
pub fn settings_cat_direction_changed(ui: &MainWindow, d: i32) {
    if ui.get_settings_cat_adding() {
        return;
    }
    let mut dr = ui.get_settings_cat_draft();
    dr.direction = d;
    ui.set_settings_cat_draft(dr);
    persist_cat_edit(ui);
    if let Ok(conn) = open_db() {
        crate::combos::load_combos(ui, &conn);
    }
    crate::ops::refresh_ops(ui);
}

// ---------- settings_cat_add ----------
/// Переводит карточку в режим добавления категории.
pub fn settings_cat_add(ui: &MainWindow) {
    if ui.get_settings_tab() != 3 {
        return;
    }
    ui.set_settings_cat_adding(true);
    ui.set_settings_cat_select(-1);
    reset_cat_draft(ui);
}

// ---------- settings_cat_cancel ----------
/// Отменяет добавление и возвращает выбранную категорию.
pub fn settings_cat_cancel(ui: &MainWindow) {
    ui.set_settings_cat_adding(false);
    let conn = open_db().unwrap();
    let list: Vec<ComboItem> = ui.get_settings_cats().iter().collect();
    let idx = ui.get_settings_cat_select();
    if idx >= 0 && (idx as usize) < list.len() {
        load_cat(ui, &conn, list[idx as usize].id as i64);
    } else if list.is_empty() {
        reset_cat_draft(ui);
    } else {
        ui.set_settings_cat_select(0);
        load_cat(ui, &conn, list[0].id as i64);
    }
}

// ---------- settings_cat_save ----------
/// Создаёт категорию из черновика и обновляет список.
pub fn settings_cat_save(ui: &MainWindow) {
    let d = ui.get_settings_cat_draft();
    if d.name.to_string().trim().is_empty() {
        return;
    }
    let conn = open_db().unwrap();
    let c = draft_to_category(&conn, 0, &d);
    let new_id = REPO.insert(&conn, &c).unwrap_or(0);
    ui.set_settings_cat_adding(false);
    refresh_settings_cats(ui, &conn);
    let list: Vec<ComboItem> = ui.get_settings_cats().iter().collect();
    if let Some(idx) = list.iter().position(|x| x.id as i64 == new_id) {
        ui.set_settings_cat_select(idx as i32);
        load_cat(ui, &conn, new_id);
    }
    crate::combos::load_combos(ui, &conn);
    crate::ops::refresh_ops(ui);
}

// ---------- settings_cat_delete ----------
/// Удаляет категорию и обновляет список.
pub fn settings_cat_delete(ui: &MainWindow) {
    if ui.get_settings_tab() != 3 {
        return;
    }
    let d = ui.get_settings_cat_draft();
    if d.id > 0 {
        let conn = open_db().unwrap();
        let _ = REPO.delete(&conn, d.id as i64);
        ui.set_settings_cat_select(-1);
        refresh_settings_cats(ui, &conn);
        crate::combos::load_combos(ui, &conn);
        crate::ops::refresh_ops(ui);
    }
}
