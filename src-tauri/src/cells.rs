//! Декарт 2026 — редактирование ячеек и сортировка таблицы.
//!
//! Коммит инлайн-правок ячеек (дата, справочники, суммы, примечание),
//! целевой коммит справочных значений и сортировка строк по колонкам.

use crate::ui_model::ListModel;
use std::cmp::{ Ordering, Reverse };
use rusqlite::{params, Connection};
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
    let category: String = conn
        .query_row(
            "SELECT c.name FROM operations o LEFT JOIN categories c ON c.id = o.category_id WHERE o.id = ?1",
            params![id],
            |r| r.get::<_, Option<String>>(0),
        )
        .ok()
        .flatten()
        .unwrap_or_default();

    // Новое отображаемое значение колонки, если правку можно применить на месте.
    let shown: Option<String> = match col {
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
            commit_category(ui, &conn, &v, id)
        }
        2 => { // содержание
            let _ = conn.execute_logged("UPDATE operations SET contents = ?1 WHERE id = ?2", params![v, id]);
            Some(String::from(v.clone()))
        }
        3 => { // адресат
            commit_address(ui, &conn, &v, id, &category)
        }
        4 => { // назначение
            commit_ref(ui, &conn, "destinations", "destination_id", "Назначение", &v, id)
        }
        5 => { // расход
            if !category_allows_expense(&category) {
                info_dialog(ui, "Сумма", "Для этой категории редактируется только «Приход».");
                None
            } else if v.is_empty() {
                // Пустой ввод не должен обнулять сумму/переключать знак (иначе «затирается» вторая сторона).
                None
            } else {
                let s = parse_f64(&v);
                let _ = conn.execute_logged("UPDATE operations SET sum = ?1, is_income = 0 WHERE id = ?2", params![s, id]);
                None
            }
        }
        6 => { // приход
            if !category_allows_income(&category) {
                info_dialog(ui, "Сумма", "Для этой категории редактируется только «Расход».");
                None
            } else if v.is_empty() {
                // Пустой ввод не должен обнулять сумму/переключать знак (иначе «затирается» вторая сторона).
                None
            } else {
                let s = parse_f64(&v);
                let _ = conn.execute_logged("UPDATE operations SET sum = ?1, is_income = 1 WHERE id = ?2", params![s, id]);
                None
            }
        }
        9 => { // примечание
            let _ = conn.execute_logged("UPDATE operations SET notes = ?1 WHERE id = ?2", params![v, id]);
            Some(String::from(v.clone()))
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

fn category_allows_expense(cat: &str) -> bool {
    !matches!(cat, "Долг" | "Приход" | "Возврат ссуды")
}
fn category_allows_income(cat: &str) -> bool {
    !matches!(cat, "Перевод со счета" | "Ссуда" | "Расход" | "Возврат долга")
}

fn commit_category(ui: &MainWindow, conn: &Connection, name: &str, op_id: i64) -> Option<String> {
    if name.is_empty() {
        let _ = conn.execute_logged("UPDATE operations SET category_id = 0 WHERE id = ?1", params![op_id]);
        return Some(String::default());
    }
    // Запрещаем ручной выбор автокатегорий.
    if name.starts_with("Начисление %") || matches!(name, "Возврат долга" | "Возврат ссуды" | "Приход со счета") {
        info_dialog(ui, "Категория", "Эта категория назначается автоматически.");
        return None;
    }
    match find_id_by_name(conn, "categories", name) {
        Some(ref_id) => {
            // Для существующего перевода меняем категорию на обеих сторонах пары.
            let (pair_id, to_account_id): (i64, i64) = conn
                .query_row("SELECT pair_id, to_account_id FROM operations WHERE id = ?1", params![op_id], |r| Ok((r.get(0)?, r.get(1)?)))
                .unwrap_or((0, 0));
            if to_account_id > 0 && pair_id > 0 {
                if name == "Перевод со счета" {
                    let dst_cat: i64 = conn
                        .query_row("SELECT id FROM categories WHERE name = 'Приход со счета' LIMIT 1", [], |r| r.get(0))
                        .unwrap_or(ref_id);
                    let _ = conn.execute_logged("UPDATE operations SET category_id = ?1 WHERE id = ?2", params![ref_id, op_id]);
                    let _ = conn.execute_logged("UPDATE operations SET category_id = ?1 WHERE id = ?2", params![dst_cat, pair_id]);
                } else {
                    let _ = conn.execute_logged("UPDATE operations SET category_id = ?1 WHERE id IN (?2, ?3)", params![ref_id, op_id, pair_id]);
                }
            } else {
                let _ = conn.execute_logged("UPDATE operations SET category_id = ?1 WHERE id = ?2", params![ref_id, op_id]);
            }
            // Выбор «Перевод со счета» создаёт парную приходную операцию.
            // Если адресат уже заполнен счётом, берём именно его.
            if name == "Перевод со счета" && pair_id == 0 {
                let mut to = to_account_id;
                if to == 0 {
                    to = account_from_address(conn, op_id);
                }
                if let Err(msg) = ensure_transfer_pair_for_op(conn, op_id, to) {
                    info_dialog(ui, "Перевод", &msg);
                    return None;
                }
                return None; // таблицу нужно обновить целиком
            }
            Some(String::from(name))
        }
        None => {
            info_dialog(ui, "Категория", &format!("Значение «{}» отсутствует в справочнике. Запись не изменена.", name));
            None
        }
    }
}

/// Счёт из текущего адресата операции, если он есть в справочнике счетов.
fn account_from_address(conn: &Connection, op_id: i64) -> i64 {
    let name: String = conn
        .query_row(
            "SELECT ad.name FROM operations o LEFT JOIN addresses ad ON ad.id = o.address_id WHERE o.id = ?1",
            params![op_id],
            |r| r.get::<_, Option<String>>(0),
        )
        .ok()
        .flatten()
        .unwrap_or_default();
    if name.is_empty() { 0 } else { find_id_by_name(conn, "accounts", &name).unwrap_or(0) }
}

/// Добавляет парную приходную операцию перевода. `to_hint` — выбранный счёт-адресат.
fn ensure_transfer_pair_for_op(conn: &Connection, op_id: i64, to_hint: i64) -> Result<(), String> {
    let row: (i64, String, i64, i64, i64, String, String, f64, i64) = conn
        .query_row(
            "SELECT id, date, account_id, currency_id, category_id, contents, notes, sum, is_income FROM operations WHERE id = ?1",
            params![op_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?, r.get(7)?, r.get::<_, i64>(8)?)),
        )
        .map_err(|_| "Операция не найдена.".to_string())?;
    let (id, date, account_id, currency_id, category_id, contents, notes, sum, _is_income) = row;
    let existing_to: i64 = conn
        .query_row("SELECT to_account_id FROM operations WHERE id = ?1", params![id], |r| r.get(0))
        .unwrap_or(0);
    let to = if to_hint > 0 {
        to_hint
    } else if existing_to > 0 {
        existing_to
    } else {
        conn.query_row("SELECT id FROM accounts WHERE id <> ?1 ORDER BY id LIMIT 1", params![account_id], |r| r.get(0))
            .map_err(|_| "Нет второго счёта для перевода. Создайте ещё один счёт.".to_string())?
    };
    if to == account_id {
        return Err("Счёт-источник и счёт-получатель не должны совпадать.".into());
    }
    // Исходная операция становится расходом (отправитель).
    let _ = conn.execute_logged("UPDATE operations SET is_income = 0, to_account_id = ?1, pair_id = 0 WHERE id = ?2", params![to, id]);
    // Парная операция — приход на счёт-получатель с категорией «Приход со счета».
    let dst_cat: i64 = conn
        .query_row(
            "SELECT id FROM categories WHERE name = 'Приход со счета' LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap_or(category_id);
    let _ = conn.execute_logged(
        "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income, is_confirmed, periodicity, interval, group_id, to_account_id, pair_id, op_type)          VALUES (?1,?2,?3,0,0,?4,?5,?6,?7,1,1,'',0,0,?8,?9,0)",
        params![date, to, dst_cat, contents, notes, sum, currency_id, account_id, id],
    );
    let dst_id = conn.last_insert_rowid();
    let _ = conn.execute_logged("UPDATE operations SET pair_id = ?1 WHERE id = ?2", params![dst_id, id]);
    Ok(())
}

fn commit_address(ui: &MainWindow, conn: &Connection, name: &str, op_id: i64, category: &str) -> Option<String> {
    if name.is_empty() {
        if category == "Перевод со счета" {
            info_dialog(ui, "Адресат", "Для перевода выберите счёт-адресат.");
            return None;
        }
        let _ = conn.execute_logged("UPDATE operations SET address_id = 0 WHERE id = ?1", params![op_id]);
        return Some(String::default());
    }
    if category == "Перевод со счета" {
        // Адресат перевода — счёт. Обновляем получателя и парную операцию.
        let to_id = match find_id_by_name(conn, "accounts", name) {
            Some(id) => id,
            None => {
                info_dialog(ui, "Адресат", &format!("Счёт «{}» не найден. Для перевода выберите счёт.", name));
                return None;
            }
        };
        let (account_id, pair_id): (i64, i64) = conn
            .query_row("SELECT account_id, pair_id FROM operations WHERE id = ?1", params![op_id], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap_or((0, 0));
        if to_id == account_id {
            info_dialog(ui, "Перевод", "Счёт-источник и счёт-получатель не должны совпадать.");
            return None;
        }
        let _ = conn.execute_logged("UPDATE operations SET to_account_id = ?1 WHERE id = ?2", params![to_id, op_id]);
        if pair_id == 0 {
            // Адресат выбран раньше категории — создаём пару с этим счётом.
            if let Err(msg) = ensure_transfer_pair_for_op(conn, op_id, to_id) {
                info_dialog(ui, "Перевод", &msg);
                return None;
            }
            return None; // появилась новая строка — обновляем таблицу целиком
        }
        let _ = conn.execute_logged("UPDATE operations SET account_id = ?1, to_account_id = ?2 WHERE id = ?3", params![to_id, account_id, pair_id]);
        // Не пишем address_id для перевода; отображаемое имя вернём как есть.
        return Some(String::from(name));
    }
    commit_ref(ui, conn, "addresses", "address_id", "Адресат", name, op_id)
}

// ---------- commit_ref ----------
// Значение колонки-справочника приходит текстом. Если имя не найдено, ссылку
// не обнуляем: иначе операция молча теряет категорию/адресата/назначение.
// Возвращает новое отображаемое значение, если запись прошла.
fn commit_ref(ui: &MainWindow, conn: &Connection, table: &str, field: &str, label: &str, name: &str, op_id: i64) -> Option<String> {
    if name.is_empty() {
        let sql = format!("UPDATE operations SET {} = 0 WHERE id = ?1", field);
        let _ = conn.execute_logged(&sql, params![op_id]);
        return Some(String::default());
    }
    match find_id_by_name(conn, table, name) {
        Some(ref_id) => {
            let sql = format!("UPDATE operations SET {} = ?1 WHERE id = ?2", field);
            let _ = conn.execute_logged(&sql, params![ref_id, op_id]);
            Some(String::from(name))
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
    let mut arrows: Vec<String> = ui.get_sort_arrows().iter().collect();
    for a in arrows.iter_mut() {
        *a = String::default();
    }
    if col >= 0 && (col as usize) < arrows.len() {
        arrows[col as usize] = if asc { "▲".into() } else { "▼".into() };
    }
    ui.set_sort_arrows(ListModel::from(arrows));

    let conn = open_db().unwrap();
    let mut rows: Vec<OperationRow> = ui.get_ops().iter().collect();
    sort_rows(&mut rows, col, asc);
    ui.set_ops(ListModel::from(rows));
    crate::tabs::after_reorder(ui);
    refresh_status(ui, &conn);
}

// ---------- DateKey ----------
/// Ключ сортировки даты: пустая дата уходит в конец, а между собой
/// пустые значения сравниваются как текст.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum DateKey {
    Date(i32, u32, u32),
    Empty(String),
}

impl DateKey {
    fn new(s: &String) -> Self {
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
        7 => keyed(rows, asc, |r| NumKey(parse_f64(if r.remain.is_empty() { &r.balance } else { &r.remain }))),
        8 => keyed(rows, asc, |r| r.flags.clone()),
        9 => keyed(rows, asc, |r| r.notes.clone()),
        10 => keyed(rows, asc, |r| r.account.clone()),
        11 => keyed(rows, asc, |r| r.currency.clone()),
        12 => keyed(rows, asc, |r| NumKey(parse_f64(&r.rub))),
        13 => keyed(rows, asc, |r| NumKey(parse_f64(&r.remain_pct))),
        _ => keyed(rows, asc, |r| r.id),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(date: &str, expense: &str) -> OperationRow {
        OperationRow { date: date.into(), expense: expense.into(), ..Default::default() }
    }

    fn texts(rows: &[OperationRow], f: fn(&OperationRow) -> String) -> Vec<String> {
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

