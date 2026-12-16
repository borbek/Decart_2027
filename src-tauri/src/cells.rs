//! Декарт 2026 — редактирование ячеек и сортировка таблицы.
//!
//! Коммит инлайн-правок ячеек (дата, справочники, суммы, примечание),
//! целевой коммит справочных значений и сортировка строк по колонкам.

use std::cmp::{ Ordering, Reverse };
use rusqlite::{params, Connection};
use slint::{ SharedString, ModelRc, Model };
use crate::{ MainWindow, OperationRow };
use crate::db::{ open_db, ExecLogger };
use crate::helpers::{ find_id_by_name, parse_date_rus, parse_f64 };
use crate::menus::info_dialog;
use crate::ops::{ refresh_ops, refresh_status };

// ---------- cell_commit ----------
/// Записывает изменённую ячейку строки в БД и обновляет зависимости.
///
/// Колонки, не влияющие на баланс (содержание, примечание, справочники),
/// применяются к строке на месте: таблица не перезапрашивается, прокрутка,
/// выделение и отметки строк сохраняются. Полная перезагрузка остаётся для
/// даты и сумм, а также когда строка может выйти из выборки фильтра или
/// нарушить ручную сортировку.
pub fn cell_commit(ui: &MainWindow, row: i32, col: i32, val: String) {
    let ops = ui.get_ops();
    if row < 0 || (row as usize) >= ops.row_count() {
        return;
    }
    let Some(op) = ops.row_data(row as usize) else { return };
    let id = op.id as i64;
    let conn = open_db().unwrap();
    let v = val.trim().to_string();
    // Новое отображаемое значение колонки, если правку можно применить на месте.
    let shown: Option<SharedString> = match col {
        0 => { // дата
            if !v.is_empty() {
                if parse_date_rus(&v).is_none() {
                    info_dialog(ui, "Дата", &format!("Не удалось разобрать дату «{}». Ожидается ДД.ММ.ГГГГ.", v));
                } else {
                    let _ = conn.execute_logged("UPDATE operations SET date = ?1 WHERE id = ?2", params![v, id]);
                }
            }
            None
        }
        1 => { // категория
            commit_ref(ui, &conn, "categories", "category_id", "Категория", &v, id)
        }
        2 => { // содержание
            let _ = conn.execute_logged("UPDATE operations SET contents = ?1 WHERE id = ?2", params![v, id]);
            Some(SharedString::from(v.clone()))
        }
        3 => { // адресат
            commit_ref(ui, &conn, "addresses", "address_id", "Адресат", &v, id)
        }
        4 => { // назначение
            commit_ref(ui, &conn, "destinations", "destination_id", "Назначение", &v, id)
        }
        5 => { // расход
            let s = parse_f64(&v);
            let _ = conn.execute_logged("UPDATE operations SET sum = ?1, is_income = 0 WHERE id = ?2", params![s, id]);
            None
        }
        6 => { // приход
            let s = parse_f64(&v);
            let _ = conn.execute_logged("UPDATE operations SET sum = ?1, is_income = 1 WHERE id = ?2", params![s, id]);
            None
        }
        9 => { // примечание
            let _ = conn.execute_logged("UPDATE operations SET notes = ?1 WHERE id = ?2", params![v, id]);
            Some(SharedString::from(v.clone()))
        }
        _ => None,
    };
    drop(conn);

    let value = shown.filter(|_| !sorted_manually(ui) && !column_filtered(ui, col));
    if let Some(value) = value {
        let mut updated = op;
        match col {
            1 => updated.category = value,
            2 => updated.contents = value,
            3 => updated.address = value,
            4 => updated.destination = value,
            9 => updated.notes = value,
            _ => {}
        }
        ui.get_ops().set_row_data(row as usize, updated);
        return;
    }
    refresh_ops(ui);
}

// ---------- sorted_manually ----------
/// Таблица отсортирована по колонке вручную: правка значения изменит порядок,
/// поэтому строку нельзя обновлять на месте.
fn sorted_manually(ui: &MainWindow) -> bool {
    ui.get_sort_arrows().iter().any(|a| !a.is_empty())
}

// ---------- column_filtered ----------
/// Активен ли фильтр по колонке: изменённое значение может вывести строку
/// из выборки, поэтому таблицу нужно перестроить.
fn column_filtered(ui: &MainWindow, col: i32) -> bool {
    let d = ui.get_filter_draft();
    match col {
        1 => d.category_id != 0 || ui.get_filter_category_ids().row_count() > 0,
        2 => !d.contents.trim().is_empty(),
        3 => d.address_id != 0,
        4 => d.destination_id != 0,
        _ => false,
    }
}

// ---------- commit_ref ----------
// Значение колонки-справочника приходит текстом. Если имя не найдено, ссылку
// не обнуляем: иначе операция молча теряет категорию/адресата/назначение.
// Возвращает новое отображаемое значение, если запись прошла.
fn commit_ref(ui: &MainWindow, conn: &Connection, table: &str, field: &str, label: &str, name: &str, op_id: i64) -> Option<SharedString> {
    if name.is_empty() {
        let sql = format!("UPDATE operations SET {} = 0 WHERE id = ?1", field);
        let _ = conn.execute_logged(&sql, params![op_id]);
        return Some(SharedString::default());
    }
    match find_id_by_name(conn, table, name) {
        Some(ref_id) => {
            let sql = format!("UPDATE operations SET {} = ?1 WHERE id = ?2", field);
            let _ = conn.execute_logged(&sql, params![ref_id, op_id]);
            Some(SharedString::from(name))
        }
        None => {
            info_dialog(ui, label, &format!("Значение «{}» отсутствует в справочнике. Запись не изменена.", name));
            None
        }
    }
}

// ---------- sort_by_column ----------
/// Сортирует таблицу по колонке, переключая направление, и обновляет стрелки/статус.
pub fn sort_by_column(ui: &MainWindow, col: i32) {
    let cur = ui.get_sort_arrows().row_data(col as usize).map(|s| s.to_string()).unwrap_or_default();
    let asc = cur != "▲";
    let mut arrows: Vec<SharedString> = ui.get_sort_arrows().iter().collect();
    for a in arrows.iter_mut() {
        *a = SharedString::default();
    }
    if col >= 0 && (col as usize) < arrows.len() {
        arrows[col as usize] = if asc { "▲".into() } else { "▼".into() };
    }
    ui.set_sort_arrows(ModelRc::new(slint::VecModel::from(arrows)));

    let conn = open_db().unwrap();
    let mut rows: Vec<OperationRow> = ui.get_ops().iter().collect();
    sort_rows(&mut rows, col, asc);
    ui.set_ops(ModelRc::new(slint::VecModel::from(rows)));
    crate::tabs::after_reorder(ui);
    refresh_status(ui, &conn);
}

// ---------- DateKey ----------
/// Ключ сортировки даты: пустая дата уходит в конец, а между собой
/// пустые значения сравниваются как текст.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum DateKey {
    Date(i32, u32, u32),
    Empty(SharedString),
}

impl DateKey {
    fn new(s: &SharedString) -> Self {
        match parse_date_rus(s.as_ref()) {
            Some(d) => DateKey::Date(d.0, d.1, d.2),
            None => DateKey::Empty(s.clone()),
        }
    }
}

// ---------- NumKey ----------
/// Ключ сортировки сумм: сравнение как у f64, но с полным порядком.
#[derive(PartialEq)]
struct NumKey(f64);

impl Eq for NumKey {}
impl PartialOrd for NumKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for NumKey {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.total_cmp(&other.0)
    }
}

// ---------- sort_rows ----------
/// Сортирует строки по колонке: дата и суммы — с естественным порядком.
/// Ключ считается один раз на строку, а не на каждое сравнение.
pub fn sort_rows(rows: &mut [OperationRow], col: i32, asc: bool) {
    fn keyed<T: Ord, F: Fn(&OperationRow) -> T>(rows: &mut [OperationRow], asc: bool, key: F) {
        if asc {
            rows.sort_by_cached_key(|r| key(r));
        } else {
            rows.sort_by_cached_key(|r| Reverse(key(r)));
        }
    }
    match col {
        0 => keyed(rows, asc, |r| DateKey::new(&r.date)),
        1 => keyed(rows, asc, |r| r.category.clone()),
        2 => keyed(rows, asc, |r| r.contents.clone()),
        3 => keyed(rows, asc, |r| r.address.clone()),
        4 => keyed(rows, asc, |r| r.destination.clone()),
        5 => keyed(rows, asc, |r| NumKey(parse_f64(&r.expense))),
        6 => keyed(rows, asc, |r| NumKey(parse_f64(&r.income))),
        7 => keyed(rows, asc, |r| NumKey(parse_f64(&r.balance))),
        8 => keyed(rows, asc, |r| r.flags.clone()),
        9 => keyed(rows, asc, |r| r.notes.clone()),
        10 => keyed(rows, asc, |r| r.account.clone()),
        11 => keyed(rows, asc, |r| r.currency.clone()),
        12 => keyed(rows, asc, |r| NumKey(parse_f64(&r.rub))),
        _ => keyed(rows, asc, |r| r.id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(date: &str, expense: &str) -> OperationRow {
        OperationRow { date: date.into(), expense: expense.into(), ..Default::default() }
    }

    fn texts(rows: &[OperationRow], f: fn(&OperationRow) -> SharedString) -> Vec<String> {
        rows.iter().map(|r| f(r).to_string()).collect()
    }

    #[test]
    fn sort_by_date_keeps_empty_last_ascending() {
        let mut rows = vec![row("01.02.2020", ""), row("", ""), row("05.01.2019", "")];
        sort_rows(&mut rows, 0, true);
        assert_eq!(texts(&rows, |r| r.date.clone()), vec!["05.01.2019", "01.02.2020", ""]);
    }

    #[test]
    fn sort_by_expense_is_numeric() {
        let mut rows = vec![row("", "9"), row("", "100"), row("", "20")];
        sort_rows(&mut rows, 5, true);
        assert_eq!(texts(&rows, |r| r.expense.clone()), vec!["9", "20", "100"]);
        sort_rows(&mut rows, 5, false);
        assert_eq!(texts(&rows, |r| r.expense.clone()), vec!["100", "20", "9"]);
    }
}

