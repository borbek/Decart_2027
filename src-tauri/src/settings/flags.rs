//! Адаптер раздела настроек «Метки».
//!
//! Переводит драфт интерфейса ([`FlagSettingsDraft`]) в модель [`Flag`] и
//! вызывает [`FlagRepo`]. SQL здесь нет — он в `store/flags.rs`.

use crate::ui_model::ListModel;
use rusqlite::Connection;
use crate::{ ComboItem, FlagSettingsDraft, MainWindow };
use crate::db::open_db;
use crate::helpers::to_ss;
use crate::model::Flag;
use crate::store::{ FlagRepo, Repository };

/// Репозиторий меток.
const REPO: FlagRepo = FlagRepo;

// ---------- Раздел «Метки» (таб 7) ----------

// ---------- flag_items ----------
/// id и имена меток для выпадающего списка.
fn flag_items(conn: &Connection) -> Vec<ComboItem> {
    REPO.list_summaries(conn)
        .unwrap_or_default()
        .into_iter()
        .map(|(id, name)| ComboItem { id: id as i32, text: to_ss(&name) })
        .collect()
}

// ---------- refresh_settings_flags ----------
/// Перечитывает список меток и загружает выбранную в уже открытом
/// соединении — чтобы обработчику не приходилось открывать базу повторно.
pub fn refresh_settings_flags(ui: &MainWindow, conn: &Connection) {
    let list = flag_items(conn);
    ui.set_settings_flags(ListModel::from(list.clone()));

    let sel = ui.get_settings_flag_select();
    let idx = if sel >= 0 && (sel as usize) < list.len() {
        sel
    } else if list.is_empty() {
        -1
    } else {
        0
    };
    ui.set_settings_flag_select(idx);
    if idx >= 0 {
        load_flag(ui, conn, list[idx as usize].id as i64);
    } else {
        reset_flag_draft(ui);
    }
}

// ---------- refresh_flag_names ----------
/// Обновляет только список имён (после переименования).
fn refresh_flag_names(ui: &MainWindow) {
    let conn = open_db().unwrap();
    ui.set_settings_flags(ListModel::from(flag_items(&conn)));
}

// ---------- reset_flag_draft ----------
/// Сбрасывает карточку метки в пустой черновик.
fn reset_flag_draft(ui: &MainWindow) {
    ui.set_settings_flag_draft(FlagSettingsDraft {
        id: 0,
        name: to_ss(""),
        icon: 0,
        color: 0,
        notes: to_ss(""),
    });
}

// ---------- draft_to_flag ----------
/// Модель метки из полей карточки.
fn draft_to_flag(id: i64, d: &FlagSettingsDraft) -> Flag {
    Flag {
        id,
        name: d.name.to_string(),
        icon: d.icon as i64,
        color: d.color as i64,
        notes: d.notes.to_string(),
    }
}

// ---------- load_flag ----------
/// Загружает поля метки в черновик.
fn load_flag(ui: &MainWindow, conn: &Connection, id: i64) {
    if let Some(f) = REPO.get(conn, id).unwrap_or(None) {
        let d = FlagSettingsDraft {
            id: f.id as i32,
            name: to_ss(&f.name),
            icon: f.icon as i32,
            color: f.color as i32,
            notes: to_ss(&f.notes),
        };
        ui.set_settings_flag_draft(d);
    }
}

// ---------- persist_flag_edit ----------
/// Пишет правки карточки метки в БД (только для редактирования).
fn persist_flag_edit(ui: &MainWindow) {
    if ui.get_settings_flag_adding() {
        return;
    }
    let d = ui.get_settings_flag_draft();
    if d.id == 0 {
        return;
    }
    let conn = open_db().unwrap();
    let f = draft_to_flag(d.id as i64, &d);
    let _ = REPO.update(&conn, &f);
}

// ---------- settings_flag_selected ----------
/// Выбор строки списка (индекс): загружает карточку метки.
pub fn settings_flag_selected(ui: &MainWindow, idx: i32) {
    if ui.get_settings_flag_adding() || idx < 0 {
        return;
    }
    let list: Vec<ComboItem> = ui.get_settings_flags().iter().collect();
    let Some(item) = list.get(idx as usize) else { return };
    ui.set_settings_flag_select(idx);
    let conn = open_db().unwrap();
    load_flag(ui, &conn, item.id as i64);
}

// ---------- settings_flag_field_changed ----------
/// Сохраняет правку поля; при смене имени — пересортировка списка.
pub fn settings_flag_field_changed(ui: &MainWindow, field: String) {
    persist_flag_edit(ui);
    if field.as_str() == "name" {
        refresh_flag_names(ui);
    }
}

// ---------- settings_flag_add ----------
/// Переводит карточку в режим добавления метки.
pub fn settings_flag_add(ui: &MainWindow) {
    if ui.get_settings_tab() != 7 {
        // содержимое прочих разделов будет реализовано на следующем этапе
        return;
    }
    ui.set_settings_flag_adding(true);
    ui.set_settings_flag_select(-1);
    reset_flag_draft(ui);
}

// ---------- settings_flag_cancel ----------
/// Отменяет добавление и возвращает выбранную метку.
pub fn settings_flag_cancel(ui: &MainWindow) {
    ui.set_settings_flag_adding(false);
    let conn = open_db().unwrap();
    let list: Vec<ComboItem> = ui.get_settings_flags().iter().collect();
    let idx = ui.get_settings_flag_select();
    if idx >= 0 && (idx as usize) < list.len() {
        load_flag(ui, &conn, list[idx as usize].id as i64);
    } else if list.is_empty() {
        reset_flag_draft(ui);
    } else {
        ui.set_settings_flag_select(0);
        load_flag(ui, &conn, list[0].id as i64);
    }
}

// ---------- settings_flag_save ----------
/// Создаёт метку из черновика и обновляет список.
pub fn settings_flag_save(ui: &MainWindow) {
    let d = ui.get_settings_flag_draft();
    if d.name.to_string().trim().is_empty() {
        return;
    }
    let conn = open_db().unwrap();
    let f = draft_to_flag(0, &d);
    let new_id = REPO.insert(&conn, &f).unwrap_or(0);
    ui.set_settings_flag_adding(false);
    refresh_settings_flags(ui, &conn);
    let list: Vec<ComboItem> = ui.get_settings_flags().iter().collect();
    if let Some(idx) = list.iter().position(|x| x.id as i64 == new_id) {
        ui.set_settings_flag_select(idx as i32);
        load_flag(ui, &conn, new_id);
    }
}

// ---------- settings_flag_delete ----------
/// Удаляет метку; сначала чистит связки operation_flags, затем саму метку.
pub fn settings_flag_delete(ui: &MainWindow) {
    if ui.get_settings_tab() != 7 {
        // содержимое прочих разделов будет реализовано на следующем этапе
        return;
    }
    let d = ui.get_settings_flag_draft();
    if d.id > 0 {
        let conn = open_db().unwrap();
        let _ = REPO.delete_operation_links(&conn, d.id as i64);
        let _ = REPO.delete(&conn, d.id as i64);
        ui.set_settings_flag_select(-1);
        refresh_settings_flags(ui, &conn);
    }
}
