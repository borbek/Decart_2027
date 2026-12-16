//! Декарт 2026 — справочники: категории, валюты, курсы, закладки.
//!
//! Диалог справочников главного окна: загрузка списков, выбор, сохранение и
//! удаление записей. Отдельный блок — валюты с курсами ЦБ; ref-list
//! переиспользуется для диалога закладок.

use rusqlite::{params, Connection};
use slint::{ SharedString, ModelRc, Model };
use crate::{ MainWindow, ComboItem, RefDraft, RateDraft, RefRow };
use crate::db::{ open_db, ExecLogger };
use crate::helpers::{ format_amount, national_currency_id, parse_f64, to_ss, today_rus };
use crate::menus::{ info_dialog };
use crate::ops::{ refresh_after_change };
use crate::store::{ BookmarkRepo, Repository };
use crate::tabs::{ refresh_tabs };

/// Репозиторий закладок.
const BOOKMARK_REPO: BookmarkRepo = BookmarkRepo;

// ---------- refresh_refs ----------
/// Перечитывает список справочника, выбранного в `ref_kind`, и его родителей.
pub fn refresh_refs(ui: &MainWindow, conn: &Connection) {
    let kind = ui.get_ref_kind();
    let (list, parents) = match kind.as_str() {
        "category" => {
            let rows: Vec<RefRow> = conn
                .prepare("SELECT id, name, parent_id, direction FROM categories ORDER BY direction, name")
                .unwrap()
                .query_map([], |r| {
                    let parent: i64 = r.get(2)?;
                    let pname = if parent > 0 {
                        conn.query_row("SELECT name FROM categories WHERE id = ?1", params![parent], |x| x.get::<_, String>(0)).unwrap_or_default()
                    } else { String::new() };
                    Ok(RefRow {
                        id: r.get(0)?,
                        name: to_ss(&r.get::<_, String>(1)?),
                        parent: to_ss(&pname),
                        direction: r.get(3)?,
                    })
                })
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap_or_default();
            let p: Vec<ComboItem> = conn
                .prepare("SELECT id, name FROM categories WHERE parent_id = 0 AND direction <> 2 ORDER BY name")
                .unwrap()
                .query_map([], |r| Ok(ComboItem { id: r.get(0)?, text: to_ss(&r.get::<_, String>(1)?) }))
                .unwrap()
                .collect::<Result<_, _>>()
                .unwrap_or_default();
            (rows, p)
        }
        "destination" => (load_simple_ref(conn, "destinations"), Vec::new()),
        "address" => (load_simple_ref(conn, "addresses"), Vec::new()),
        "flag" => (load_simple_ref(conn, "flags"), Vec::new()),
        _ => (Vec::new(), Vec::new()),
    };
    ui.set_ref_list(ModelRc::new(slint::VecModel::from(list)));
    ui.set_ref_parents(ModelRc::new(slint::VecModel::from(parents)));
}

// ---------- load_simple_ref ----------
/// Читает простой (плоский) справочник по имени таблицы.
pub fn load_simple_ref(conn: &Connection, table: &str) -> Vec<RefRow> {
    let sql = format!("SELECT id, name FROM {} ORDER BY name", table);
    conn.prepare(&sql)
        .unwrap()
        .query_map([], |r| Ok(RefRow { id: r.get(0)?, name: to_ss(&r.get::<_, String>(1)?), parent: SharedString::default(), direction: 0 }))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default()
}

// ---------- ref_select ----------
/// Выбор строки справочника: запоминает индекс и заполняет черновик.
pub fn ref_select(ui: &MainWindow, idx: i32) {
    ui.set_ref_selected_idx(idx);
    if idx >= 0
        && let Some(row) = ui.get_ref_list().row_data(idx as usize) {
            let d = RefDraft {
                id: row.id,
                name: row.name,
                direction: row.direction,
                ..RefDraft::default()
            };
            ui.set_ref_draft(d);
        }
}

// ---------- ref_action ----------
/// Обрабатывает действия диалога справочника («add», «delete»).
pub fn ref_action(ui: &MainWindow, action: String) {
    match action.as_str() {
        "add" => {
            ui.set_ref_draft(RefDraft::default());
        }
        "delete" => {
            let idx = ui.get_ref_selected_idx();
            if idx >= 0
                && let Some(row) = ui.get_ref_list().row_data(idx as usize) {
                    let conn = open_db().unwrap();
                    delete_ref(ui, &conn, ui.get_ref_kind().to_string(), row.id as i64);
                }
        }
        _ => {}
    }
}

// ---------- ref_save ----------
/// Сохраняет черновик справочника одной транзакцией и обновляет UI.
pub fn ref_save(ui: &MainWindow) {
    let conn = open_db().unwrap();
    let kind = ui.get_ref_kind().to_string();
    let d = ui.get_ref_draft();
    let id = d.id as i64;
    // Одна транзакция на сохранение: иначе при сбое половина правок
    // (например, снятие признака «национальная») осталась бы в БД.
    let tx = match conn.unchecked_transaction() {
        Ok(t) => t,
        Err(e) => {
            info_dialog(ui, "Справочник", &format!("Не удалось начать сохранение: {}", e));
            return;
        }
    };
    let res: rusqlite::Result<()> = match kind.as_str() {
        "category" => {
            let parent = d.parent_id as i64;
            if id == 0 {
                tx.execute(
                    "INSERT INTO categories (name, parent_id, direction) VALUES (?1,?2,?3)",
                    params![d.name.to_string(), parent, d.direction as i64],
                ).map(|_| ())
            } else {
                tx.execute(
                    "UPDATE categories SET name=?1, parent_id=?2, direction=?3 WHERE id=?4",
                    params![d.name.to_string(), parent, d.direction as i64, id],
                ).map(|_| ())
            }
        }
        "destination" => save_simple_ref(&tx, "destinations", &d, id),
        "address" => save_simple_ref(&tx, "addresses", &d, id),
        "flag" => save_simple_ref(&tx, "flags", &d, id),
        _ => Ok(()),
    };
    match res.and_then(|()| tx.commit()) {
        Ok(()) => {
            ui.set_ref_dialog_visible(false);
            refresh_after_change(ui);
        }
        Err(e) => {
            info_dialog(ui, "Справочник", &format!("Не удалось сохранить: {}", e));
        }
    }
}

// ---------- save_simple_ref ----------
/// INSERT либо UPDATE простого справочника в переданной транзакции.
fn save_simple_ref(tx: &rusqlite::Transaction<'_>, table: &str, d: &RefDraft, id: i64) -> rusqlite::Result<()> {
    if id == 0 {
        let sql = format!("INSERT INTO {} (name) VALUES (?1)", table);
        tx.execute(&sql, params![d.name.to_string()]).map(|_| ())
    } else {
        let sql = format!("UPDATE {} SET name=?1 WHERE id=?2", table);
        tx.execute(&sql, params![d.name.to_string(), id]).map(|_| ())
    }
}

// ---------- delete_ref ----------
/// Удаляет запись справочника по id; выбор таблицы — по `kind`.
pub fn delete_ref(ui: &MainWindow, conn: &Connection, kind: String, id: i64) {
    let table = match kind.as_str() {
        "category" => "categories",
        "destination" => "destinations",
        "address" => "addresses",
        "flag" => "flags",
        _ => return,
    };
    let sql = format!("DELETE FROM {} WHERE id = ?1", table);
    if let Err(e) = conn.execute_logged(&sql, params![id]) {
        info_dialog(ui, "Справочник", &format!("Не удалось удалить запись: {}", e));
    }
}

// ---------------------------------------------------------------------------
// Валюты и курсы
// ---------------------------------------------------------------------------
// ---------- refresh_currencies ----------
/// Перечитывает список валют и курсы выбранной валюты.
pub fn refresh_currencies(ui: &MainWindow, conn: &Connection) {
    let cur: Vec<ComboItem> = conn
        .prepare("SELECT id, name FROM currencies ORDER BY is_national DESC, name")
        .unwrap()
        .query_map([], |r| Ok(ComboItem { id: r.get(0)?, text: to_ss(&r.get::<_, String>(1)?) }))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    ui.set_currencies(ModelRc::new(slint::VecModel::from(cur)));

    let rates: Vec<RateDraft> = {
        let mut rows = Vec::new();
        if let Ok(mut stmt) = conn.prepare_cached("SELECT id, date, amount FROM rates WHERE currency_id = ?1 ORDER BY date DESC")
            && let Ok(iter) = stmt.query_map(params![ui.get_cur_selected() as i64], |r| {
                Ok(RateDraft {
                    id: r.get(0)?,
                    date: to_ss(&r.get::<_, String>(1)?),
                    national: to_ss(&format_amount(conn, r.get::<_, f64>(2)?, national_currency_id(conn))),
                    foreign: SharedString::default(),
                })
            }) {
                for x in iter.flatten() {
                    rows.push(x);
                }
            }
        rows
    };
    ui.set_rates(ModelRc::new(slint::VecModel::from(rates)));
    ui.set_rate_draft(RateDraft::default());
}

// ---------- cur_select ----------
/// Загружает поля выбранной валюты и её курсы в UI.
pub fn cur_select(ui: &MainWindow, idx: i32) {
    ui.set_cur_selected(idx);
    if idx >= 0
        && let Some(item) = ui.get_currencies().row_data(idx as usize) {
            let conn = open_db().unwrap();
            let (name, iso, digits, nat): (String, i64, i64, i64) = conn.query_row(
                "SELECT name, iso, digits, is_national FROM currencies WHERE id = ?1",
                params![item.id as i64],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            ).unwrap_or_default();
            ui.set_cur_name(to_ss(&name));
            ui.set_cur_iso(iso as i32);
            ui.set_cur_digits(digits as i32);
            ui.set_cur_national(nat == 1);
            refresh_currencies(ui, &conn);
        }
}

// ---------- cur_action ----------
/// Добавляет/сохраняет/удаляет валюту; смена «национальной» — атомарно.
pub fn cur_action(ui: &MainWindow, action: String) {
    let conn = open_db().unwrap();
    let d_name = ui.get_cur_name().to_string();
    let iso = ui.get_cur_iso() as i64;
    let digits = ui.get_cur_digits() as i64;
    let nat = ui.get_cur_national() as i64;
    let sel_id = ui.get_currencies().row_data(ui.get_cur_selected() as usize).map(|x| x.id as i64).unwrap_or(0);

    // Добавление/сохранение меняет две записи (саму валюту и прошлую
    // «национальную») — это одна операция и должна быть атомарной.
    let tx = match conn.unchecked_transaction() {
        Ok(t) => t,
        Err(e) => {
            info_dialog(ui, "Валюты", &format!("Не удалось начать сохранение: {}", e));
            return;
        }
    };
    let res: rusqlite::Result<()> = (|| {
        match action.as_str() {
            "add" if !d_name.is_empty() => {
                tx.execute(
                    "INSERT INTO currencies (name, iso, digits, is_national) VALUES (?1,?2,?3,?4)",
                    params![d_name, iso, digits, nat],
                )?;
                if nat == 1 {
                    tx.execute(
                        "UPDATE currencies SET is_national = 0 WHERE is_national = 1 AND id <> (SELECT MAX(id) FROM currencies)",
                        [],
                    )?;
                }
            }
            "save" if sel_id > 0 => {
                tx.execute(
                    "UPDATE currencies SET name=?1, iso=?2, digits=?3, is_national=?4 WHERE id=?5",
                    params![d_name, iso, digits, nat, sel_id],
                )?;
                if nat == 1 {
                    tx.execute(
                        "UPDATE currencies SET is_national = 0 WHERE is_national = 1 AND id <> ?1",
                        params![sel_id],
                    )?;
                }
            }
            "delete" if sel_id > 0 => {
                tx.execute("DELETE FROM currencies WHERE id = ?1", params![sel_id])?;
            }
            _ => {}
        }
        Ok(())
    })();
    if let Err(e) = res.and_then(|()| tx.commit()) {
        info_dialog(ui, "Валюты", &format!("Не удалось сохранить: {}", e));
    }
    refresh_currencies(ui, &conn);
}

// ---------- rate_action ----------
/// Добавляет или удаляет курс выбранной валюты.
pub fn rate_action(ui: &MainWindow, action: String) {
    let conn = open_db().unwrap();
    let cur_id = ui.get_currencies().row_data(ui.get_cur_selected() as usize).map(|x| x.id as i64).unwrap_or(0);
    let d = ui.get_rate_draft();
    let rate_val = parse_f64(d.national.as_ref());
    match action.as_str() {
        "add" => {
            let date = if d.date.to_string().is_empty() { today_rus() } else { d.date.to_string() };
            if cur_id > 0 && rate_val > 0.0 {
                let _ = conn.execute_logged("INSERT INTO rates (date, currency_id, amount) VALUES (?1,?2,?3)",
                    params![date, cur_id, rate_val]);
            }
        }
        "delete" if d.id > 0 => {
            let _ = conn.execute_logged("DELETE FROM rates WHERE id = ?1", params![d.id as i64]);
        }
        _ => {}
    }
    refresh_currencies(ui, &conn);
}

// ---------------------------------------------------------------------------
// Закладки-диалог
// ---------------------------------------------------------------------------
// ---------- refresh_bookmarks ----------
/// Показывает закладки в ref-list (видимость — текстом).
pub fn refresh_bookmarks(ui: &MainWindow, conn: &Connection) {
    let bm: Vec<RefRow> = BOOKMARK_REPO
        .list(conn)
        .unwrap_or_default()
        .into_iter()
        .map(|b| RefRow {
            id: b.id as i32,
            name: to_ss(&b.name),
            parent: if b.visible { "видна".into() } else { "скрыта".into() },
            direction: 0,
        })
        .collect();
    ui.set_ref_list(ModelRc::new(slint::VecModel::from(bm))); // переиспользуем ref-list для отображения
}

// ---------- bookmark_select ----------
/// Запоминает выбранную строку списка закладок.
pub fn bookmark_select(ui: &MainWindow, idx: i32) {
    ui.set_bookmark_selected_idx(idx);
}

// ---------- bookmark_action ----------
/// Удаляет выбранную закладку и обновляет список и табы.
pub fn bookmark_action(ui: &MainWindow, action: String) {
    let conn = open_db().unwrap();
    let idx = ui.get_bookmark_selected_idx();
    if action == "delete" && idx >= 0
        && let Some(row) = ui.get_ref_list().row_data(idx as usize) {
            // «Долги»/«Ссуды» (btype 2/3) не удаляются
            let bt = BOOKMARK_REPO.btype_of(&conn, row.id as i64);
            if bt == 2 || bt == 3 {
                return;
            }
            let _ = BOOKMARK_REPO.delete(&conn, row.id as i64);
            refresh_bookmarks(ui, &conn);
            refresh_tabs(ui, &conn);
        }
}

// ---------- bookmark_save ----------
/// Добавляет закладку из черновика и обновляет список и табы.
pub fn bookmark_save(ui: &MainWindow) {
    let d = ui.get_bookmark_draft();
    if !d.name.to_string().is_empty() {
        let conn = open_db().unwrap();
        let _ = BOOKMARK_REPO.insert_simple(&conn, d.name.to_string().as_str(), d.visible);
        refresh_bookmarks(ui, &conn);
        refresh_tabs(ui, &conn);
    }
    ui.set_bookmark_dialog_visible(false);
}

// ---------------------------------------------------------------------------
// Отчёты
// ---------------------------------------------------------------------------
