//! Декарт 2026 — настройки: диалог справочников.
//!
//! Каждый раздел диалога живёт в своём файле, чтобы его можно было читать
//! целиком: разделы, счета, категории, назначения, адресаты, закладки,
//! валюты (с курсами) и метки. Здесь — общая часть: снимки таблиц для
//! «Отменить» (обобщённый [`Snapshot`]), snapshot_settings, settings_cancel.

mod accounts;
mod addresses;
mod bookmarks;
mod categories;
mod currencies;
mod destinations;
mod flags;
mod sections;

pub use accounts::*;
pub use addresses::*;
pub use bookmarks::*;
pub use categories::*;
pub use currencies::*;
pub use destinations::*;
pub use flags::*;
pub use sections::*;

use rusqlite::Connection;
use crate::MainWindow;
use crate::db::open_db;
use crate::store::{
    AccountRepo, AddressRepo, BookmarkRepo, CategoryRepo, CurrencyRepo, DestinationRepo, FlagRepo,
    RateRepo, SectionRepo, Snapshot,
};
use crate::tabs::refresh_tabs;

/// Снимки настроечных таблиц — механизм «Отменить».
/// Полный откат (очистка + вставка с id) для всех таблиц, кроме валют:
/// они восстанавливаются мягко, без пересоздания id (на них ссылаются
/// счета и операции).
static BM_SNAPSHOT: Snapshot<BookmarkRepo> = Snapshot::new(BookmarkRepo);
static SEC_SNAPSHOT: Snapshot<SectionRepo> = Snapshot::new(SectionRepo);
static ACC_SNAPSHOT: Snapshot<AccountRepo> = Snapshot::new(AccountRepo);
static CAT_SNAPSHOT: Snapshot<CategoryRepo> = Snapshot::new(CategoryRepo);
static DEST_SNAPSHOT: Snapshot<DestinationRepo> = Snapshot::new(DestinationRepo);
static ADDR_SNAPSHOT: Snapshot<AddressRepo> = Snapshot::new(AddressRepo);
static CUR_SNAPSHOT: Snapshot<CurrencyRepo> = Snapshot::new(CurrencyRepo);
static CUR_RATE_SNAPSHOT: Snapshot<RateRepo> = Snapshot::new(RateRepo);
static FLAG_SNAPSHOT: Snapshot<FlagRepo> = Snapshot::new(FlagRepo);

// ---------- snapshot_settings ----------
/// Снимает копии всех настроечных таблиц в память для последующей «Отмены».
pub fn snapshot_settings(conn: &Connection) {
    BM_SNAPSHOT.take(conn);
    SEC_SNAPSHOT.take(conn);
    ACC_SNAPSHOT.take(conn);
    CAT_SNAPSHOT.take(conn);
    DEST_SNAPSHOT.take(conn);
    ADDR_SNAPSHOT.take(conn);
    CUR_SNAPSHOT.take(conn);
    CUR_RATE_SNAPSHOT.take(conn);
    FLAG_SNAPSHOT.take(conn);
}

// ---------- refresh_settings_tab ----------
/// Обновляет раздел настроек по номеру вкладки. Вызывается при открытии окна
/// и при переключении вкладки — разделы не грузятся на старте программы.
/// База открывается один раз на весь обработчик, соединение уходит вниз.
pub fn refresh_settings_tab(ui: &MainWindow, tab: i32) {
    let conn = open_db().unwrap();
    match tab {
        0 => refresh_settings_bookmarks(ui, &conn),
        1 => refresh_settings_sections(ui, &conn),
        2 => {
            refresh_settings_accs(ui, &conn);
            refresh_settings_acc_calendar(ui);
        }
        3 => refresh_settings_cats(ui, &conn),
        4 => refresh_settings_addrs(ui, &conn),
        5 => refresh_settings_dests(ui, &conn),
        6 => refresh_settings_currencies(ui, &conn),
        7 => refresh_settings_flags(ui, &conn),
        _ => {}
    }
}

// ---------- settings_cancel ----------
/// Откатывает настройки к последнему снимку и обновляет разделы интерфейса.
/// SQL отката — в реализациях `SnapshotTable` у каждого репозитория.
pub fn settings_cancel(ui: &MainWindow) {
    let mut conn = open_db().unwrap();

    // закладки
    BM_SNAPSHOT.undo(&mut conn);
    ui.set_settings_bookmark_adding(false);
    ui.set_settings_bookmark_select(-1);
    refresh_settings_bookmarks(ui, &conn);
    refresh_tabs(ui, &conn);

    // разделы
    SEC_SNAPSHOT.undo(&mut conn);
    ui.set_settings_section_adding(false);
    ui.set_settings_section_select(-1);
    refresh_settings_sections(ui, &conn);

    // счета
    ACC_SNAPSHOT.undo(&mut conn);
    ui.set_settings_acc_adding(false);
    ui.set_settings_acc_select(-1);
    refresh_settings_accs(ui, &conn);
    refresh_tabs(ui, &conn);

    // категории
    CAT_SNAPSHOT.undo(&mut conn);
    ui.set_settings_cat_adding(false);
    ui.set_settings_cat_select(-1);
    refresh_settings_cats(ui, &conn);

    // назначения
    DEST_SNAPSHOT.undo(&mut conn);
    ui.set_settings_dest_adding(false);
    ui.set_settings_dest_select(-1);
    refresh_settings_dests(ui, &conn);

    // адресаты
    ADDR_SNAPSHOT.undo(&mut conn);
    ui.set_settings_addr_adding(false);
    ui.set_settings_addr_select(-1);
    refresh_settings_addrs(ui, &conn);

    // валюты — мягкое восстановление (без пересоздания id,
    // чтобы не рвать ссылки счетов/операций)
    CUR_SNAPSHOT.undo_soft(&mut conn);
    ui.set_settings_cur_adding(false);
    ui.set_settings_cur_select(-1);

    // курсы валют — полное восстановление
    CUR_RATE_SNAPSHOT.undo(&mut conn);
    ui.set_settings_cur_rate_select(-1);

    // метки — полное восстановление (с очисткой связок operation_flags)
    FLAG_SNAPSHOT.undo(&mut conn);
    ui.set_settings_flag_adding(false);
    ui.set_settings_flag_select(-1);

    // если открыт таб валюты — перечитать
    if ui.get_settings_tab() == 6 {
        refresh_settings_currencies(ui, &conn);
    }
    if ui.get_settings_tab() == 7 {
        refresh_settings_flags(ui, &conn);
    }
    crate::combos::load_combos(ui, &conn);
    ui.set_settings_visible(false);
}
