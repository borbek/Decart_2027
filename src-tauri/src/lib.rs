//! Декарт 2027 — система ведения личных финансов (клон «Декарт 98»).
//!
//! Бэкенд на Rust + rusqlite; интерфейс — Tauri 2 и веб-фронтенд (`src/`).
//!
//! Доменные модули перенесены из версии на Slint без изменения логики: они
//! работают со свойствами «окна» через `get_*`/`set_*` (см. [`state`]) и со
//! списками через [`compat`]. Слой Tauri ([`commands`]) повторяет прежние
//! обработчики сигналов один к одному и отдаёт фронтенду только изменившиеся
//! свойства.
//!
//! Точка входа — [`run`]: готовит каталог данных, открывает базу, выполняет
//! автоматические операции и запускает окно.

// Доменный код обращается к `slint::SharedString`, `slint::ModelRc` и т. п.
// Псевдоним текущего крейта сохраняет эти пути без правок в модулях.
extern crate self as slint;

/// Резервное копирование: авто-копия БД при старте программы.
pub mod backup;
/// Калькулятор сумм: диалог операции и ячейки таблицы «Расход/Приход».
pub mod calc;
/// Всплывающие календари: операция, счёт, фильтр, отчёт и ячейка «Дата».
pub mod calendars;
/// Загрузка курсов валют ЦБ РФ.
pub mod cbr;
/// Инлайн-редактирование ячеек таблицы операций и сортировка по колонкам.
pub mod cells;
/// Заполнение выпадающих списков (комбобоксов) интерфейса.
pub mod combos;
/// Файл базы: создание новой базы, открытие существующей, путь в строке состояния.
pub mod database;
/// Открытие и инициализация SQLite-базы, общие функции работы с БД.
pub mod db;
/// Долги и ссуды: учёт выдачи, возвратов и процентов.
pub mod debts;
/// Декларация 3-НДФЛ: заполнение доходов, сохранение, экспорт в XML.
pub mod declaration;
pub mod dx;
pub mod dx_import;
/// Настройки фильтра закладки: шаблоны, периоды, наборы колонок.
pub mod filter_settings;
/// Общие вспомогательные функции (даты, форматирование и т. п.).
pub mod helpers;
/// Импорт данных из внешних источников.
pub mod import;
/// Начисление процентов по счетам.
pub mod interest;
/// Главное меню и панель инструментов: построение меню и обработка действий.
pub mod menus;
/// Чистые модели домена: структуры строк таблиц БД.
pub mod model;
/// Операции: диалог редактирования, флаги, свойства и обновление таблиц.
pub mod ops;
/// Параметры программы, хранящиеся в БД.
pub mod params;
/// Периодические (повторяющиеся) операции.
pub mod periodic;
/// Справочники: статьи, контрагенты, валюты, закладки.
pub mod refs;
/// Отчёты: настройка периодов, просмотр и экспорт в CSV/HTML.
pub mod reports;
/// Сервисный слой: бизнес-логика между хранилищем и адаптерами интерфейса.
pub mod services;
/// Настройки программы: счета, категории, валюты, флаги, разделы, закладки.
pub mod settings;
/// Слой хранения: репозитории справочников и весь SQL.
pub mod store;
/// Закладки счетов: добавление, закрытие, переключение, сохранение счёта.
pub mod tabs;
/// Советы дня («Подсказка дня»).
pub mod tips;

/// Слой совместимости с API Slint (`SharedString`, `ModelRc`, `VecModel`).
pub mod compat;
/// Команды Tauri: прежние обработчики сигналов интерфейса.
pub mod commands;
/// Регистрация команд (создаётся генератором).
pub mod commands_register;
/// Состояние окна: свойства интерфейса и их изменения.
pub mod state;
/// Структуры данных интерфейса.
pub mod state_types;
/// Расширения окна: закрытие и обновления из фонового потока.
pub mod ui_ext;

pub use compat::{Color, ComponentHandle, Model, ModelRc, SharedString, VecModel};
pub use state::MainWindow;
pub use state_types::*;

/// Общее состояние приложения: окно (свойства интерфейса).
pub struct AppState {
    ui: MainWindow,
}

impl AppState {
    /// Окно программы — дешёвая копия разделяемого состояния.
    pub fn ui(&self) -> MainWindow {
        self.ui.clone()
    }
}

/// Полное состояние окна: первая загрузка фронтенда.
#[tauri::command]
fn state_full(state: tauri::State<'_, AppState>) -> serde_json::Value {
    state.inner().ui().full_state()
}

/// Запись свойств окна из фронтенда: черновики диалогов, индексы списков,
/// параметры вида. Повторяет двусторонние привязки Slint, которые раньше
/// меняли свойства окна напрямую из интерфейса.
#[tauri::command]
fn state_set(
    state: tauri::State<'_, AppState>,
    patches: serde_json::Map<String, serde_json::Value>,
) -> serde_json::Value {
    let ui = state.inner().ui();
    for (key, value) in &patches {
        ui.apply_patch(key, value);
    }
    ui.take_patches()
}

/// Готовит каталог данных, базу и начальное содержимое окна.
///
/// Последовательность повторяет прежнюю точку входа: восстановление последней
/// базы, резервная копия, инициализация схемы, автоматические операции
/// (периодические, проценты, долги), меню, вкладки и таблица.
fn init(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    use tauri::Manager;

    // Все файлы приложения (база, журнал, настройки запуска, копии) живут в
    // каталоге данных: каталог установки может быть доступен только на чтение.
    let dir = app.path().app_data_dir()?;
    std::fs::create_dir_all(&dir)?;
    std::env::set_current_dir(&dir)?;

    let ui = app.state::<AppState>().inner().ui();

    crate::database::restore_last_db();
    crate::backup::backup_on_start();
    let conn = crate::db::open_db()?;
    crate::db::init_db(&conn)?;
    crate::params::load_into_ui(&ui);

    // Автоматические операции: досоздаём периодические и начисляем проценты
    // до сегодняшней даты, пока таблица ещё не загружена.
    let today = crate::helpers::today_rus();
    let periodic_added = crate::periodic::generate_all(&conn, &today);
    let interest_added = crate::interest::accrue_all(&conn, &today);
    crate::debts::ensure_categories(&conn);
    let (debt_interest, _debt_interest_sum) = crate::debts::accrue_all(&conn, &today);
    let debts_due = crate::debts::due_soon(&conn, &today);
    drop(conn);

    crate::menus::default_menus(&ui);
    crate::database::set_title(&ui);
    crate::ops::refresh_after_change(&ui);

    // Начальные значения календарей.
    let now = chrono::Local::now();
    use chrono::Datelike;
    ui.set_op_cal_year(now.year());
    ui.set_op_cal_month(now.month() as i32);
    crate::calendars::update_op_cal(&ui);
    ui.set_acc_cal_year(now.year());
    ui.set_acc_cal_month(now.month() as i32);
    crate::calendars::update_acc_cal(&ui);
    ui.set_filter_cal_year(now.year());
    ui.set_filter_cal_month(now.month() as i32);
    crate::calendars::update_filter_cal(&ui);
    ui.set_report_cal_year(now.year());
    ui.set_report_cal_month(now.month() as i32);
    crate::calendars::update_report_cal(&ui);
    ui.set_fs_cal_year(now.year());
    ui.set_fs_cal_month(now.month() as i32);
    crate::filter_settings::update_fs_cal(&ui);
    ui.set_report_draft(ReportSettingsDraft::default());

    // Сообщения автоматических операций — по флажкам вкладки «Сообщения».
    let conn = crate::db::open_db()?;
    let mut notes: Vec<String> = Vec::new();
    if periodic_added > 0 && crate::params::get_bool(&conn, "gen.msg_periodic", true) {
        notes.push(format!("Добавлены периодические операции: {}.", periodic_added));
    }
    if interest_added > 0 && crate::params::get_bool(&conn, "gen.msg_accrual", true) {
        notes.push(format!("Начислены проценты по счетам: {}.", interest_added));
    }
    if debt_interest > 0 && crate::params::get_bool(&conn, "gen.msg_accrual", true) {
        notes.push(format!("Начислены проценты по долгам/ссудам: {}.", debt_interest));
    }
    if !debts_due.is_empty() && crate::params::get_bool(&conn, "gen.msg_debt_due", true) {
        let lines: Vec<String> = debts_due
            .iter()
            .take(5)
            .map(|(_, name, date, days)| {
                if *days < 0 {
                    format!("{} — {} (просрочен на {} дн.)", name, date, -days)
                } else {
                    format!("{} — {} (через {} дн.)", name, date, days)
                }
            })
            .collect();
        notes.push(format!("Приближается срок возврата:\n{}", lines.join("\n")));
    }
    drop(conn);
    if !notes.is_empty() {
        crate::menus::info_dialog(&ui, "Автоматическая операция", &notes.join("\n"));
    }
    Ok(())
}

/// Запускает окно программы.
pub fn run() {
    let ui = MainWindow::new();
    tauri::Builder::default()
        .manage(AppState { ui })
        .setup(|app| {
            crate::ui_ext::set_app(app.handle().clone());
            init(app).map_err(|e| e.to_string())?;
            Ok(())
        })
        .invoke_handler(register_commands!())
        .run(tauri::generate_context!())
        .expect("не удалось запустить Decart 2027");
}
