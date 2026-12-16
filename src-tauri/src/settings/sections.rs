//! Адаптер раздела настроек «Разделы».
//!
//! Переводит драфт Slint ([`SectionDraft`]) в модель [`Section`] и
//! вызывает [`SectionRepo`]. SQL здесь нет — он в `store/sections.rs`.

use rusqlite::Connection;
use slint::{ Model, ModelRc };
use crate::{ ComboItem, MainWindow, SectionDraft };
use crate::db::open_db;
use crate::helpers::to_ss;
use crate::model::Section;
use crate::store::{ Repository, SectionRepo };

/// Репозиторий разделов.
const REPO: SectionRepo = SectionRepo;

// ---------- sec_items ----------
// Разделы = строки таблицы sections.
fn sec_items(conn: &Connection) -> Vec<ComboItem> {
    REPO.list_summaries(conn)
        .unwrap_or_default()
        .into_iter()
        .map(|(id, name)| ComboItem { id: id as i32, text: to_ss(&name) })
        .collect()
}

// ---------- refresh_settings_sections ----------
/// Перечитывает список разделов и загружает выбранный в уже открытом
/// соединении — чтобы обработчику не приходилось открывать базу повторно.
pub fn refresh_settings_sections(ui: &MainWindow, conn: &Connection) {
    let list = sec_items(conn);
    ui.set_settings_sections(ModelRc::new(slint::VecModel::from(list.clone())));

    let sel = ui.get_settings_section_select();
    let idx = if sel >= 0 && (sel as usize) < list.len() {
        sel
    } else if list.is_empty() {
        -1
    } else {
        0
    };
    ui.set_settings_section_select(idx);
    if idx >= 0 {
        load_section(ui, conn, list[idx as usize].id as i64);
    } else {
        reset_sec_draft(ui);
    }
}

// ---------- refresh_sec_names ----------
/// Обновляет только список имён (после переименования).
fn refresh_sec_names(ui: &MainWindow) {
    let conn = open_db().unwrap();
    ui.set_settings_sections(ModelRc::new(slint::VecModel::from(sec_items(&conn))));
}

// ---------- reset_sec_draft ----------
/// Сбрасывает карточку раздела в пустой черновик.
fn reset_sec_draft(ui: &MainWindow) {
    ui.set_settings_section_draft(SectionDraft { id: 0, name: to_ss("") });
}

// ---------- load_section ----------
/// Загружает имя раздела в черновик.
fn load_section(ui: &MainWindow, conn: &Connection, id: i64) {
    if let Some(s) = REPO.get(conn, id).unwrap_or(None) {
        let d = SectionDraft { id: s.id as i32, name: to_ss(&s.name) };
        ui.set_settings_section_draft(d);
    }
}

// ---------- persist_sec_edit ----------
/// Пишет правки имени раздела в БД (только для редактирования).
/// Читает существующую запись: поле filter редактируется в другом месте
/// и не должно затираться.
fn persist_sec_edit(ui: &MainWindow) {
    if ui.get_settings_section_adding() {
        return;
    }
    let d = ui.get_settings_section_draft();
    if d.id == 0 {
        return;
    }
    let conn = open_db().unwrap();
    if let Some(mut s) = REPO.get(&conn, d.id as i64).unwrap_or(None) {
        s.name = d.name.to_string();
        let _ = REPO.update(&conn, &s);
    }
}

// ---------- settings_sec_selected ----------
/// Выбор раздела в списке: загружает его карточку.
pub fn settings_sec_selected(ui: &MainWindow, id: i32) {
    if ui.get_settings_section_adding() {
        return;
    }
    let list: Vec<ComboItem> = ui.get_settings_sections().iter().collect();
    if let Some(idx) = list.iter().position(|x| x.id == id) {
        ui.set_settings_section_select(idx as i32);
        let conn = open_db().unwrap();
        load_section(ui, &conn, id as i64);
    }
}

// ---------- settings_sec_name_changed ----------
/// Сохраняет имя раздела и пересортировывает список.
pub fn settings_sec_name_changed(ui: &MainWindow) {
    if ui.get_settings_section_adding() {
        return;
    }
    persist_sec_edit(ui);
    refresh_sec_names(ui);
}

// ---------- settings_sec_filter_settings ----------
/// Открывает диалог настройки фильтра раздела.
pub fn settings_sec_filter_settings(ui: &MainWindow) {
    crate::filter_settings::open_filter_settings(ui);
}

// ---------- settings_sec_add ----------
/// Переводит карточку в режим добавления раздела.
pub fn settings_sec_add(ui: &MainWindow) {
    if ui.get_settings_tab() != 1 {
        return;
    }
    ui.set_settings_section_adding(true);
    ui.set_settings_section_select(-1);
    reset_sec_draft(ui);
}

// ---------- settings_sec_cancel ----------
/// Отменяет добавление и возвращает выбранный раздел.
pub fn settings_sec_cancel(ui: &MainWindow) {
    ui.set_settings_section_adding(false);
    let conn = open_db().unwrap();
    let list: Vec<ComboItem> = ui.get_settings_sections().iter().collect();
    let idx = ui.get_settings_section_select();
    if idx >= 0 && (idx as usize) < list.len() {
        load_section(ui, &conn, list[idx as usize].id as i64);
    } else if list.is_empty() {
        reset_sec_draft(ui);
    } else {
        ui.set_settings_section_select(0);
        load_section(ui, &conn, list[0].id as i64);
    }
}

// ---------- settings_sec_save ----------
/// Создаёт раздел из черновика и обновляет список.
pub fn settings_sec_save(ui: &MainWindow) {
    let d = ui.get_settings_section_draft();
    if d.name.to_string().trim().is_empty() {
        return;
    }
    let conn = open_db().unwrap();
    let s = Section { id: 0, name: d.name.to_string(), filter: String::new() };
    let new_id = REPO.insert(&conn, &s).unwrap_or(0);
    ui.set_settings_section_adding(false);
    refresh_settings_sections(ui, &conn);
    let list: Vec<ComboItem> = ui.get_settings_sections().iter().collect();
    if let Some(idx) = list.iter().position(|x| x.id as i64 == new_id) {
        ui.set_settings_section_select(idx as i32);
        load_section(ui, &conn, new_id);
    }
}

// ---------- settings_sec_delete ----------
/// Удаляет раздел и обновляет список.
pub fn settings_sec_delete(ui: &MainWindow) {
    if ui.get_settings_tab() != 1 {
        return;
    }
    let d = ui.get_settings_section_draft();
    if d.id > 0 {
        let conn = open_db().unwrap();
        let _ = REPO.delete(&conn, d.id as i64);
        ui.set_settings_section_select(-1);
        refresh_settings_sections(ui, &conn);
    }
}
