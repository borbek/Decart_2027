//! Резервное копирование базы.
//!
//! В «Декарт 98» при каждом запуске создавалась копия `DECART.BX`/`DECART.BXO`.
//! Здесь то же поведение: копия `<имя базы>.bak` рядом с открытой базой при
//! старте и по требованию из меню «Файл». Копия по требованию снимается через
//! `VACUUM INTO` — это согласованный снимок базы, а не копия файла
//! «на ходу». Автосохранение в исходном смысле не нужно: SQLite пишет
//! изменения сразу, промежуточного состояния в памяти нет.

use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::menus::info_dialog;
use crate::MainWindow;

// ---------- db_path ----------
/// Путь к рабочей базе (тот же, что использует `db::open_db`).
pub fn db_path() -> PathBuf {
    crate::db::db_path()
}

// ---------- backup_path ----------
/// Путь к резервной копии рядом с базой.
pub fn backup_path() -> PathBuf {
    db_path().with_extension("bak")
}

// ---------- snapshot_to ----------
/// Согласованный снимок базы в указанный путь через `VACUUM INTO`.
/// Существующая цель удаляется: `VACUUM INTO` не перезаписывает файл.
fn snapshot_to(target: &Path) -> Result<PathBuf, String> {
    let _ = std::fs::remove_file(target);
    let conn = Connection::open(db_path()).map_err(|e| format!("Не удалось открыть базу: {e}"))?;
    conn.execute("VACUUM INTO ?1", [target.to_string_lossy().to_string()])
        .map_err(|e| format!("Не удалось создать копию: {e}"))?;
    Ok(target.to_path_buf())
}

// ---------- backup_on_start ----------
/// Копия при запуске — аналог `DECART.BX`. Ошибки не показываются: сбой
/// резервного копирования не должен мешать работе. Снимок снимается через
/// `VACUUM INTO`, а не копированием файла, иначе при WAL копия была бы неполной.
pub fn backup_on_start() {
    let src = db_path();
    let dst = backup_path();
    if !src.exists() {
        return;
    }
    if let Ok(meta) = std::fs::metadata(&src)
        && meta.len() == 0
    {
        return;
    }
    let _ = snapshot_to(&dst);
}

// ---------- backup_snapshot ----------
/// Согласованный снимок базы через `VACUUM INTO`.
pub fn backup_snapshot(target: &Path) -> Result<PathBuf, String> {
    snapshot_to(target)
}

// ---------- backup_dialog ----------
/// Меню «Файл → Создать резервную копию…».
pub fn backup_dialog(ui: &MainWindow) {
    let default_name = backup_path()
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "decart_2027.bak".into());
    let Some(target) = rfd::FileDialog::new()
        .set_title("Резервная копия базы")
        .set_file_name(&default_name)
        .add_filter("Резервная копия", &["bak", "db"])
        .save_file()
    else {
        return;
    };
    match backup_snapshot(&target) {
        Ok(path) => info_dialog(
            ui,
            "Резервная копия",
            &format!("Копия создана:\n{}", path.display()),
        ),
        Err(e) => info_dialog(ui, "Резервная копия", &e),
    }
}
