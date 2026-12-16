//! Файл базы данных: создание новой базы, открытие существующей, показ пути.
//!
//! В «Декарт 98» рабочая база — отдельный файл (`DECART.DBF`/`DECART.FRS`),
//! который пользователь создаёт и открывает из меню «Файл». Здесь та же модель:
//! база — файл SQLite, выбранный через диалог сохранения/открытия. После
//! переключения <see `db::switch_db`> интерфейс перечитывает всё из нового
//! файла, а путь показывается в строке состояния.

use std::path::{Path, PathBuf};

use crate::db::{db_path, init_db, open_db, switch_db};
use crate::menus::info_dialog;
use crate::MainWindow;
use rusqlite::Connection;

/// Расширение файлов базы.
const DB_EXT: &str = "db";

/// Файл настроек запуска в рабочем каталоге: какая база открывалась последней.
const CONFIG_FILE: &str = "decart_2027.ini";

// ---------- config_path ----------
/// Рабочий каталог задаёт точка входа (каталог данных приложения), поэтому
/// настройки запуска лежат рядом с базой, а не рядом с исполняемым файлом.
fn config_path() -> PathBuf {
    std::env::current_dir()
        .map(|d| d.join(CONFIG_FILE))
        .unwrap_or_else(|_| PathBuf::from(CONFIG_FILE))
}

// ---------- remember ----------
/// Запоминает путь базы для следующего запуска (ошибки записи не мешают работе).
fn remember(path: &Path) {
    let body = format!("last_db={}\r\n", path.display());
    let _ = std::fs::write(config_path(), body);
}

// ---------- last_db ----------
/// Путь базы из настроек запуска, если файл существует.
fn last_db() -> Option<PathBuf> {
    let text = std::fs::read_to_string(config_path()).ok()?;
    let line = text.lines().find_map(|l| l.trim().strip_prefix("last_db="))?;
    let path = PathBuf::from(line.trim());
    path.is_file().then_some(path)
}

// ---------- restore_last_db ----------
/// Старт программы: открывает базу, с которой работали в прошлый раз.
/// Недоступный файл (удалён, перенесён) не мешает запуску — берётся база
/// по умолчанию.
pub fn restore_last_db() {
    let Some(path) = last_db() else { return };
    if paths_equal(&path, &db_path()) {
        return;
    }
    let _ = switch_db(&path);
}

// ---------- ensure_ext ----------
/// Дописывает расширение `.db`, если пользователь его не указал.
fn ensure_ext(path: PathBuf) -> PathBuf {
    match path.extension() {
        Some(_) => path,
        None => path.with_extension(DB_EXT),
    }
}

// ---------- db_title ----------
/// Подпись базы для строки состояния (полный путь).
pub fn db_title() -> String {
    db_path().display().to_string()
}

// ---------- set_title ----------
/// Показывает путь открытой базы в окне.
pub fn set_title(ui: &MainWindow) {
    ui.set_db_title(db_title().into());
}

// ---------- confirm_replace ----------
/// Подтверждение смены базы: несохранённый ввод теряется, работа
/// продолжается в другом файле. Возвращает false при отказе.
fn confirm_replace(title: &str, target: &Path) -> bool {
    rfd::MessageDialog::new()
        .set_title(title)
        .set_level(rfd::MessageLevel::Warning)
        .set_description(format!(
            "Текущая база будет закрыта:\n{}\n\nРабота продолжится с файлом:\n{}\n\nПродолжить?",
            db_path().display(),
            target.display()
        ))
        .set_buttons(rfd::MessageButtons::YesNo)
        .show()
        == rfd::MessageDialogResult::Yes
}

// ---------- open_path ----------
/// Переключает приложение на файл базы и обновляет интерфейс.
pub fn open_path(ui: &MainWindow, path: &Path) -> Result<(), String> {
    switch_db(path).map_err(|e| format!("Не удалось открыть базу {}: {e}", path.display()))?;
    remember(path);
    reload_ui(ui);
    Ok(())
}

// ---------- reload_ui ----------
/// Перечитывает всё содержимое новой базы в окно: параметры, меню, вкладки,
/// справочники, комбобоксы и таблицу операций.
fn reload_ui(ui: &MainWindow) {
    set_title(ui);
    crate::params::load_into_ui(ui);
    crate::menus::default_menus(ui);
    crate::ops::refresh_after_change(ui);
    if let Ok(conn) = open_db() {
        crate::refs::refresh_bookmarks(ui, &conn);
    }
}

// ---------- new_database ----------
/// «Файл → Новая база…»: путь к файлу выбирается диалогом сохранения,
/// при совпадении с открытой базой файл переинициализируется на месте.
pub fn new_database(ui: &MainWindow) {
    let title = "Новая база";
    let default_name = format!("decart_{}.db", chrono::Local::now().format("%Y_%m_%d"));
    let Some(target) = rfd::FileDialog::new()
        .set_title(title)
        .set_file_name(&default_name)
        .add_filter("База данных Декарт", &[DB_EXT])
        .save_file()
    else {
        return;
    };
    let target = ensure_ext(target);

    let exists = target.exists()
        && std::fs::metadata(&target).map(|m| m.len() > 0).unwrap_or(false);
    if exists
        && rfd::MessageDialog::new()
            .set_title(title)
            .set_level(rfd::MessageLevel::Warning)
            .set_description(format!("Файл уже существует:\n{}\n\nПерезаписать его новой пустой базой?", target.display()))
            .set_buttons(rfd::MessageButtons::YesNo)
            .show()
            != rfd::MessageDialogResult::Yes
    {
        return;
    }
    if !confirm_replace(title, &target) {
        return;
    }

    let result = (|| -> Result<(), String> {
        if paths_equal(&target, &db_path()) {
            reset_in_place(&target)?;
        } else {
            if exists {
                let _ = std::fs::remove_file(&target);
            }
            let _ = std::fs::remove_file(PathBuf::from(format!("{}-wal", target.display())));
            let _ = std::fs::remove_file(PathBuf::from(format!("{}-shm", target.display())));
            let conn = Connection::open(&target).map_err(|e| format!("Не удалось создать файл базы: {e}"))?;
            init_db(&conn).map_err(|e| format!("Не удалось создать структуру базы: {e}"))?;
            drop(conn);
        }
        open_path(ui, &target)
    })();

    match result {
        Ok(()) => info_dialog(ui, title, &format!("Создана новая база:\n{}", target.display())),
        Err(e) => info_dialog(ui, title, &e),
    }
}

// ---------- paths_equal ----------
/// Сравнение путей без учёта регистра и с разрешением `.`/`..`.
fn paths_equal(a: &Path, b: &Path) -> bool {
    let norm = |p: &Path| -> String {
        let abs = if p.is_absolute() {
            p.to_path_buf()
        } else {
            std::env::current_dir().map(|d| d.join(p)).unwrap_or_else(|_| p.to_path_buf())
        };
        std::fs::canonicalize(&abs)
            .unwrap_or(abs)
            .to_string_lossy()
            .to_lowercase()
    };
    norm(a) == norm(b)
}

// ---------- reset_in_place ----------
/// Переинициализирует открытую базу на месте: удаляет все таблицы и создаёт
/// схему заново. Соединения пула закрываются заранее, иначе WAL-файлы
/// держат старые данные.
fn reset_in_place(path: &Path) -> Result<(), String> {
    crate::db::close_all();
    let conn = Connection::open(path).map_err(|e| format!("Не удалось открыть базу: {e}"))?;
    conn.execute_batch("PRAGMA foreign_keys = OFF;").ok();
    let mut st = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' AND name NOT LIKE 'sqlite_%'")
        .map_err(|e| e.to_string())?;
    let names: Vec<String> = st
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(|e| e.to_string())?
        .flatten()
        .collect();
    drop(st);
    for name in names {
        let _ = conn.execute_batch(&format!("DROP TABLE IF EXISTS \"{}\";", name.replace('"', "\"\"")));
    }
    init_db(&conn).map_err(|e| format!("Не удалось создать структуру базы: {e}"))?;
    Ok(())
}

// ---------- open_database ----------
/// «Файл → Открыть базу…»: выбор существующего файла базы и переключение.
pub fn open_database(ui: &MainWindow) {
    let title = "Открыть базу";
    let Some(target) = rfd::FileDialog::new()
        .set_title(title)
        .add_filter("База данных Декарт", &[DB_EXT])
        .pick_file()
    else {
        return;
    };
    if !target.is_file() {
        info_dialog(ui, title, &format!("Файл не найден:\n{}", target.display()));
        return;
    }
    if !paths_equal(&target, &db_path()) {
        if !confirm_replace(title, &target) {
            return;
        }
    }
    match open_path(ui, &target) {
        Ok(()) => info_dialog(ui, title, &format!("Открыта база:\n{}", target.display())),
        Err(e) => info_dialog(ui, title, &e),
    }
}
