//! Декарт 2026 — загрузка списков для комбобоксов.
//!
//! Читает справочники (счета, категории, назначения, адресаты, валюты, метки,
//! родительские категории) и заполняет модели окна.

use crate::ui_model::ListModel;
use rusqlite::Connection;
use crate::{ MainWindow, ComboItem, FlagItem };
use crate::helpers::{ to_ss };

// ---------- load_combos ----------
/// Загружает все справочные списки для комбобоксов диалогов.
pub fn load_combos(ui: &MainWindow, conn: &Connection) {
    let accounts: Vec<ComboItem> = conn
        .prepare("SELECT id, name FROM accounts ORDER BY name")
        .unwrap()
        .query_map([], |r| {
            Ok(ComboItem { id: r.get(0)?, text: to_ss(&r.get::<_, String>(1)?) })
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    ui.set_accounts(ListModel::from(accounts));

    // Автокатегории (начисление % / возвраты) не показываем в ручном выборе.
    let categories: Vec<ComboItem> = conn
        .prepare(
            "SELECT id, name FROM categories \
             WHERE name NOT LIKE 'Начисление %' \
               AND name NOT IN ('Возврат долга', 'Возврат ссуды', 'Приход со счета') \
             ORDER BY direction, name",
        )
        .unwrap()
        .query_map([], |r| {
            Ok(ComboItem { id: r.get(0)?, text: to_ss(&r.get::<_, String>(1)?) })
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    ui.set_categories(ListModel::from(categories));

    let destinations: Vec<ComboItem> = conn
        .prepare("SELECT id, name FROM destinations ORDER BY name")
        .unwrap()
        .query_map([], |r| {
            Ok(ComboItem { id: r.get(0)?, text: to_ss(&r.get::<_, String>(1)?) })
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    ui.set_destinations(ListModel::from(destinations));

    let addresses: Vec<ComboItem> = conn
        .prepare("SELECT id, name FROM addresses ORDER BY name")
        .unwrap()
        .query_map([], |r| {
            Ok(ComboItem { id: r.get(0)?, text: to_ss(&r.get::<_, String>(1)?) })
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    ui.set_addresses(ListModel::from(addresses));

    // национальная валюта показывается первой
    let currencies: Vec<ComboItem> = conn
        .prepare("SELECT id, name FROM currencies ORDER BY is_national DESC, name")
        .unwrap()
        .query_map([], |r| {
            Ok(ComboItem { id: r.get(0)?, text: to_ss(&r.get::<_, String>(1)?) })
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    ui.set_currencies(ListModel::from(currencies));

    let flags: Vec<ComboItem> = conn
        .prepare("SELECT id, name FROM flags ORDER BY name")
        .unwrap()
        .query_map([], |r| {
            Ok(ComboItem { id: r.get(0)?, text: to_ss(&r.get::<_, String>(1)?) })
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    ui.set_flags(ListModel::from(flags.to_vec()));

    let flag_items: Vec<FlagItem> = conn
        .prepare("SELECT id, name, icon, color FROM flags ORDER BY name")
        .unwrap()
        .query_map([], |r| {
            Ok(FlagItem { id: r.get(0)?, name: to_ss(&r.get::<_, String>(1)?), icon: r.get(2)?, color: r.get(3)? })
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    ui.set_flag_items(ListModel::from(flag_items));

    // только корневые категории (parent_id = 0)
    let parents: Vec<ComboItem> = conn
        .prepare("SELECT id, name FROM categories WHERE parent_id = 0 AND direction <> 2 ORDER BY name")
        .unwrap()
        .query_map([], |r| {
            Ok(ComboItem { id: r.get(0)?, text: to_ss(&r.get::<_, String>(1)?) })
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    ui.set_parents(ListModel::from(parents));
}
