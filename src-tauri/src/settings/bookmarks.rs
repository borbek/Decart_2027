//! Адаптер раздела настроек «Закладки».
//!
//! Переводит драфт интерфейса ([`BookmarkDraft`]) в модель [`Bookmark`] и
//! вызывает [`BookmarkRepo`]. SQL здесь нет — он в `store/bookmarks.rs`.

use crate::ui_model::ListModel;
use rusqlite::Connection;
use crate::{ BookmarkDraft, ComboItem, MainWindow };
use crate::db::open_db;
use crate::helpers::{ bookmark_cols, cols_from_str, cols_to_str, to_ss, COLS_REGULAR };
use crate::model::Bookmark;
use crate::store::{ BookmarkRepo, Repository };
use crate::tabs::refresh_tabs;

/// Репозиторий закладок.
const REPO: BookmarkRepo = BookmarkRepo;

// ---------- bm_items ----------
// Закладки главного окна = «Все счета» + счета + закладки (все, включая скрытые).
fn bm_items(conn: &Connection) -> Vec<ComboItem> {
    let mut items: Vec<ComboItem> = Vec::new();
    items.push(ComboItem { id: -1, text: to_ss("Все счета") });
    let accounts: Vec<ComboItem> = crate::store::refs::accounts_combo(conn)
        .into_iter()
        .map(|(id, name)| ComboItem { id: id as i32, text: to_ss(&name) })
        .collect();
    items.extend(accounts);
    for (id, name) in REPO.list_summaries(conn).unwrap_or_default() {
        items.push(ComboItem { id: id as i32, text: to_ss(&name) });
    }
    items
}

// ---------- refresh_settings_bookmarks ----------
/// Перечитывает список закладок (Все счета + счета + закладки) в уже
/// открытом соединении — чтобы обработчику не приходилось открывать базу повторно.
pub fn refresh_settings_bookmarks(ui: &MainWindow, conn: &Connection) {
    let list = bm_items(conn);
    ui.set_settings_bookmarks(ListModel::from(list.clone()));

    let sel = ui.get_settings_bookmark_select();
    let idx = if sel >= 0 && (sel as usize) < list.len() {
        sel
    } else if list.is_empty() {
        -1
    } else {
        0
    };
    ui.set_settings_bookmark_select(idx);
    if idx >= 0 {
        let id = list[idx as usize].id as i64;
        if id > 0 {
            load_bookmark(ui, conn, id);
        } else {
            reset_draft(ui);
        }
    } else {
        reset_draft(ui);
    }
}

// ---------- refresh_bookmark_names ----------
/// Обновляет только список имён (после переименования) в уже открытом соединении.
fn refresh_bookmark_names(ui: &MainWindow, conn: &Connection) {
    let fresh = bm_items(conn);
    ui.set_settings_bookmarks(ListModel::from(fresh));
}

// ---------- reset_draft ----------
/// Сбрасывает черновик закладки; колонки — пресет обычной закладки.
pub fn reset_draft(ui: &MainWindow) {
    let mut d = BookmarkDraft::default();
    d.cols = to_ss(COLS_REGULAR);
    ui.set_settings_bookmark_draft(d);
    set_col_checked(ui, &cols_from_str(COLS_REGULAR));
}

// ---------- set_col_checked ----------
/// Проставляет галочки видимости колонок из массива.
pub fn set_col_checked(ui: &MainWindow, arr: &[bool]) {
    ui.set_settings_bookmark_col_checked(ListModel::from(arr.to_vec()));
}

// ---------- draft_to_bookmark ----------
/// Поля карточки из драфта интерфейса; остальные поля (filter, btype, group_id)
/// редактируются в других местах и берутся из текущей записи.
fn draft_to_bookmark(base: Bookmark, d: &BookmarkDraft) -> Bookmark {
    Bookmark {
        id: base.id,
        name: d.name.to_string(),
        visible: d.visible,
        sort_mode: d.sort_mode,
        apply_filter: d.apply_filter,
        cols: d.cols.to_string(),
        filter: base.filter,
        btype: base.btype,
        group_id: base.group_id,
    }
}

// ---------- load_bookmark ----------
/// Загружает закладку в черновик и восстанавливает галочки колонок из cols.
pub fn load_bookmark(ui: &MainWindow, conn: &Connection, id: i64) {
    if let Some(b) = REPO.get(conn, id).unwrap_or(None) {
        let d = BookmarkDraft {
            id: b.id as i32,
            name: to_ss(&b.name),
            btype: b.btype as i32,
            visible: b.visible,
            sort_mode: b.sort_mode,
            apply_filter: b.apply_filter,
            cols: to_ss(&b.cols),
        };
        ui.set_settings_bookmark_draft(d);
        set_col_checked(ui, &bookmark_cols(b.btype, &b.cols));
    }
}

// ---------- persist_edit_with ----------
/// Пишет правки закладки в БД (только для редактирования) в уже открытом
/// соединении. Читает существующую запись и обновляет только поля карточки:
/// filter, btype, group_id затирать нельзя — они редактируются в других местах.
fn persist_edit_with(ui: &MainWindow, conn: &Connection) {
    if ui.get_settings_bookmark_adding() {
        return;
    }
    let d = ui.get_settings_bookmark_draft();
    if d.id == 0 {
        return;
    }
    if let Some(base) = REPO.get(conn, d.id as i64).unwrap_or(None) {
        let b = draft_to_bookmark(base, &d);
        let _ = REPO.update(conn, &b);
    }
}

// ---------- persist_edit ----------
/// Пишет правки закладки в БД (только для редактирования).
pub fn persist_edit(ui: &MainWindow) {
    let conn = open_db().unwrap();
    persist_edit_with(ui, &conn);
}

// ---------- settings_bm_selected ----------
/// Выбор строки списка (индекс): загружает черновик закладки.
/// «Все счета» (id = -1) не редактируется — черновик сбрасывается.
pub fn settings_bm_selected(ui: &MainWindow, idx: i32) {
    if ui.get_settings_bookmark_adding() || idx < 0 {
        return;
    }
    let list: Vec<ComboItem> = ui.get_settings_bookmarks().iter().collect();
    let Some(item) = list.get(idx as usize) else { return };
    ui.set_settings_bookmark_select(idx);
    if item.id > 0 {
        let conn = open_db().unwrap();
        load_bookmark(ui, &conn, item.id as i64);
    } else {
        reset_draft(ui);
    }
}

// ---------- settings_bm_name_changed ----------
/// Сохраняет имя и пересортировывает список.
pub fn settings_bm_name_changed(ui: &MainWindow) {
    if ui.get_settings_bookmark_adding() {
        return;
    }
    let conn = open_db().unwrap();
    persist_edit_with(ui, &conn);
    refresh_bookmark_names(ui, &conn);
}

// ---------- settings_bm_sort_mode_changed ----------
/// Смена режима сортировки закладки.
pub fn settings_bm_sort_mode_changed(ui: &MainWindow, mode: i32) {
    if ui.get_settings_bookmark_adding() {
        return;
    }
    let mut d = ui.get_settings_bookmark_draft();
    d.sort_mode = mode;
    ui.set_settings_bookmark_draft(d);
    persist_edit(ui);
}

// ---------- settings_bm_apply_filter_changed ----------
/// Переключатель «применять фильтр» для закладки.
pub fn settings_bm_apply_filter_changed(ui: &MainWindow) {
    if ui.get_settings_bookmark_adding() {
        return;
    }
    let conn = open_db().unwrap();
    persist_edit_with(ui, &conn);
    // флаг мог изменить активную закладку — перестраиваем таблицу и статус
    crate::ops::load_ops(ui, &conn);
}

// ---------- settings_bm_visible_changed ----------
/// Переключатель видимости закладки; обновляет табы.
pub fn settings_bm_visible_changed(ui: &MainWindow) {
    if ui.get_settings_bookmark_adding() {
        return;
    }
    let conn = open_db().unwrap();
    persist_edit_with(ui, &conn);
    let d = ui.get_settings_bookmark_draft();
    if d.id > 0 {
        refresh_tabs(ui, &conn);
    }
}

// ---------- settings_bm_col_toggled ----------
/// Переключает одну колонку видимости и пересобирает строку cols.
pub fn settings_bm_col_toggled(ui: &MainWindow, idx: i32, checked: bool) {
    let mut arr: Vec<bool> = ui.get_settings_bookmark_col_checked().iter().collect();
    if idx >= 0 && (idx as usize) < arr.len() {
        arr[idx as usize] = checked;
    }
    set_col_checked(ui, &arr);
    let mut d = ui.get_settings_bookmark_draft();
    d.cols = to_ss(&cols_to_str(&arr));
    ui.set_settings_bookmark_draft(d);
    persist_edit(ui);
}

// ---------- settings_bm_filter_settings ----------
/// Открывает диалог настройки фильтра закладки.
pub fn settings_bm_filter_settings(ui: &MainWindow) {
    crate::filter_settings::open_filter_settings(ui);
}

// ---------- settings_bm_add ----------
/// Переводит карточку в режим добавления закладки.
pub fn settings_bm_add(ui: &MainWindow) {
    if ui.get_settings_tab() != 0 {
        // содержимое прочих разделов будет реализовано на следующем этапе
        return;
    }
    ui.set_settings_bookmark_adding(true);
    ui.set_settings_bookmark_select(-1);
    reset_draft(ui);
}

// ---------- settings_bm_cancel ----------
/// Отменяет добавление и возвращает выбранную закладку.
pub fn settings_bm_cancel(ui: &MainWindow) {
    ui.set_settings_bookmark_adding(false);
    let conn = open_db().unwrap();
    let list: Vec<ComboItem> = ui.get_settings_bookmarks().iter().collect();
    let idx = ui.get_settings_bookmark_select();
    if idx >= 0 && (idx as usize) < list.len() {
        let id = list[idx as usize].id as i64;
        if id > 0 {
            load_bookmark(ui, &conn, id);
        } else {
            reset_draft(ui);
        }
    } else if list.is_empty() {
        reset_draft(ui);
    } else {
        ui.set_settings_bookmark_select(0);
        load_bookmark(ui, &conn, list[0].id as i64);
    }
}

// ---------- settings_bm_save ----------
/// Создаёт закладку из черновика и обновляет табы.
pub fn settings_bm_save(ui: &MainWindow) {
    let d = ui.get_settings_bookmark_draft();
    if d.name.to_string().trim().is_empty() {
        return;
    }
    let conn = open_db().unwrap();
    let b = Bookmark {
        id: 0,
        name: d.name.to_string(),
        visible: d.visible,
        sort_mode: d.sort_mode,
        apply_filter: d.apply_filter,
        cols: d.cols.to_string(),
        filter: String::new(),
        btype: 0,
        group_id: 0,
    };
    let new_id = REPO.insert(&conn, &b).unwrap_or(0);
    ui.set_settings_bookmark_adding(false);
    refresh_settings_bookmarks(ui, &conn);
    let list: Vec<ComboItem> = ui.get_settings_bookmarks().iter().collect();
    if let Some(idx) = list.iter().position(|x| x.id as i64 == new_id) {
        ui.set_settings_bookmark_select(idx as i32);
        load_bookmark(ui, &conn, new_id);
    }
    refresh_tabs(ui, &conn);
}

// ---------- settings_bm_delete ----------
/// Удаляет закладку и обновляет список и табы.
pub fn settings_bm_delete(ui: &MainWindow) {
    if ui.get_settings_tab() != 0 {
        // содержимое прочих разделов будет реализовано на следующем этапе
        return;
    }
    let d = ui.get_settings_bookmark_draft();
    if d.id > 0 {
        let conn = open_db().unwrap();
        let _ = REPO.delete(&conn, d.id as i64);
        ui.set_settings_bookmark_select(-1);
        refresh_settings_bookmarks(ui, &conn);
        refresh_tabs(ui, &conn);
    }
}
