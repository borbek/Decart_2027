//! Статическое описание меню и обработка действий пунктов.
//!
//! Формирует модели меню для интерфейса, динамическое меню «Закладки» и маршрутизацию
//! выбранных пунктов (handle_menu_action) к функциям других модулей.

use crate::ui_model::ListModel;
use crate::db::open_db;
use crate::{ MainWindow, MenuAction, BookmarkDraft, TabInfo };
use crate::helpers::{ to_ss, cols_to_str };
use crate::ops::{ cancel_op_periodicity, delete_op, detail_op, open_op_dialog, open_op_props, undetail_op };
use crate::settings::{ refresh_settings_bookmarks, refresh_settings_tab, snapshot_settings };
use crate::refs::refresh_bookmarks;
use crate::store::{ BookmarkRepo, Repository };
use crate::tabs::{ apply_cols, current_cols, refresh_tabs, switch_account_tab };
use crate::filter_settings::open_filter_settings;
use crate::declaration::declaration_open;

/// Репозиторий закладок.
const BOOKMARK_REPO: BookmarkRepo = BookmarkRepo;

// ---------- MenuSet ----------
/// Набор пунктов меню по группам. Отдельная структура вместо десятка
/// аргументов — группы легко добавить, не трогая сигнатуры.
#[derive(Default)]
struct MenuSet {
    file: Vec<MenuAction>,
    ops: Vec<MenuAction>,
    edit: Vec<MenuAction>,
    view: Vec<MenuAction>,
    conf: Vec<MenuAction>,
    masters: Vec<MenuAction>,
    report: Vec<MenuAction>,
    bookmarks: Vec<MenuAction>,
    internet: Vec<MenuAction>,
    help: Vec<MenuAction>,
}

// ---------- default_menus ----------
/// Заполняет окно полным набором пунктов меню и их высотой.
pub fn default_menus(ui: &MainWindow) -> Vec<MenuAction> {
    let m = MenuSet {
        file: vec![
            MenuAction { title: "Новая база…".into(), id: "db-new".into(), checked: false, menu: "file".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Открыть базу…".into(), id: "db-open".into(), checked: false, menu: "file".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "-".into(), id: "file-sep-1".into(), checked: false, menu: "file".into(), separator: true, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Импорт из DECART 98 (DXT)…".into(), id: "import-dxt".into(), checked: false, menu: "file".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
        MenuAction { title: "Импорт из DECART 98 (DX)…".into(), id: "import-dx".into(), checked: false, menu: "file".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Создать резервную копию…".into(), id: "backup-now".into(), checked: false, menu: "file".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
        MenuAction { title: "Выход".into(), id: "exit".into(), checked: false, menu: "file".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
        ],
        edit: vec![
        ],
        view: vec![
        // «Правка» в «Декарт 98» — только работа с операцией через буфер обмена.
        MenuAction { title: "Вырезать".into(), id: "op-cut".into(), checked: false, menu: "edit".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
        MenuAction { title: "Скопировать".into(), id: "op-copy".into(), checked: false, menu: "edit".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
        MenuAction { title: "Вставить".into(), id: "op-paste".into(), checked: false, menu: "edit".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Панель закладок вверху".into(), id: "view-tabs-top".into(), checked: true, menu: "view".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Картинки на закладках".into(), id: "view-tab-icons".into(), checked: true, menu: "view".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Панель инструментов".into(), id: "view-toolbar".into(), checked: true, menu: "view".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Информационная панель".into(), id: "view-info".into(), checked: true, menu: "view".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Показывать подсказки".into(), id: "view-tooltips".into(), checked: true, menu: "view".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Большие кнопки".into(), id: "view-big-buttons".into(), checked: false, menu: "view".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Черно-белые кнопки".into(), id: "view-bw-buttons".into(), checked: false, menu: "view".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Полосатые таблицы".into(), id: "view-stripes".into(), checked: true, menu: "view".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Показывать символ валюты".into(), id: "view-currency".into(), checked: true, menu: "view".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
        ],
        conf: vec![
            MenuAction { title: "Закладки…".into(), id: "settings-bookmarks".into(), checked: false, menu: "conf".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Разделы…".into(), id: "settings-sections".into(), checked: false, menu: "conf".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Счета…".into(), id: "settings-accounts".into(), checked: false, menu: "conf".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Категории…".into(), id: "settings-categories".into(), checked: false, menu: "conf".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Адресаты…".into(), id: "settings-addresses".into(), checked: false, menu: "conf".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Назначения…".into(), id: "settings-destinations".into(), checked: false, menu: "conf".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Валюты…".into(), id: "settings-currencies".into(), checked: false, menu: "conf".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Курсы Валют…".into(), id: "settings-rates".into(), checked: false, menu: "conf".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Метки…".into(), id: "settings-flags".into(), checked: false, menu: "conf".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "-".into(), id: "-".into(), checked: false, menu: "conf".into(), separator: true, submenu: "".into(), visible: false, enabled: true },
            MenuAction { title: "Мастера".into(), id: "masters".into(), checked: false, menu: "conf".into(), separator: false, submenu: "masters".into(), visible: true, enabled: true },
            MenuAction { title: "-".into(), id: "-".into(), checked: false, menu: "conf".into(), separator: true, submenu: "".into(), visible: false, enabled: true },
            MenuAction { title: "Настройка параметров…".into(), id: "general-settings".into(), checked: false, menu: "conf".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
        ],
        masters: vec![
            MenuAction { title: "Новый счет".into(), id: "master-account".into(), checked: false, menu: "masters".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Новая закладка".into(), id: "master-bookmark".into(), checked: false, menu: "masters".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Новая валюта".into(), id: "master-currency".into(), checked: false, menu: "masters".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Новая операция".into(), id: "master-operation".into(), checked: false, menu: "masters".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Система учета".into(), id: "master-system".into(), checked: false, menu: "masters".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Налоговая декларация".into(), id: "master-tax".into(), checked: false, menu: "masters".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
        ],
        bookmarks: vec![
            MenuAction { title: "Перейти к".into(), id: "bm-goto".into(), checked: false, menu: "bookmarks".into(), separator: false, submenu: "bm-goto".into(), visible: true, enabled: true },
            MenuAction { title: "-".into(), id: "bm-sep-1".into(), checked: false, menu: "bookmarks".into(), separator: true, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Добавить".into(), id: "bm-add".into(), checked: false, menu: "bookmarks".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Удалить".into(), id: "bm-delete".into(), checked: false, menu: "bookmarks".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Создать копию".into(), id: "bm-copy".into(), checked: false, menu: "bookmarks".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "-".into(), id: "bm-sep-2".into(), checked: false, menu: "bookmarks".into(), separator: true, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Показать/спрятать колонки".into(), id: "bm-cols".into(), checked: false, menu: "bookmarks".into(), separator: false, submenu: "bm-cols".into(), visible: true, enabled: true },
            MenuAction { title: "Упорядочить операции".into(), id: "bm-sort-ops".into(), checked: false, menu: "bookmarks".into(), separator: false, submenu: "bm-sort-ops".into(), visible: true, enabled: true },
            MenuAction { title: "Упорядочить списки".into(), id: "bm-sort-lists".into(), checked: false, menu: "bookmarks".into(), separator: false, submenu: "bm-sort-lists".into(), visible: true, enabled: true },
            MenuAction { title: "-".into(), id: "bm-sep-3".into(), checked: false, menu: "bookmarks".into(), separator: true, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "применить фильтр".into(), id: "bm-apply-filter".into(), checked: false, menu: "bookmarks".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Настройка фильтра...".into(), id: "bm-filter-settings".into(), checked: false, menu: "bookmarks".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "-".into(), id: "bm-sep-4".into(), checked: false, menu: "bookmarks".into(), separator: true, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Свойства".into(), id: "bm-properties".into(), checked: false, menu: "bookmarks".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
        ],
        ops: vec![
            MenuAction { title: "Добавить".into(), id: "add-op".into(), checked: false, menu: "ops".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Изменить".into(), id: "edit-op".into(), checked: false, menu: "ops".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Перевод".into(), id: "transfer-op".into(), checked: false, menu: "ops".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Удалить".into(), id: "delete-op".into(), checked: false, menu: "ops".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "-".into(), id: "ops-sep-1".into(), checked: false, menu: "ops".into(), separator: true, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Детализировать".into(), id: "detail-op".into(), checked: false, menu: "ops".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Удалить детализацию".into(), id: "undetail-op".into(), checked: false, menu: "ops".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "-".into(), id: "ops-sep-2".into(), checked: false, menu: "ops".into(), separator: true, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Периодичность...".into(), id: "op-period".into(), checked: false, menu: "ops".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Отменить периодичность".into(), id: "op-period-cancel".into(), checked: false, menu: "ops".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "-".into(), id: "ops-sep-3".into(), checked: false, menu: "ops".into(), separator: true, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Банк".into(), id: "ops-bank".into(), checked: false, menu: "ops".into(), separator: false, submenu: "ops-bank".into(), visible: true, enabled: true },
        MenuAction { title: "Загрузить выписку".into(), id: "bank-load".into(), checked: false, menu: "ops-bank".into(), separator: false, submenu: "".into(), visible: true, enabled: false },
        MenuAction { title: "Отправить платежи".into(), id: "bank-send".into(), checked: false, menu: "ops-bank".into(), separator: false, submenu: "".into(), visible: true, enabled: false },
            MenuAction { title: "-".into(), id: "ops-sep-4".into(), checked: false, menu: "ops".into(), separator: true, submenu: "".into(), visible: true, enabled: true },
            MenuAction { title: "Свойства...".into(), id: "op-props".into(), checked: false, menu: "ops".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
        ],
        report: vec![
            MenuAction { title: "Отчёты…".into(), id: "reports-dialog-open".into(), checked: false, menu: "report".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
        ],
        internet: vec![
            MenuAction { title: "Банк-клиент…".into(), id: "internet-bank".into(), checked: false, menu: "internet".into(), separator: false, submenu: "".into(), visible: true, enabled: false },
        ],
        help: vec![
            MenuAction { title: "Советы дня…".into(), id: "tips".into(), checked: false, menu: "help".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
        MenuAction { title: "-".into(), id: "help-sep".into(), checked: false, menu: "help".into(), separator: true, submenu: "".into(), visible: true, enabled: true },
        MenuAction { title: "О программе…".into(), id: "about".into(), checked: false, menu: "help".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
        ],
    };

    let mut all = Vec::new();
    all.extend(m.file);
    all.extend(m.ops);
    all.extend(m.edit);
    all.extend(m.view);
    all.extend(m.conf);
    all.extend(m.masters);
    all.extend(m.report);
    all.extend(m.bookmarks);
    all.extend(m.internet);
    all.extend(m.help);
    ui.set_menu_all(ListModel::from(all.clone()));
    // Открытого меню при старте нет: отфильтрованный список придёт при открытии.
    // Не выкладываем сюда все пункты — иначе первый кадр меню/подменю огромный.
    ui.set_menu_height(0.0);
    ui.set_menu_actions(ListModel::empty());
    all
}

// ---------- items_height ----------
/// Суммарная высота видимых пунктов с учётом разделителей.
pub fn items_height(items: &[MenuAction]) -> f32 {
    let mut h = 0.0f32;
    for a in items {
        if !a.visible {
            continue;
        }
        h += if a.separator { 7.0 } else { 28.0 };
    }
    h
}

// ---------- set_menu_filtered ----------
/// Показывает в модели меню только пункты указанной группы.
pub fn set_menu_filtered(ui: &MainWindow, menu: &str) {
    let all: Vec<MenuAction> = ui.get_menu_all().iter().collect();
    let filtered: Vec<MenuAction> = all.into_iter().filter(|a| a.menu == menu).collect();
    ui.set_menu_height(items_height(&filtered));
    ui.set_menu_actions(ListModel::from(filtered));
}

// ---------- set_submenu_filtered ----------
/// Показывает в модели подменю только пункты указанной подгруппы.
pub fn set_submenu_filtered(ui: &MainWindow, menu: &str) {
    let all: Vec<MenuAction> = ui.get_menu_all().iter().collect();
    let filtered: Vec<MenuAction> = all.into_iter().filter(|a| a.menu == menu).collect();
    ui.set_submenu_height(items_height(&filtered));
    ui.set_submenu_actions(ListModel::from(filtered));
}

// Выбранные действия меню хранятся в самом окне (свойство menu-actions);
// здесь только вспомогательные функции переключения пунктов.
// ---------- uncheck_menu ----------
/// Снимает отметку с пункта меню по его id.
pub fn uncheck_menu(ui: &MainWindow, action: &str) {
    let mut v: Vec<MenuAction> = ui.get_menu_actions().iter().collect();
    for m in v.iter_mut() {
        if m.id == action {
            m.checked = false;
        }
    }
    ui.set_menu_height(items_height(&v));
    ui.set_menu_actions(ListModel::from(v));
}

// ---------- toggle_menu ----------
/// Переключает отметку пункта и перестраивает видимый список его группы.
pub fn toggle_menu(ui: &MainWindow, action: &str) {
    let mut all: Vec<MenuAction> = ui.get_menu_all().iter().collect();
    let mut cur_menu = String::new();
    for m in all.iter_mut() {
        if m.id == action {
            m.checked = !m.checked;
            cur_menu = m.menu.to_string();
        }
    }
    ui.set_menu_all(ListModel::from(all.clone()));
    let filtered: Vec<MenuAction> = all.into_iter().filter(|a| a.menu == cur_menu).collect();
    ui.set_menu_height(items_height(&filtered));
    ui.set_menu_actions(ListModel::from(filtered));
}

// ---------------------------------------------------------------------------
// Загрузка справочных моделей
// ---------------------------------------------------------------------------
// ---------- handle_menu_action ----------
/// Маршрутизация выбранного пункта меню к соответствующему действию.
pub fn handle_menu_action(ui: &MainWindow, menu: String, action: String) {
    match (menu.as_str(), action.as_str()) {
        ("file", "db-new") => crate::database::new_database(ui),
        ("file", "db-open") => crate::database::open_database(ui),
        ("file", "import-dxt") => crate::import::import_dxt_dialog(ui),
        ("file", "import-dx") => crate::dx_import::import_dx_dialog(ui),
        ("file", "backup-now") => crate::backup::backup_dialog(ui),
        ("file", "exit") => {
            let _ = ui.window().hide();
        }
        ("ops", "add-op") => open_op_dialog(ui, "new"),
        ("ops", "edit-op") => open_op_dialog(ui, "edit"),
        ("ops", "transfer-op") => open_op_dialog(ui, "transfer"),
        ("ops", "delete-op") => delete_op(ui),
        ("ops", "detail-op") => detail_op(ui),
        ("ops", "undetail-op") => undetail_op(ui),
        ("ops", "op-period") => open_op_props(ui, true),
        ("ops", "op-period-cancel") => cancel_op_periodicity(ui),
        ("ops", "op-props") => open_op_props(ui, false),
        ("ops-bank", "bank-load") => { info_dialog(ui, "Банк", "Загрузка выписки ещё не реализована."); }
        ("ops-bank", "bank-send") => { info_dialog(ui, "Банк", "Отправка платежей ещё не реализована."); }
        ("acc", "account-add") => ui.set_account_dialog_visible(true),
        ("acc", "currency-dialog-open") => ui.set_currency_dialog_visible(true),
        ("conf", "account-add") => ui.set_account_dialog_visible(true),
        ("conf", "currency-dialog-open") => ui.set_currency_dialog_visible(true),
        ("conf", "settings-bookmarks") => open_settings(ui, 0, false),
        ("conf", "settings-sections") => open_settings(ui, 1, false),
        ("conf", "settings-accounts") => open_settings(ui, 2, false),
        ("conf", "settings-categories") => open_settings(ui, 3, false),
        ("conf", "settings-addresses") => open_settings(ui, 4, false),
        ("conf", "settings-destinations") => open_settings(ui, 5, false),
        ("conf", "settings-currencies") => open_settings(ui, 6, false),
        ("conf", "settings-rates") => open_settings(ui, 6, true),
        ("conf", "settings-flags") => open_settings(ui, 7, false),
        ("conf", "general-settings") => { ui.set_general_settings_tab(0); ui.set_general_settings_visible(true); }
        ("masters", "master-account") => ui.set_account_dialog_visible(true),
        ("masters", "master-bookmark") => ui.set_bookmark_dialog_visible(true),
        ("masters", "master-currency") => ui.set_currency_dialog_visible(true),
        ("masters", "master-operation") => open_op_dialog(ui, "new"),
        ("masters", "master-system") => { info_dialog(ui, "Мастера", "Мастер «Система учета» ещё не реализован."); }
        ("masters", "master-tax") => { declaration_open(ui); }
        ("bookmarks", "bm-add") => ui.set_bookmark_add_visible(true),
        ("bookmarks", "bm-delete") => bm_delete(ui),
        ("bookmarks", "bm-copy") => bm_copy(ui),
        ("bookmarks", "bm-apply-filter") => bm_toggle_apply_filter(ui),
        ("bookmarks", "bm-filter-settings") => bm_filter_settings(ui),
        ("bookmarks", "bm-properties") => {
            open_settings_only(ui, 0);
        }
        ("bm-goto", id) => {
            if let Some(x) = id.strip_prefix("bm-goto-") {
                goto_bookmark(ui, x);
            }
        }
        ("bm-cols", id) => {
            if let Some(x) = id.strip_prefix("bm-col-")
                && let Ok(i) = x.parse::<usize>() {
                bm_toggle_col(ui, i);
            }
        }
        ("bm-sort-ops", id) => {
            let col: i32 = match id {
                "bm-so-date" => 0,
                "bm-so-card" => 10,
                "bm-so-category" => 1,
                "bm-so-address" => 3,
                "bm-so-destination" => 4,
                "bm-so-sum" => 5,
                _ => -1,
            };
            if col >= 0 {
                crate::cells::sort_by_column(ui, col);
                ui.set_bm_sort_op(0);
            }
        }
        ("bm-sort-lists", id) => bm_set_sort_lists(ui, id),
        ("view", "view-tabs-top") => { toggle_menu(ui, "view-tabs-top"); ui.set_view_tabs_top(!ui.get_view_tabs_top()); }
        ("view", "view-tab-icons") => { toggle_menu(ui, "view-tab-icons"); ui.set_view_tab_icons(!ui.get_view_tab_icons()); }
        ("view", "view-toolbar") => { toggle_menu(ui, "view-toolbar"); ui.set_view_toolbar(!ui.get_view_toolbar()); }
        ("view", "view-info") => { toggle_menu(ui, "view-info"); ui.set_view_info(!ui.get_view_info()); }
        ("view", "view-tooltips") => { toggle_menu(ui, "view-tooltips"); ui.set_view_tooltips(!ui.get_view_tooltips()); }
        ("view", "view-big-buttons") => { toggle_menu(ui, "view-big-buttons"); ui.set_view_big_buttons(!ui.get_view_big_buttons()); }
        ("view", "view-bw-buttons") => { toggle_menu(ui, "view-bw-buttons"); ui.set_view_bw_buttons(!ui.get_view_bw_buttons()); }
        ("view", "view-stripes") => { toggle_menu(ui, "view-stripes"); ui.set_view_stripes(!ui.get_view_stripes()); }
        ("view", "view-currency") => toggle_menu(ui, "view-currency"),
        ("report", "reports-dialog-open") => crate::reports::report_open(ui),
        ("report", id) => {
            if let Some(num) = id.strip_prefix("report-tpl-")
                && let Ok(tid) = num.parse::<i64>() {
                    crate::reports::report_open_template(ui, tid);
                }
        }
        ("edit", "op-cut") => crate::ops::op_cut(ui),
        ("edit", "op-copy") => crate::ops::op_copy(ui),
        ("edit", "op-paste") => crate::ops::op_paste(ui),
        ("internet", "internet-bank") => { info_dialog(ui, "Интернет", "Банк-клиент ещё не реализован."); }
        ("help", "tips") => crate::tips::tips_open(ui),
        ("help", "about") => about_dialog(ui),
        ("_open", menu) => {
            if menu == "bookmarks" {
                rebuild_bookmarks(ui);
            } else if menu == "report" {
                rebuild_report_menu(ui);
                set_menu_filtered(ui, menu);
            } else {
                set_menu_filtered(ui, menu);
            }
        }
        ("_subopen", menu) => {
            set_submenu_filtered(ui, menu);
        }
        _ => {}
    }
    // Каждое действие, меняющее данные, обновляет нужные модели само
    // (delete_op, detail_op, bm_*, import и т.п.). Общий refresh здесь
    // перезагружал вкладки, справочники и комбобоксы на любой клик меню,
    // включая переключатели вида и открытие диалогов.
}

// ---------------------------------------------------------------------------
// Меню закладок (динамическое подменю — «Перейти к», колонки, сортировки)
// ---------------------------------------------------------------------------
// Определяем, какая закладка сейчас активна (выбранная вкладка с is-bookmark).
/// Возвращает (id, тип, название) активной закладки-вкладки.
fn active_bookmark(ui: &MainWindow) -> Option<(i32, i32, String)> {
    let tabs: Vec<TabInfo> = ui.get_tabs().iter().collect();
    for t in &tabs {
        if t.is_selected && t.is_bookmark && t.id > 0 {
            return Some((t.id, t.icon, t.title.to_string()));
        }
    }
    None
}

// ---------- rebuild_report_menu ----------
/// Пункт «Отчеты»: «Настроить...» и пронумерованные шаблоны отчётов —
/// как в «Декарт 98», где шаблоны выводились прямо в меню.
pub fn rebuild_report_menu(ui: &MainWindow) {
    let mut items: Vec<MenuAction> = vec![
        MenuAction {
            title: "Настроить...".into(),
            id: "reports-dialog-open".into(),
            checked: false,
            menu: "report".into(),
            separator: false,
            submenu: "".into(),
            visible: true,
            enabled: true,
        },
        MenuAction {
            title: "-".into(),
            id: "report-sep".into(),
            checked: false,
            menu: "report".into(),
            separator: true,
            submenu: "".into(),
            visible: true,
            enabled: true,
        },
    ];
    if let Ok(conn) = open_db()
        && let Ok(mut st) = conn.prepare("SELECT id, name FROM templates ORDER BY name")
            && let Ok(rows) = st.query_map([], |r| {
                Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))
            })
            {
                for (i, (id, name)) in rows.flatten().enumerate() {
                    items.push(MenuAction {
                        title: format!("{} {}", i + 1, name).into(),
                        id: format!("report-tpl-{id}").into(),
                        checked: false,
                        menu: "report".into(),
                        separator: false,
                        submenu: "".into(),
                        visible: true,
                        enabled: true,
                    });
                }
            }
    let mut all: Vec<MenuAction> = ui.get_menu_all().iter().filter(|a| a.menu != "report").collect();
    all.extend(items);
    ui.set_menu_all(ListModel::from(all));
}

// ---------- rebuild_bookmarks ----------
/// Заново строит подменю «Закладки» с учётом активной закладки и её колонок.
pub fn rebuild_bookmarks(ui: &MainWindow) {
    let conn = open_db().unwrap();
    let all0: Vec<MenuAction> = ui.get_menu_all().iter().collect();
    let mut all: Vec<MenuAction> = all0
        .into_iter()
        .filter(|a| a.menu != "bookmarks" && a.menu != "bm-goto" && a.menu != "bm-cols" && a.menu != "bm-sort-ops" && a.menu != "bm-sort-lists")
        .collect();

    // активная закладка и её параметры
    let (bid, btype, _bname) = active_bookmark(ui).unwrap_or((-1, -1, String::new()));
    let mut apply_filter = false;
    if bid > 0 {
        apply_filter = BOOKMARK_REPO.apply_filter_of(&conn, bid as i64);
    }

    // кнопки меню закладок
    let enabled_delete_copy = bid > 0 && btype == 0;
    let enabled_properties = bid > 0 && (btype == 0 || btype == 1);
    let enabled_filter = bid > 0;
    let mut items = vec![
        MenuAction { title: "Перейти к".into(), id: "bm-goto".into(), checked: false, menu: "bookmarks".into(), separator: false, submenu: "bm-goto".into(), visible: true, enabled: true },
        MenuAction { title: "-".into(), id: "bm-sep-1".into(), checked: false, menu: "bookmarks".into(), separator: true, submenu: "".into(), visible: true, enabled: true },
        MenuAction { title: "Добавить".into(), id: "bm-add".into(), checked: false, menu: "bookmarks".into(), separator: false, submenu: "".into(), visible: true, enabled: true },
        MenuAction { title: "Удалить".into(), id: "bm-delete".into(), checked: false, menu: "bookmarks".into(), separator: false, submenu: "".into(), visible: true, enabled: enabled_delete_copy },
        MenuAction { title: "Создать копию".into(), id: "bm-copy".into(), checked: false, menu: "bookmarks".into(), separator: false, submenu: "".into(), visible: true, enabled: enabled_delete_copy },
        MenuAction { title: "-".into(), id: "bm-sep-2".into(), checked: false, menu: "bookmarks".into(), separator: true, submenu: "".into(), visible: true, enabled: true },
        MenuAction { title: "Показать/спрятать колонки".into(), id: "bm-cols".into(), checked: false, menu: "bookmarks".into(), separator: false, submenu: "bm-cols".into(), visible: true, enabled: true },
        MenuAction { title: "Упорядочить операции".into(), id: "bm-sort-ops".into(), checked: false, menu: "bookmarks".into(), separator: false, submenu: "bm-sort-ops".into(), visible: true, enabled: true },
        MenuAction { title: "Упорядочить списки".into(), id: "bm-sort-lists".into(), checked: false, menu: "bookmarks".into(), separator: false, submenu: "bm-sort-lists".into(), visible: true, enabled: true },
        MenuAction { title: "-".into(), id: "bm-sep-3".into(), checked: false, menu: "bookmarks".into(), separator: true, submenu: "".into(), visible: true, enabled: true },
        MenuAction { title: "применить фильтр".into(), id: "bm-apply-filter".into(), checked: apply_filter, menu: "bookmarks".into(), separator: false, submenu: "".into(), visible: true, enabled: enabled_filter },
        MenuAction { title: "Настройка фильтра...".into(), id: "bm-filter-settings".into(), checked: false, menu: "bookmarks".into(), separator: false, submenu: "".into(), visible: true, enabled: enabled_filter },
        MenuAction { title: "-".into(), id: "bm-sep-4".into(), checked: false, menu: "bookmarks".into(), separator: true, submenu: "".into(), visible: true, enabled: true },
        MenuAction { title: "Свойства...".into(), id: "bm-properties".into(), checked: false, menu: "bookmarks".into(), separator: false, submenu: "".into(), visible: true, enabled: enabled_properties },
    ];

    // подменю «Перейти к»: все счета + счета + закладки (по вкладкам)
    let tabs: Vec<TabInfo> = ui.get_tabs().iter().collect();
    for t in &tabs {
        let id = if t.id == -1 {
            "bm-goto-0".to_string()
        } else if t.is_bookmark {
            format!("bm-goto-b{}", t.id)
        } else {
            format!("bm-goto-a{}", t.id)
        };
        items.push(MenuAction { title: t.title.to_string().into(), id: id.into(), checked: t.is_selected, menu: "bm-goto".into(), separator: false, submenu: "".into(), visible: true, enabled: true });
    }

    // подменю «Показать/спрятать колонки»: чекбоксы по каждой колонке
    let visible_cols = current_cols(ui);
    let col_names = col_titles(ui);
    for (i, title) in col_names.iter().enumerate() {
        items.push(MenuAction {
            title: title.clone(),
            id: format!("bm-col-{}", i).into(),
            checked: visible_cols.get(i).copied().unwrap_or(true),
            menu: "bm-cols".into(),
            separator: false,
            submenu: "".into(),
            visible: true,
            enabled: true,
        });
    }

    // подменю «Упорядочить операции»
    for (title, id) in [("по дате", "bm-so-date"), ("по карте", "bm-so-card"), ("по категории", "bm-so-category"), ("по адресату", "bm-so-address"), ("по назначению", "bm-so-destination"), ("по сумме", "bm-so-sum")] {
        items.push(MenuAction { title: title.into(), id: id.into(), checked: false, menu: "bm-sort-ops".into(), separator: false, submenu: "".into(), visible: true, enabled: true });
    }

    // подменю «Упорядочить списки»
    items.push(MenuAction { title: "по алфавиту".into(), id: "bm-sl-alpha".into(), checked: false, menu: "bm-sort-lists".into(), separator: false, submenu: "".into(), visible: true, enabled: true });
    items.push(MenuAction { title: "по частоте".into(), id: "bm-sl-freq".into(), checked: false, menu: "bm-sort-lists".into(), separator: false, submenu: "".into(), visible: true, enabled: true });

    all.extend(items);
    ui.set_menu_all(ListModel::from(all.clone()));
    // показываем пункты собственно «Закладки»
    let filtered: Vec<MenuAction> = all.into_iter().filter(|a| a.menu == "bookmarks").collect();
    ui.set_menu_height(items_height(&filtered));
    ui.set_menu_actions(ListModel::from(filtered));
}

// ---------- col_titles ----------
/// Заголовки колонок текущего режима: «Карта» у счёта и долгов/ссуд,
/// «Остаток» вместо «Баланса» у долгов/ссуд.
fn col_titles(ui: &MainWindow) -> Vec<String> {
    let tabs: Vec<TabInfo> = ui.get_tabs().iter().collect();
    let sel = tabs.iter().find(|t| t.is_selected);
    let debt = sel.is_some_and(|t| t.is_bookmark && (t.icon == 2 || t.icon == 3));
    let account = sel.is_some_and(|t| !t.is_bookmark);
    crate::helpers::COL_TITLES
        .iter()
        .enumerate()
        .map(|(i, s)| {
            if (debt || account) && i == crate::helpers::COL_ACCOUNT {
                "Карта".to_string()
            } else if debt && i == crate::helpers::COL_BALANCE {
                "Остаток".to_string()
            } else {
                s.to_string()
            }
        })
        .collect()
}

// ---------- goto_bookmark ----------
/// Переключает активную вкладку по цели вида "0", "b<id>" или "a<id>".
pub fn goto_bookmark(ui: &MainWindow, target: &str) {
    let tabs: Vec<TabInfo> = ui.get_tabs().iter().collect();
    if target == "0" {
        switch_account_tab(ui, 0);
        return;
    }
    if let Some(x) = target.strip_prefix("b")
        && let Ok(bid) = x.parse::<i32>()
        && let Some(idx) = tabs.iter().position(|t| t.is_bookmark && t.id == bid) {
        switch_account_tab(ui, idx as i32);
    }
    if let Some(x) = target.strip_prefix("a")
        && let Ok(aid) = x.parse::<i32>()
        && let Some(idx) = tabs.iter().position(|t| !t.is_bookmark && t.id == aid) {
        switch_account_tab(ui, idx as i32);
    }
}

// ---------- bm_delete ----------
/// Удаляет активную закладку-фильтр.
fn bm_delete(ui: &MainWindow) {
    if let Some((bid, btype, _)) = active_bookmark(ui) {
        if btype != 0 {
            info_dialog(ui, "Закладки", "Удалять можно только закладку-фильтр.");
            return;
        }
        let conn = open_db().unwrap();
        let _ = BOOKMARK_REPO.delete(&conn, bid as i64);
        refresh_tabs(ui, &conn);
        refresh_bookmarks(ui, &conn);
        refresh_settings_bookmarks(ui, &conn);
        rebuild_bookmarks(ui);
    }
}

// ---------- bm_copy ----------
/// Создаёт копию активной закладки-фильтра и переходит на неё.
fn bm_copy(ui: &MainWindow) {
    if let Some((bid, btype, _)) = active_bookmark(ui) {
        if btype != 0 {
            info_dialog(ui, "Закладки", "Копировать можно только закладку-фильтр.");
            return;
        }
        let conn = open_db().unwrap();
        if let Some(b) = BOOKMARK_REPO.get(&conn, bid as i64).unwrap_or(None) {
            let new_name = format!("{} (копия)", b.name);
            let new_id = BOOKMARK_REPO.copy(&conn, bid as i64, &new_name).unwrap_or(0);
            refresh_tabs(ui, &conn);
            refresh_settings_bookmarks(ui, &conn);
            // сразу переходим на копию
            if let Some(idx) = ui.get_tabs().iter().collect::<Vec<TabInfo>>().iter().position(|t| t.is_bookmark && t.id as i64 == new_id) {
                switch_account_tab(ui, idx as i32);
            }
            rebuild_bookmarks(ui);
        }
    }
}

// ---------- bm_toggle_apply_filter ----------
/// Переключает для активной закладки флаг применения фильтра и сразу
/// перестраивает таблицу операций и строку статуса.
fn bm_toggle_apply_filter(ui: &MainWindow) {
    if let Some((bid, _, _)) = active_bookmark(ui) {
        let conn = open_db().unwrap();
        let _ = BOOKMARK_REPO.toggle_apply_filter(&conn, bid as i64);
        rebuild_bookmarks(ui);
        crate::ops::load_ops(ui, &conn);
    } else {
        info_dialog(ui, "Фильтр", "Включение и отключение фильтра доступно на вкладке-закладке. Откройте нужную закладку.");
    }
}

// ---------- bm_filter_settings ----------
/// Открывает настройку фильтра для активной закладки.
fn bm_filter_settings(ui: &MainWindow) {
    if let Some((bid, btype, _)) = active_bookmark(ui) {
        let conn = open_db().unwrap();
        if let Some(b) = BOOKMARK_REPO.get(&conn, bid as i64).unwrap_or(None) {
            let d = BookmarkDraft { id: bid, name: to_ss(&b.name), btype, visible: b.visible, sort_mode: b.sort_mode, apply_filter: b.apply_filter, cols: to_ss(&b.cols) };
            ui.set_settings_bookmark_draft(d);
        }
        ui.set_settings_tab(0);
        open_filter_settings(ui);
    } else {
        info_dialog(ui, "Фильтр", "Настройка фильтра доступна на вкладке-закладке. Откройте нужную закладку.");
    }
}

// ---------- bm_toggle_col ----------
/// Переключает видимость колонки и сохраняет её в активной закладке.
fn bm_toggle_col(ui: &MainWindow, idx: usize) {
    let mut cols = current_cols(ui);
    if let Some(b) = cols.get_mut(idx) {
        *b = !*b;
    }
    apply_cols(ui, &cols);
    // сохраняем колонки в активную закладку
    if let Some((bid, _, _)) = active_bookmark(ui) {
        let conn = open_db().unwrap();
        let _ = BOOKMARK_REPO.set_cols(&conn, bid as i64, &cols_to_str(&cols));
    }
    rebuild_bookmarks(ui);
}

// ---------- bm_set_sort_lists ----------
/// Задаёт режим сортировки списков закладки (0 — алфавит, 1 — частота).
fn bm_set_sort_lists(ui: &MainWindow, id: &str) {
    if let Some((bid, _, _)) = active_bookmark(ui) {
        let mode = if id == "bm-sl-freq" { 1 } else { 0 };
        let conn = open_db().unwrap();
        let _ = BOOKMARK_REPO.set_sort_mode(&conn, bid as i64, mode);
        rebuild_bookmarks(ui);
    }
}

// ---------- open_settings ----------
/// Открывает окно настроек на указанной вкладке; rates — сразу раздел курсов.
pub fn open_settings(ui: &MainWindow, tab: i32, rates: bool) {
    let conn = open_db().unwrap();
    ui.set_settings_only_tab(-1);
    snapshot_settings(&conn);
    ui.set_settings_tab(tab);
    ui.set_settings_rates(rates);
    refresh_settings_tab(ui, tab);
    ui.set_settings_visible(true);
}

// ---------- open_settings_only ----------
// Настройки с единственной доступной закладкой — переход из меню «Закладки»
// и кнопок добавления закладки/счёта на панели инструментов.
/// Открывает настройки на одной вкладке (остальные заблокированы).
pub fn open_settings_only(ui: &MainWindow, tab: i32) {
    open_settings(ui, tab, false);
    ui.set_settings_only_tab(tab);
}


// ---------- about_dialog ----------
/// Единое окно «О программе» для меню и панели инструментов.
fn about_dialog(ui: &MainWindow) {
    info_dialog(
        ui,
        "О программе",
        "Decart 2027 — система ведения личных финансов на Rust + Tauri 2.\nПорт «Декарт 98».\n\n\
         Copyright (C) 2026 borbek\n\
         Лицензия: GNU GPL v3 или новее (GPL-3.0-or-later).\n\
         Гарантий нет: программа предоставляется «как есть».\n\
         Текст лицензии — файл LICENSE в репозитории.\n\
         https://www.gnu.org/licenses/gpl-3.0.html",
    );
}

// ---------- handle_toolbar_action ----------
/// Кнопки панели инструментов. Действие маршрутизируется через те же
/// обработчики, что и соответствующие пункты меню, поэтому поведение
/// кнопки и пункта меню совпадает.
pub fn handle_toolbar_action(ui: &MainWindow, id: String) {
    match id.as_str() {
        "new-doc" => handle_menu_action(ui, "file".into(), "db-new".into()),
        "open" => handle_menu_action(ui, "file".into(), "db-open".into()),
        "save" => handle_menu_action(ui, "file".into(), "backup-now".into()),
        "copy" => handle_menu_action(ui, "edit".into(), "op-copy".into()),
        "cut" => handle_menu_action(ui, "edit".into(), "op-cut".into()),
        "paste" => handle_menu_action(ui, "edit".into(), "op-paste".into()),
        "add-op" => crate::ops::add_op_inline(ui),
        "delete-op" => handle_menu_action(ui, "ops".into(), "delete-op".into()),
        "detail-op" => handle_menu_action(ui, "ops".into(), "detail-op".into()),
        "undetail-op" => handle_menu_action(ui, "ops".into(), "undetail-op".into()),
        "filter-toggle" => handle_menu_action(ui, "bookmarks".into(), "bm-apply-filter".into()),
        "filter-settings" => handle_menu_action(ui, "bookmarks".into(), "bm-filter-settings".into()),
        "reports" => handle_menu_action(ui, "report".into(), "reports-dialog-open".into()),
        "masters" => {
            info_dialog(ui, "Мастера", "Мастера открываются из меню «Настройка → Мастера».");
        }
        "op-props" => handle_menu_action(ui, "ops".into(), "op-props".into()),
        "declaration" => handle_menu_action(ui, "masters".into(), "master-tax".into()),
        "about" => about_dialog(ui),
        _ => {}
    }
}

// ---------- info_dialog ----------
/// Показывает модальное сообщение с заголовком и текстом.
pub fn info_dialog(ui: &MainWindow, title: &str, text: &str) {
    ui.set_message_title(to_ss(title));
    ui.set_message_text(to_ss(text));
    ui.set_message_visible(true);
}

// ---------------------------------------------------------------------------
// Вспомогательные функции диалогов
// ---------------------------------------------------------------------------