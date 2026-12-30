//! Guard-тест синхронизации контракта Rust ↔ TypeScript.
//!
//! Проверяет два инварианта, которые раньше держались только вручную:
//! 1. Ключи свойств окна: `PROP_KEYS` (макрос `ui_state!` в `state.rs`) совпадают
//!    с ключами `AppState` в `types.ts` и `initialState` в `api.ts`.
//! 2. DTO: структуры `state_types.rs` совпадают с интерфейсами `types.ts`
//!    по именам и набору полей (snake_case → camelCase, как `rename_all`).

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use decart_2027_lib::state::PROP_KEYS;

/// Каталог сгенерированных TS-файлов (`src/lib/generated`) относительно корня крейта.
fn generated_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../src/lib/generated")
}

fn read_generated(name: &str) -> String {
    let path = generated_dir().join(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("не читается {}: {e}", path.display()))
}

/// Имена полей TS-интерфейса из строк тела блока.
fn ts_fields(lines: &[&str]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for line in lines {
        let t = line.trim();
        if t.is_empty() || t.starts_with("//") || t.starts_with("/*") || t.starts_with('*') {
            continue;
        }
        let name = t.split([':', '?']).next().unwrap_or("").trim();
        if !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
        {
            out.insert(name.to_string());
        }
    }
    out
}

/// `snake_case` → `camelCase` (как `#[serde(rename_all = "camelCase")]`).
fn to_camel(s: &str) -> String {
    let mut out = String::new();
    for (i, part) in s.split('_').enumerate() {
        if i == 0 {
            out.push_str(part);
        } else {
            let mut chars = part.chars();
            if let Some(first) = chars.next() {
                out.extend(first.to_uppercase());
                out.push_str(chars.as_str());
            }
        }
    }
    out
}

/// Имена полей Rust-структуры из строк тела блока (в camelCase).
fn rust_fields(lines: &[&str]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for line in lines {
        let t = line.trim();
        if let Some(rest) = t.strip_prefix("pub ") {
            let name = rest.split(':').next().unwrap_or("").trim();
            let name = name.trim_start_matches("r#");
            if !name.is_empty() {
                out.insert(to_camel(name));
            }
        }
    }
    out
}

/// Интерфейсы `export interface Имя { ... }` из `types.ts`.
fn ts_interfaces(text: &str) -> Vec<(String, BTreeSet<String>)> {
    let mut out = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let t = line.trim();
        let Some(rest) = t.strip_prefix("export interface ") else {
            continue;
        };
        let name = rest.trim_end_matches('{').trim().to_string();
        let mut body = Vec::new();
        for l in lines.by_ref() {
            if l.starts_with('}') {
                break;
            }
            body.push(l);
        }
        out.push((name, ts_fields(&body)));
    }
    out
}

/// Объявления `export type Имя = { ... };` из `dto.ts` (генерация ts-rs).
fn ts_type_decls(text: &str) -> Vec<(String, BTreeSet<String>)> {
    let mut out = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let t = line.trim();
        let Some(rest) = t.strip_prefix("export type ") else {
            continue;
        };
        let Some(name) = rest.strip_suffix("= {") else {
            continue;
        };
        let name = name.trim().to_string();
        let mut body = Vec::new();
        for l in lines.by_ref() {
            if l.trim() == "};" {
                break;
            }
            body.push(l);
        }
        out.push((name, ts_fields(&body)));
    }
    out
}

/// Структуры `pub struct Имя { ... }` из `state_types.rs`.
fn rust_structs(text: &str) -> Vec<(String, BTreeSet<String>)> {
    let mut out = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        let t = line.trim();
        let Some(rest) = t.strip_prefix("pub struct ") else {
            continue;
        };
        let name = rest.trim_end_matches('{').trim().to_string();
        let mut body = Vec::new();
        for l in lines.by_ref() {
            if l.starts_with('}') {
                break;
            }
            body.push(l);
        }
        out.push((name, rust_fields(&body)));
    }
    out
}

/// Ключи верхнего уровня `initialState` из `api.ts`.
fn initial_state_keys(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut inside = false;
    for line in text.lines() {
        if !inside {
            if line.trim_start().starts_with("export const initialState") {
                inside = true;
            }
            continue;
        }
        if line.starts_with('}') {
            break;
        }
        // Ключи верхнего уровня — отступ ровно 2 пробела; вложенные объекты
        // записаны в одну строку и сюда не попадают.
        let Some(rest) = line.strip_prefix("  ") else {
            continue;
        };
        if rest.starts_with(' ') {
            continue;
        }
        let name = rest.split(':').next().unwrap_or("").trim();
        if !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
        {
            out.insert(name.to_string());
        }
    }
    out
}

fn diff(a: &BTreeSet<String>, b: &BTreeSet<String>) -> String {
    let only_a: Vec<&String> = a.difference(b).collect();
    let only_b: Vec<&String> = b.difference(a).collect();
    format!("только слева: {only_a:?}; только справа: {only_b:?}")
}

#[test]
fn prop_keys_sync_with_typescript() {
    let types_ts = read_generated("types.ts");
    let api_ts = read_generated("api.ts");

    // PROP_KEYS — без дублей.
    let prop_keys = PROP_KEYS
        .iter()
        .map(|k| k.to_string())
        .collect::<BTreeSet<String>>();
    assert_eq!(
        prop_keys.len(),
        PROP_KEYS.len(),
        "в PROP_KEYS есть повторяющиеся ключи"
    );

    let app_state = ts_interfaces(&types_ts)
        .into_iter()
        .find(|(name, _)| name == "AppState")
        .expect("в types.ts нет интерфейса AppState")
        .1;
    let initial = initial_state_keys(&api_ts);

    assert_eq!(
        prop_keys, app_state,
        "PROP_KEYS и AppState (types.ts) разошлись: {}",
        diff(&prop_keys, &app_state)
    );
    assert_eq!(
        prop_keys, initial,
        "PROP_KEYS и initialState (api.ts) разошлись: {}",
        diff(&prop_keys, &initial)
    );
}

#[test]
fn dto_structs_sync_with_typescript() {
    let rs_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/state_types.rs");
    let state_rs = fs::read_to_string(&rs_path)
        .unwrap_or_else(|e| panic!("не читается {}: {e}", rs_path.display()));
    let dto_ts = read_generated("dto.ts");

    let rust = rust_structs(&state_rs);
    let ts = ts_type_decls(&dto_ts);

    let rust_names: BTreeSet<String> = rust.iter().map(|(n, _)| n.clone()).collect();
    let ts_names: BTreeSet<String> = ts.iter().map(|(n, _)| n.clone()).collect();
    assert_eq!(
        rust_names, ts_names,
        "состав структур state_types.rs и dto.ts разошёлся: {}",
        diff(&rust_names, &ts_names)
    );

    for (name, rfields) in &rust {
        let (_, tfields) = ts
            .iter()
            .find(|(n, _)| n == name)
            .unwrap_or_else(|| panic!("в dto.ts нет типа {name}"));
        assert_eq!(
            rfields, tfields,
            "поля {name} разошлись (state_types.rs ↔ dto.ts): {}",
            diff(rfields, tfields)
        );
    }
}
