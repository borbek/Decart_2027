//! Декарт 2026 — вкладки счетов: навигация и сохранение.
//!
//! Формирует список вкладок (счета и видимые закладки), переключает активную
//! вкладку с применением колонок/фильтра и обслуживает выделение строк.

use crate::ui_model::ListModel;
use std::sync::atomic::{ AtomicI32, Ordering };
use std::sync::Mutex;
use rusqlite::Connection;
use crate::{ MainWindow, TabInfo, ComboItem, FilterDraft };
use crate::db::open_db;
use crate::menus::info_dialog;
use crate::model::Account;
use crate::store::{ AccountRepo, BookmarkRepo, Repository };
use crate::store::tabs as tabs_store;
use crate::helpers::{ national_currency_id, parse_f64, to_ss, cols_from_str, bookmark_cols, COLS_ACCOUNT };
use crate::ops::{ load_ops, refresh_after_change };

/// Репозитории счетов и закладок.
const ACCOUNT_REPO: AccountRepo = AccountRepo;
const BOOKMARK_REPO: BookmarkRepo = BookmarkRepo;

// ---------- save_account ----------
/// Сохраняет счёт из диалога (insert/update) и обновляет интерфейс.
/// SQL — в `store/accounts.rs` (`insert_basic` / `update_basic`).
pub fn save_account(ui: &MainWindow) {
    let conn = open_db().unwrap();
    let d = ui.get_account_draft();
    let id = d.id as i64;
    // currency_id в драфте не заполняется, пока пользователь не выбрал валюту в комбо —
    // подставляем национальную валюту, если id некорректен
    let mut currency_id = d.currency_id as i64;
    if currency_id <= 0 {
        currency_id = national_currency_id(&conn);
    }
    let acc = Account {
        id,
        name: d.name.to_string(),
        currency_id,
        open_date: d.open_date.to_string(),
        open_sum: parse_f64(d.open_sum.as_ref()),
        parent_id: d.parent_id as i64,
        ..Account::default()
    };
    let res = if id == 0 {
        ACCOUNT_REPO.insert_basic(&conn, &acc)
    } else {
        // update возвращает число изменённых строк — приводим к идентификатору
        ACCOUNT_REPO.update_basic(&conn, &acc).map(|_| id)
    };
    let _ = res.unwrap_or(0);
    ui.set_account_dialog_visible(false);
    refresh_after_change(ui);
}

// ---------------------------------------------------------------------------
// Закладки
// ---------------------------------------------------------------------------
// ---------- ensure_debt_bookmarks ----------
/// Создаёт закладки «Долги» (btype=2) и «Ссуды» (btype=3), если их ещё нет.
/// Это обычные закладки: их можно скрыть или удалить.
fn ensure_debt_bookmarks(conn: &Connection) {
    BOOKMARK_REPO.ensure_debt(conn);
}

// ---------- debt_category_ids ----------
/// id системных категорий долга (kind=0) или ссуды (kind=1).
fn debt_category_ids(conn: &Connection, kind: i64) -> Vec<i32> {
    let names: [&str; 3] = if kind == 1 {
        ["Ссуда", "Возврат ссуды", "Начисление % (доход)"]
    } else {
        ["Долг", "Возврат долга", "Начисление % (расход)"]
    };
    let mut ids = Vec::new();
    for name in names {
        if let Some(id) = crate::store::ops::category_id_by_name(conn, name) {
            ids.push(id as i32);
        }
    }
    ids
}

// ---------- activate_declaration_bookmark ----------
/// Создаёт (если нужно) и активирует закладку «Налоговая декларация».
pub fn activate_declaration_bookmark(ui: &MainWindow, conn: &Connection) {
    let id = BOOKMARK_REPO.ensure_declaration(conn);
    refresh_tabs(ui, conn);
    let tabs: Vec<TabInfo> = ui.get_tabs().iter().collect();
    if let Some(idx) = tabs.iter().position(|t| t.is_bookmark && t.id as i64 == id) {
        switch_account_tab(ui, idx as i32);
    }
}

// ---------- bookmark_btype ----------
/// Тип закладки: 0 — обычная, 2 — «Долги», 3 — «Ссуды», 4 — декларация.
fn bookmark_btype(conn: &Connection, id: i64) -> i64 {
    BOOKMARK_REPO.btype_of(conn, id)
}

// ---------- active_debt_kind ----------
/// Вид долга активной закладки: 0 — «Долги», 1 — «Ссуды», иначе None.
pub fn active_debt_kind(ui: &MainWindow) -> Option<i64> {
    let tabs: Vec<TabInfo> = ui.get_tabs().iter().collect();
    let t = tabs.iter().find(|t| t.is_selected)?;
    if !t.is_bookmark || t.id <= 0 {
        return None;
    }
    let conn = open_db().unwrap();
    match bookmark_btype(&conn, t.id as i64) {
        2 => Some(0),
        3 => Some(1),
        _ => None,
    }
}

// ---------- build_tabs ----------
/// Строит вкладки: «Все счета», счета, группы закладок и видимые закладки
/// активной группы (или закладки вне групп).
fn build_tabs(ui: &MainWindow, conn: &Connection) {
    let active_group = ui.get_active_bookmark_group() as i64;
    let accounts: Vec<(i64, String)> = if active_group > 0 {
        tabs_store::accounts_by_group(conn, active_group)
    } else {
        tabs_store::accounts_without_group(conn)
    };
    let groups: Vec<(i64, String)> = tabs_store::bookmark_groups_list(conn);
    let active_group = ui.get_active_bookmark_group() as i64;
    let bookmarks: Vec<(i64, String, bool, i32, i64)> = BOOKMARK_REPO
        .list_for_group(conn, active_group)
        .unwrap_or_default()
        .into_iter()
        .map(|(id, name, vis, btype, gid)| (id, name, vis, btype as i32, gid))
        .collect();

    // активная вкладка: вид (0 — счёт, 1 — закладка, 2 — группа) и id
    let prev: Option<(u8, i64)> = ui.get_tabs().iter().find(|t| t.is_selected).map(|t| {
        let kind = if t.is_group { 2 } else if t.is_bookmark { 1 } else { 0 };
        (kind, t.id as i64)
    });

    let mut tabs = Vec::new();
    if active_group > 0 {
        // группа открыта: она сама — первая вкладка и кнопка возврата
        if let Some((_, name)) = groups.iter().find(|(id, _)| *id == active_group) {
            tabs.push(TabInfo {
                id: active_group as i32,
                title: to_ss(&format!("◀ {}", name)),
                subtitle: "".into(),
                is_selected: prev == Some((2, active_group)),
                is_bookmark: false,
                is_group: true,
                group_id: active_group as i32,
                visible: true,
                icon: -1,
                marked: false,
            });
        }
    } else {
        tabs.push(TabInfo {
            id: -1,
            title: "Все счета".into(),
            subtitle: "".into(),
            is_selected: prev == Some((0, -1)),
            is_bookmark: false,
            is_group: false,
            group_id: 0,
            visible: true,
            icon: -1,
            marked: false,
        });
    }
    for (id, name) in &accounts {
        tabs.push(TabInfo {
            id: *id as i32,
            title: to_ss(name),
            subtitle: "".into(),
            is_selected: prev == Some((0, *id)),
            is_bookmark: false,
            is_group: false,
            group_id: 0,
            visible: true,
            icon: -1,
            marked: false,
        });
    }
    if active_group == 0 {
        for (id, name) in &groups {
            tabs.push(TabInfo {
                id: *id as i32,
                title: to_ss(name),
                subtitle: "".into(),
                is_selected: prev == Some((2, *id)),
                is_bookmark: false,
                is_group: true,
                group_id: *id as i32,
                visible: true,
                icon: -1,
                marked: false,
            });
        }
    }
    for (id, name, vis, btype, gid) in &bookmarks {
        if *vis {
            tabs.push(TabInfo {
                id: *id as i32,
                title: to_ss(name),
                subtitle: "".into(),
                is_selected: prev == Some((1, *id)),
                is_bookmark: true,
                is_group: false,
                group_id: *gid as i32,
                visible: true,
                icon: *btype,
                marked: false,
            });
        }
    }
    // «Все счета» всегда первая, остальные — в сохранённом порядке tab_order
    let special = if tabs.first().is_some_and(|t| t.id == -1) {
        Some(tabs.remove(0))
    } else {
        None
    };
    let pos_map: std::collections::HashMap<(i64, i64), i64> = tabs_store::tab_order(conn);
    tabs.sort_by_key(|t| pos_map.get(&tab_key(t)).copied().unwrap_or(i64::MAX));
    if let Some(s) = special {
        tabs.insert(0, s);
    }
    // пометки Ctrl+кликом
    {
        let mut marks = MARKS.lock().unwrap();
        marks.retain(|k| tabs.iter().any(|t| tab_key(t) == *k));
        for t in tabs.iter_mut() {
            t.marked = marks.contains(&tab_key(t));
        }
    }
    if !tabs.iter().any(|t| t.is_selected)
        && let Some(first) = tabs.first_mut() {
            first.is_selected = true;
        }
    ui.set_tabs(ListModel::from(tabs));
}

// ---------- tab_key ----------
/// Ключ вкладки для порядка и пометок: 0 — счёт, 1 — закладка, 2 — группа.
fn tab_key(t: &TabInfo) -> (i64, i64) {
    let kind = if t.is_group { 2 } else if t.is_bookmark { 1 } else { 0 };
    (kind, t.id as i64)
}

// ---------- toggle_mark ----------
/// Ctrl+клик: пометить/снять пометку вкладки, не меняя активную.
pub fn toggle_mark(ui: &MainWindow, idx: i32) {
    let tabs: Vec<TabInfo> = ui.get_tabs().iter().collect();
    let Some(t) = tabs.get(idx as usize) else { return };
    let key = tab_key(t);
    {
        let mut marks = MARKS.lock().unwrap();
        if let Some(p) = marks.iter().position(|k| *k == key) {
            marks.remove(p);
        } else {
            marks.push(key);
        }
    }
    build_tabs(ui, &open_db().unwrap());
}

// ---------- tab_geometry ----------
/// Интерфейс сообщает положение вкладки — нужно для расчёта места вставки.
pub fn tab_geometry(idx: i32, x: f32, w: f32) {
    if idx < 0 {
        return;
    }
    let mut g = TAB_GEOM.lock().unwrap();
    let i = idx as usize;
    if g.len() <= i {
        g.resize(i + 1, (0.0, 0.0));
    }
    g[i] = (x, w);
}

// ---------- save_order ----------
/// Сохраняет порядок перечисленных вкладок, оставляя вкладки вне текущего
/// вида (скрытые закладки, вкладки других групп) после них — иначе их
/// позиции терялись бы при перетаскивании внутри группы.
fn save_order(conn: &Connection, items: &[(i64, i64)]) {
    let existing = tabs_store::tab_order(conn);
    let mut merged: Vec<(i64, i64)> = items.to_vec();
    let mut rest: Vec<((i64, i64), i64)> = existing
        .into_iter()
        .filter(|(k, _)| !items.contains(k))
        .collect();
    rest.sort_by_key(|(_, pos)| *pos);
    merged.extend(rest.into_iter().map(|(k, _)| k));
    tabs_store::save_tab_order(conn, &merged);
}

// ---------- is_fixed_tab ----------
/// Вкладки, которые не перетаскиваются: «Все счета» и заголовок открытой
/// группы (первая вкладка).
fn is_fixed_tab(t: &TabInfo, idx: usize) -> bool {
    t.id == -1 || (idx == 0 && t.is_group)
}

// ---------- move_tab_key ----------
/// Новый порядок после переноса `key` на позицию `insert_at` среди остальных
/// (индекс в списке без самой переносимой вкладки).
fn move_tab_key(current: &[(i64, i64)], key: (i64, i64), insert_at: usize) -> Vec<(i64, i64)> {
    let mut next: Vec<(i64, i64)> = current.iter().copied().filter(|k| *k != key).collect();
    next.insert(insert_at.min(next.len()), key);
    next
}

// ---------- tab_drag_drop ----------
/// Ручной порядок вкладок: переносит вкладку from на место под курсором x.
/// Место вставки — число остальных вкладок, чья середина левее курсора.
pub fn tab_drag_drop(ui: &MainWindow, from: i32, x: f32) {
    let tabs: Vec<TabInfo> = ui.get_tabs().iter().collect();
    if from < 0 || from as usize >= tabs.len() {
        return;
    }
    if is_fixed_tab(&tabs[from as usize], from as usize) {
        return;
    }
    let current: Vec<(i64, i64)> = tabs
        .iter()
        .enumerate()
        .filter(|(i, t)| !is_fixed_tab(t, *i))
        .map(|(_, t)| tab_key(t))
        .collect();
    let key = tab_key(&tabs[from as usize]);
    if !current.contains(&key) {
        return;
    }
    let geom = TAB_GEOM.lock().unwrap().clone();
    let mut insert_at = 0usize;
    for (i, t) in tabs.iter().enumerate() {
        if is_fixed_tab(t, i) {
            continue;
        }
        let k = tab_key(t);
        if k == key {
            continue; // саму переносимую вкладку не считаем
        }
        let (gx, gw) = geom.get(i).copied().unwrap_or((0.0, 0.0));
        if gw > 0.0 && x > gx + gw / 2.0 {
            insert_at += 1;
        }
    }
    let next = move_tab_key(&current, key, insert_at);
    if next == current {
        return;
    }
    let conn = open_db().unwrap();
    save_order(&conn, &next);
    build_tabs(ui, &conn);
}

// ---------- refresh_tabs ----------
/// Перестраивает вкладки и выбирает активную.
pub fn refresh_tabs(ui: &MainWindow, conn: &Connection) {
    ensure_debt_bookmarks(conn);
    build_tabs(ui, conn);
    select_tab_default(ui);
}
// ---------- select_tab_default ----------
/// Переключает на текущую выбранную вкладку (или первую).
pub fn select_tab_default(ui: &MainWindow) {
    let tabs: Vec<TabInfo> = ui.get_tabs().iter().collect();
    let mut sel_idx = 0;
    if !tabs.is_empty() {
        sel_idx = tabs.iter().position(|t| t.is_selected).unwrap_or(0);
    }
    switch_account_tab(ui, sel_idx as i32);
}

// ---------- switch_account_tab ----------
/// Делает вкладку активной: закладка — колонки, счёт — фильтр и перезагрузка.
pub fn switch_account_tab(ui: &MainWindow, idx: i32) {
    let tabs: Vec<TabInfo> = ui.get_tabs().iter().collect();
    if idx < 0 || (idx as usize) >= tabs.len() {
        return;
    }
    let mut new_tabs: Vec<TabInfo> = ui.get_tabs().iter().collect();
    for (i, t) in new_tabs.iter_mut().enumerate() {
        t.is_selected = i == idx as usize;
    }
    ui.set_tabs(ListModel::from(new_tabs));

    let t = &tabs[idx as usize];
    let conn = open_db().unwrap();
    if t.is_group {
        // группа: первый клик открывает, повторный — кнопка возврата
        let back = ui.get_active_bookmark_group() == t.id;
        ui.set_active_bookmark_group(if back { 0 } else { t.id });
        build_tabs(ui, &conn);
        return;
    }
    // выход из группы по «Все счета»: возвращаем закладки вне групп
    if t.id == -1 && ui.get_active_bookmark_group() != 0 {
        ui.set_active_bookmark_group(0);
        build_tabs(ui, &conn);
    }
    if t.id > 0 && t.is_bookmark {
        // закладка: применяем колонки; «Долги»/«Ссуды» ещё и отбирают категории.
        // Чужой фильтр предыдущей вкладки сбрасываем: сохранённый фильтр
        // закладки (если включён «применить фильтр») загрузит load_ops.
        let cols_str: String = BOOKMARK_REPO.cols_of(&conn, t.id as i64);
        let bt = bookmark_btype(&conn, t.id as i64);
        apply_cols(ui, &bookmark_cols(bt, &cols_str));
        let ids: Vec<i32> = if bt == 2 {
            debt_category_ids(&conn, 0)
        } else if bt == 3 {
            debt_category_ids(&conn, 1)
        } else {
            Vec::new()
        };
        ui.set_filter_category_ids(ListModel::from(ids));
        ui.set_filter_draft(FilterDraft::default());
        load_ops(ui, &conn);
    } else {
        // все счета / отдельный счёт — пресет закладки-счёта, фильтр сброшен
        apply_cols(ui, &cols_from_str(COLS_ACCOUNT));
        ui.set_filter_category_ids(ListModel::from(Vec::<i32>::new()));
        let mut f = FilterDraft::default();
        f.account_id = if t.id > 0 { t.id } else { 0 };
        ui.set_filter_draft(f);
        load_ops(ui, &conn);
    }
}

// ---------- tab_context ----------
/// Правая кнопка по вкладке: удалить / добавить / в группу / Долги-Ссуды.
pub fn tab_context(ui: &MainWindow, idx: i32, action: String) {
    let tabs: Vec<TabInfo> = ui.get_tabs().iter().collect();
    if idx < 0 || (idx as usize) >= tabs.len() {
        return;
    }
    let t = &tabs[idx as usize];
    let conn = open_db().unwrap();
    match action.as_str() {
        "add" => ui.set_bookmark_dialog_visible(true),
        "toggle-debts" => {
            let _ = BOOKMARK_REPO.toggle_debts_visible(&conn);
            refresh_tabs(ui, &conn);
        }
        "group" => {
            open_group_dialog(ui, idx);
        }
        "group-marked" => {
            group_selected(ui);
        }
        "delete-marked" => {
            let marks = MARKS.lock().unwrap().clone();
            if marks.len() < 2 {
                info_dialog(ui, "Удаление", "Отметьте вкладки Ctrl+кликом.");
                return;
            }
            let mut ids: Vec<i64> = Vec::new();
            let mut rest = 0;
            for (kind, id) in &marks {
                if *kind == 1 {
                    let bt = bookmark_btype(&conn, *id);
                    if bt == 2 || bt == 3 {
                        rest += 1;
                    } else {
                        ids.push(*id);
                    }
                } else {
                    rest += 1;
                }
            }
            if ids.is_empty() {
                info_dialog(ui, "Удаление", "Выделены только счета, группы и «Долги/Ссуды» — их удалять нельзя.");
                return;
            }
            let mut text = format!("Удалить отмеченные закладки: {}?", ids.len());
            if rest > 0 {
                text.push_str(&format!(" ({rest} вкладок пропущено)"));
            }
            let answer = rfd::MessageDialog::new()
                .set_title("Удаление закладок")
                .set_description(&text)
                .set_buttons(rfd::MessageButtons::YesNo)
                .show();
            if answer != rfd::MessageDialogResult::Yes {
                return;
            }
            for id in ids {
                let _ = BOOKMARK_REPO.delete(&conn, id);
            }
            MARKS.lock().unwrap().clear();
            refresh_tabs(ui, &conn);
        }
        "toggle-visible" => {
            if !t.is_bookmark {
                info_dialog(ui, "Закладки", "Скрывать можно только закладки, а не счета.");
                return;
            }
            tabs_store::toggle_bookmark_visible(&conn, t.id as i64);
            refresh_tabs(ui, &conn);
        }
        "copy" => {
            if t.is_bookmark {
                let bt = bookmark_btype(&conn, t.id as i64);
                if bt != 0 {
                    info_dialog(ui, "Закладки", "Копировать можно только обычную закладку.");
                    return;
                }
                if let Some(b) = BOOKMARK_REPO.get(&conn, t.id as i64).unwrap_or(None) {
                    let new_name = format!("{} (копия)", b.name);
                    let _ = BOOKMARK_REPO.copy(&conn, t.id as i64, &new_name);
                    refresh_tabs(ui, &conn);
                    crate::settings::refresh_settings_bookmarks(ui, &conn);
                }
            }
        }
        "delete" => {
            if t.is_bookmark {
                let bt = bookmark_btype(&conn, t.id as i64);
                if bt != 0 {
                    info_dialog(ui, "Удаление", "Удалять можно только обычную закладку.");
                    return;
                }
                let answer = rfd::MessageDialog::new()
                    .set_title("Удаление закладки")
                    .set_description(format!("Удалить закладку «{}»?", t.title))
                    .set_buttons(rfd::MessageButtons::YesNo)
                    .show();
                if answer != rfd::MessageDialogResult::Yes {
                    return;
                }
                let _ = BOOKMARK_REPO.delete(&conn, t.id as i64);
                refresh_tabs(ui, &conn);
            } else if !t.is_group && t.id > 0 {
                let n = tabs_store::account_ops_count(&conn, t.id as i64);
                if n > 0 {
                    info_dialog(ui, "Удаление счёта", &format!("У счёта есть операции ({n}) — удалять нельзя."));
                    return;
                }
                // удаление счёта — только после подтверждения
                let answer = rfd::MessageDialog::new()
                    .set_title("Удаление счёта")
                    .set_description(format!("Удалить счёт «{}»?", t.title))
                    .set_buttons(rfd::MessageButtons::YesNo)
                    .show();
                if answer != rfd::MessageDialogResult::Yes {
                    return;
                }
                let _ = ACCOUNT_REPO.delete(&conn, t.id as i64);
                refresh_after_change(ui);
            }
        }
        _ => {}
    }
}
// ---------- fill_group_items ----------
/// Заполняет список групп в диалоге выбора группы.
fn fill_group_items(ui: &MainWindow) {
    let conn = open_db().unwrap();
    let rows: Vec<(i64, String)> = tabs_store::bookmark_groups_list(&conn);
    let items: Vec<ComboItem> = rows
        .into_iter()
        .map(|(id, name)| ComboItem { id: id as i32, text: to_ss(&name) })
        .collect();
    ui.set_group_items(ListModel::from(items));
}

// ---------- open_group_dialog ----------
/// Открывает диалог выбора/создания группы для вкладки idx.
pub fn open_group_dialog(ui: &MainWindow, idx: i32) {
    let tabs: Vec<TabInfo> = ui.get_tabs().iter().collect();
    let Some(t) = tabs.get(idx as usize) else { return };
    fill_group_items(ui);
    ui.set_group_name("".into());
    ui.set_group_tab_title(t.title.clone());
    ui.set_group_tab_idx(idx);
    ui.set_group_dialog_visible(true);
}

// ---------- group_selected ----------
/// «Поместить в группу выделенные…»: диалог группы для помеченных вкладок.
pub fn group_selected(ui: &MainWindow) {
    if MARKS.lock().unwrap().len() < 2 {
        info_dialog(ui, "Группа", "Отметьте вкладки Ctrl+кликом.");
        return;
    }
    fill_group_items(ui);
    ui.set_group_name("".into());
    ui.set_group_tab_title("выделенные вкладки".into());
    ui.set_group_tab_idx(-1);
    ui.set_group_dialog_visible(true);
}

// ---------- group_pick ----------
/// Назначает вкладке группу (0 — без группы) и закрывает диалог.
pub fn group_pick(ui: &MainWindow, gid: i32) {
    let conn = open_db().unwrap();
    // «выделенные вкладки»: переносим все помеченные
    if ui.get_group_tab_idx() < 0 {
        let marks = MARKS.lock().unwrap().clone();
        for (kind, id) in marks {
            if kind == 1 {
                tabs_store::set_bookmark_group(&conn, gid as i64, id);
            } else if kind == 0 && id > 0 {
                tabs_store::set_account_group(&conn, gid as i64, id);
            }
        }
        MARKS.lock().unwrap().clear();
        ui.set_group_dialog_visible(false);
        refresh_tabs(ui, &conn);
        return;
    }
    let tabs: Vec<TabInfo> = ui.get_tabs().iter().collect();
    let idx = ui.get_group_tab_idx();
    let Some(t) = tabs.get(idx as usize) else { return };
    if t.is_bookmark {
        tabs_store::set_bookmark_group(&conn, gid as i64, t.id as i64);
    } else if !t.is_group && t.id > 0 {
        tabs_store::set_account_group(&conn, gid as i64, t.id as i64);
    }
    ui.set_group_dialog_visible(false);
    refresh_tabs(ui, &conn);
}

// ---------- group_create ----------
/// Создаёт группу с именем из диалога и сразу назначает её вкладке.
pub fn group_create(ui: &MainWindow) {
    let name = ui.get_group_name().to_string();
    let name = name.trim();
    if name.is_empty() {
        return;
    }
    let conn = open_db().unwrap();
    let gid = tabs_store::insert_bookmark_group(&conn, name) as i32;
    group_pick(ui, gid);
}

// ---------- group_close ----------
/// Закрывает диалог группы.
pub fn group_close(ui: &MainWindow) {
    ui.set_group_dialog_visible(false);
}
// ---------- apply_cols ----------
/// Применяет видимость всех колонок таблицы операций (индексы из `helpers`).
pub fn apply_cols(ui: &MainWindow, visible: &[bool]) {
    let v = |i: usize| visible.get(i).copied().unwrap_or(false);
    ui.set_table_col_date(v(crate::helpers::COL_DATE));
    ui.set_table_col_category(v(crate::helpers::COL_CATEGORY));
    ui.set_table_col_contents(v(crate::helpers::COL_CONTENTS));
    ui.set_table_col_address(v(crate::helpers::COL_ADDRESS));
    ui.set_table_col_destination(v(crate::helpers::COL_DESTINATION));
    ui.set_table_col_expense(v(crate::helpers::COL_EXPENSE));
    ui.set_table_col_income(v(crate::helpers::COL_INCOME));
    ui.set_table_col_balance(v(crate::helpers::COL_BALANCE));
    ui.set_table_col_flags(v(crate::helpers::COL_FLAGS));
    ui.set_table_col_notes(v(crate::helpers::COL_NOTES));
    ui.set_table_col_account(v(crate::helpers::COL_ACCOUNT));
    ui.set_table_col_currency(v(crate::helpers::COL_CURRENCY));
    ui.set_table_col_rub(v(crate::helpers::COL_RUB));
    ui.set_table_col_remain_pct(v(crate::helpers::COL_REMAIN_PCT));
}

// ---------- current_cols ----------
/// Текущая видимость всех колонок таблицы операций.
pub fn current_cols(ui: &MainWindow) -> Vec<bool> {
    vec![
        ui.get_table_col_date(),
        ui.get_table_col_category(),
        ui.get_table_col_contents(),
        ui.get_table_col_address(),
        ui.get_table_col_destination(),
        ui.get_table_col_expense(),
        ui.get_table_col_income(),
        ui.get_table_col_balance(),
        ui.get_table_col_flags(),
        ui.get_table_col_notes(),
        ui.get_table_col_account(),
        ui.get_table_col_currency(),
        ui.get_table_col_rub(),
        ui.get_table_col_remain_pct(),
    ]
}

// ---------- close_tab ----------
/// Закрывает вкладку-закладку (скрывает её) и переключается на «Все счета».
pub fn close_tab(ui: &MainWindow, idx: i32) {
    let tabs: Vec<TabInfo> = ui.get_tabs().iter().collect();
    if idx < 0 || (idx as usize) >= tabs.len() {
        return;
    }
    let t = &tabs[idx as usize];
    if t.is_bookmark {
        let conn = open_db().unwrap();
        // «Долги»/«Ссуды» и декларация — служебные закладки: не скрываются
        let bt = BOOKMARK_REPO.btype_of(&conn, t.id as i64);
        if bt != 2 && bt != 3 && bt != 4 {
            let _ = BOOKMARK_REPO.hide(&conn, t.id as i64);
            refresh_tabs(ui, &conn);
        }
    }
    // счета-вкладки закрывать нельзя кроме "Все счета" — просто переключимся
    switch_account_tab(ui, 0);
}

// ---------- add_account_tab ----------
/// Открывает диалог быстрого добавления счёта.
pub fn add_account_tab(ui: &MainWindow) {
    // быстрое добавление счёта через диалог
    ui.set_account_dialog_visible(true);
}

// ---------------------------------------------------------------------------
// Выделение строк
// ---------------------------------------------------------------------------
// ---------- MARKS / TAB_GEOM ----------
/// Помеченные Ctrl+кликом вкладки: (kind, id).
static MARKS: Mutex<Vec<(i64, i64)>> = Mutex::new(Vec::new());
/// Положения вкладок (x, ширина), которые сообщает интерфейс.
static TAB_GEOM: Mutex<Vec<(f32, f32)>> = Mutex::new(Vec::new());

// ---------- LAST_SELECTED ----------
// Индекс выделенной строки: позволяет снять выделение за O(1), не обходя
// всю модель. После перезагрузки таблицы значение может устареть — поэтому
// перед снятием проверяем, что строка действительно выделена.
static LAST_SELECTED: AtomicI32 = AtomicI32::new(-1);

// ---------- select_row ----------
/// Выделяет одну строку таблицы, снимая выделение с остальных.
pub fn select_row(ui: &MainWindow, idx: i32) {
    let ops = ui.get_ops();
    if idx < 0 || (idx as usize) >= ops.row_count() {
        return;
    }
    let prev = LAST_SELECTED.swap(idx, Ordering::Relaxed);
    if prev >= 0
        && prev != idx
        && (prev as usize) < ops.row_count()
        && let Some(mut r) = ops.row_data(prev as usize)
        && r.is_selected {
            r.is_selected = false;
            ops.set_row_data(prev as usize, r);
        }
    if let Some(mut row) = ops.row_data(idx as usize)
        && !row.is_selected {
            row.is_selected = true;
            ops.set_row_data(idx as usize, row);
        }
}

// ---------- after_reorder ----------
/// Синхронизирует индекс выделенной строки и `op-selected-row` после
/// перестановки таблицы (например, сортировки).
pub fn after_reorder(ui: &MainWindow) {
    let sel = ui
        .get_ops()
        .iter()
        .position(|r| r.is_selected)
        .map(|i| i as i32)
        .unwrap_or(-1);
    LAST_SELECTED.store(sel, Ordering::Relaxed);
    ui.set_op_selected_row(sel);
}

// ---------- toggle_row ----------
/// Ставит/снимает галочку-флажок строки таблицы.
pub fn toggle_row(ui: &MainWindow, idx: i32, checked: bool) {
    let ops = ui.get_ops();
    if idx < 0 || (idx as usize) >= ops.row_count() {
        return;
    }
    if let Some(mut row) = ops.row_data(idx as usize) {
        row.is_checked = checked;
        ops.set_row_data(idx as usize, row);
    }
}

// ---------- toggle_expand ----------
/// Раскрывает/сворачивает группу детализации и перезагружает таблицу.
pub fn toggle_expand(ui: &MainWindow, idx: i32) {
    let ops = ui.get_ops();
    if idx < 0 || (idx as usize) >= ops.row_count() {
        return;
    }
    let Some(row) = ops.row_data(idx as usize) else { return };
    if row.detail_role != 1 {
        return;
    }
    crate::ops::toggle_group_expanded(row.group_id as i64);
    let conn = open_db().unwrap();
    load_ops(ui, &conn);
}

#[cfg(test)]
mod tests {
    use super::move_tab_key;

    #[test]
    fn reorder_moves_tab_forward_and_back() {
        let cur = vec![(0, 1), (1, 2), (1, 3)];
        // перенос первой вкладки в конец
        assert_eq!(move_tab_key(&cur, (0, 1), 2), vec![(1, 2), (1, 3), (0, 1)]);
        // перенос последней вкладки в начало
        assert_eq!(move_tab_key(&cur, (1, 3), 0), vec![(1, 3), (0, 1), (1, 2)]);
        // перенос в середину
        assert_eq!(move_tab_key(&cur, (0, 1), 1), vec![(1, 2), (0, 1), (1, 3)]);
        // без изменений (вкладка остаётся на своём месте)
        assert_eq!(move_tab_key(&cur, (1, 2), 1), cur);
        // индекс за границей — вставка в конец
        assert_eq!(move_tab_key(&cur, (0, 1), 99), vec![(1, 2), (1, 3), (0, 1)]);
    }
}

