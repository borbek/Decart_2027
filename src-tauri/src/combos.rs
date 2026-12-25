//! Декарт 2026 — загрузка списков для комбобоксов.
//!
//! Читает справочники (счета, категории, назначения, адресаты, валюты, метки,
//! родительские категории) и заполняет модели окна. SQL — в [`crate::store::refs`].

use crate::ui_model::ListModel;
use rusqlite::Connection;
use crate::{ MainWindow, ComboItem, FlagItem };
use crate::helpers::to_ss;
use crate::store::refs as refs_store;

fn pairs_to_items(rows: Vec<(i64, String)>) -> Vec<ComboItem> {
    rows.into_iter()
        .map(|(id, text)| ComboItem { id: id as i32, text: to_ss(&text) })
        .collect()
}

// ---------- load_combos ----------
/// Загружает все справочные списки для комбобоксов диалогов.
pub fn load_combos(ui: &MainWindow, conn: &Connection) {
    let accounts = pairs_to_items(refs_store::accounts_combo(conn));
    ui.set_accounts(ListModel::from(accounts));

    // Автокатегории (начисление % / возвраты) не показываем в ручном выборе.
    let categories = pairs_to_items(refs_store::categories_combo(conn));
    ui.set_categories(ListModel::from(categories));

    let destinations = pairs_to_items(refs_store::destinations_combo(conn));
    ui.set_destinations(ListModel::from(destinations));

    let addresses = pairs_to_items(refs_store::addresses_combo(conn));
    ui.set_addresses(ListModel::from(addresses));

    // национальная валюта показывается первой
    let currencies = pairs_to_items(refs_store::currencies_combo(conn));
    ui.set_currencies(ListModel::from(currencies));

    let flags = pairs_to_items(refs_store::flags_combo(conn));
    ui.set_flags(ListModel::from(flags.to_vec()));

    let flag_items: Vec<FlagItem> = refs_store::flag_items(conn)
        .into_iter()
        .map(|(id, name, icon, color)| FlagItem {
            id: id as i32,
            name: to_ss(&name),
            icon,
            color,
        })
        .collect();
    ui.set_flag_items(ListModel::from(flag_items));

    // только корневые категории (parent_id = 0)
    let parents = pairs_to_items(refs_store::parent_categories_combo(conn));
    ui.set_parents(ListModel::from(parents));
}
