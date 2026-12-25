//! Guard-тест: SQL-запросы должны жить только в слое хранения
//! (`src/store/`) и в инфраструктуре базы (`db.rs`, `database.rs`,
//! `backup.rs`). Модули интерфейса и сервисов обращаются к данным через
//! `store`, чтобы запросы не расползались по коду снова.

use std::fs;
use std::path::Path;

fn is_allowed(rel: &str) -> bool {
    rel.starts_with("store/")
        || matches!(rel, "db.rs" | "database.rs" | "backup.rs")
}

fn has_sql(line: &str) -> bool {
    ["SELECT ", "INSERT INTO", "INSERT OR IGNORE", "DELETE FROM", "UPDATE ",
     "CREATE TABLE", "ALTER TABLE", "PRAGMA ", "VACUUM INTO", "DROP TABLE"]
        .iter()
        .any(|kw| line.contains(kw))
}

fn visit(root: &Path, dir: &Path, offenders: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            visit(root, &path, offenders);
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let rel = path
            .strip_prefix(root)
            .unwrap_or(&path)
            .to_string_lossy()
            .replace('\\', "/");
        if is_allowed(&rel) {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else { continue };
        for (i, line) in text.lines().enumerate() {
            let t = line.trim();
            // тестовые модули в конце файла содержат SQL-подготовку и исключены
            if t == "#[cfg(test)]" {
                break;
            }
            if t.starts_with("//") {
                continue;
            }
            if has_sql(line) {
                offenders.push(format!("{rel}:{}: {}", i + 1, t));
            }
        }
    }
}

#[test]
fn sql_only_in_store_and_db_infrastructure() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut offenders = Vec::new();
    visit(&src, &src, &mut offenders);
    assert!(
        offenders.is_empty(),
        "SQL вне слоя хранения (перенести в src/store/):\n{}",
        offenders.join("\n")
    );
}
