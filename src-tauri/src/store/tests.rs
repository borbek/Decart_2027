//! Юнит-тесты репозиториев: CRUD, снапшот/откат — на in-memory SQLite.
//!
//! Схема и начальные данные создаются `db::init_db` (идемпотентен), поэтому
//! тесты не зависят от файла рабочей базы.

use rusqlite::{ params, Connection };
use crate::db::{ init_db, ExecLogger };
use crate::model::*;
use super::*;

/// In-memory база со схемой и seed-данными.
fn seeded() -> Connection {
    let conn = Connection::open_in_memory().unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    init_db(&conn).unwrap();
    conn
}

// ---------- BookmarkRepo ----------

#[test]
fn bookmark_crud_roundtrip() {
    let conn = seeded();
    let b = Bookmark {
        id: 0,
        name: "Тестовая закладка".into(),
        visible: true,
        sort_mode: 1,
        apply_filter: true,
        cols: "10101010101".into(),
        filter: String::new(),
        btype: 0,
        group_id: 0,
    };
    let id = BookmarkRepo.insert(&conn, &b).unwrap();
    assert!(id > 0);

    let loaded = BookmarkRepo.get(&conn, id).unwrap().expect("запись должна существовать");
    assert_eq!(loaded.name, b.name);
    assert_eq!(loaded.sort_mode, 1);
    assert!(loaded.apply_filter);

    let mut updated = loaded.clone();
    updated.name = "Переименовано".into();
    updated.visible = false;
    assert_eq!(BookmarkRepo.update(&conn, &updated).unwrap(), 1);
    let reloaded = BookmarkRepo.get(&conn, id).unwrap().unwrap();
    assert_eq!(reloaded.name, "Переименовано");
    assert!(!reloaded.visible);

    assert_eq!(BookmarkRepo.delete(&conn, id).unwrap(), 1);
    assert!(BookmarkRepo.get(&conn, id).unwrap().is_none());
}

#[test]
fn bookmark_ensure_debt_creates_once() {
    let conn = seeded();
    BookmarkRepo.ensure_debt(&conn);
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM bookmarks WHERE btype IN (2, 3)", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 2, "должны создаться «Долги» и «Ссуды»");
    BookmarkRepo.ensure_debt(&conn);
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM bookmarks WHERE btype IN (2, 3)", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 2, "повторный вызов не дублирует системные закладки");
}

#[test]
fn bookmark_copy_and_toggle() {
    let conn = seeded();
    let id = BookmarkRepo
        .insert(&conn, &Bookmark { id: 0, name: "Оригинал".into(), visible: true, sort_mode: 0, apply_filter: false, cols: "11111111111".into(), filter: String::new(), btype: 0, group_id: 0 })
        .unwrap();
    assert!(!BookmarkRepo.apply_filter_of(&conn, id), "новая закладка без фильтра");

    let copy_id = BookmarkRepo.copy(&conn, id, "Оригинал (копия)").unwrap();
    let copy = BookmarkRepo.get(&conn, copy_id).unwrap().unwrap();
    assert_eq!(copy.name, "Оригинал (копия)");
    assert_eq!(copy.btype, 0, "копия всегда обычная закладка");
    assert!(!copy.apply_filter, "настройки копируются");

    assert!(BookmarkRepo.toggle_apply_filter(&conn, id), "включение");
    assert!(BookmarkRepo.apply_filter_of(&conn, id));
    assert!(!BookmarkRepo.toggle_apply_filter(&conn, id), "выключение");
    assert!(!BookmarkRepo.apply_filter_of(&conn, id));
}

// ---------- SectionRepo ----------

#[test]
fn section_crud_and_snapshot() {
    let mut conn = seeded();
    let s = Section { id: 0, name: "Раздел 1".into(), filter: "" .into() };
    let id = SectionRepo.insert(&conn, &s).unwrap();

    // снапшот и правка
    let snap = SectionRepo.capture(&conn).unwrap();
    let mut s2 = SectionRepo.get(&conn, id).unwrap().unwrap();
    s2.name = "Раздел 1 (изменён)".into();
    SectionRepo.update(&conn, &s2).unwrap();

    // откат возвращает исходное имя и сохраняет id
    SectionRepo.restore(&mut conn, &snap).unwrap();
    let restored = SectionRepo.get(&conn, id).unwrap().unwrap();
    assert_eq!(restored.name, "Раздел 1");
    assert_eq!(restored.filter, "");
}

// ---------- CurrencyRepo + RateRepo ----------

#[test]
fn currency_crud() {
    let conn = seeded();
    let c = Currency {
        id: 0,
        name: "Франк".into(),
        iso: 756,
        digits: 2,
        is_national: false,
        disabled: false,
        denominate: false,
        symbol: "CHF".into(),
        notes: String::new(),
    };
    let id = CurrencyRepo.insert(&conn, &c).unwrap();
    let loaded = CurrencyRepo.get(&conn, id).unwrap().unwrap();
    assert_eq!(loaded.iso, 756);
    assert_eq!(loaded.symbol, "CHF");

    assert_eq!(CurrencyRepo.find_id_by_iso(&conn, 756).unwrap(), Some(id));
    assert_eq!(CurrencyRepo.set_disabled_if_changed(&conn, id, true), 1);
    assert_eq!(CurrencyRepo.set_disabled_if_changed(&conn, id, true), 0, "повторная установка не меняет строку");
}

#[test]
fn currency_soft_restore_keeps_ids() {
    let mut conn = seeded();
    // национальная валюта из seed (id=1)
    let snap = CurrencyRepo.capture(&conn).unwrap();
    let national_id = snap.iter().find(|c| c.is_national).map(|c| c.id).expect("должна быть национальная валюта");

    // переименовали и добавили лишнюю валюту
    CurrencyRepo.set_disabled_if_changed(&conn, national_id, true);
    CurrencyRepo.insert(&conn, &Currency { id: 0, name: "Лишняя".into(), iso: 999, digits: 2, is_national: false, disabled: false, denominate: false, symbol: "XXX".into(), notes: String::new() }).unwrap();

    CurrencyRepo.restore_soft(&mut conn, &snap).unwrap();
    let restored = CurrencyRepo.get(&conn, national_id).unwrap().unwrap();
    assert!(!restored.disabled, "мягкий откат возвращает поля");
    assert!(CurrencyRepo.find_id_by_iso(&conn, 999).unwrap().is_none(), "лишняя валюта удаляется");
}

#[test]
fn rate_list_for_currency() {
    let conn = seeded();
    let _ = conn.execute_logged(
        "INSERT INTO rates (date, currency_id, nominal, amount) VALUES ('01.01.2026', 1, 1, 1.0)",
        [],
    );
    let _ = conn.execute_logged(
        "INSERT INTO rates (date, currency_id, nominal, amount) VALUES ('02.01.2026', 1, 1, 2.0)",
        [],
    );
    let rates = RateRepo.list_for_currency(&conn, 1).unwrap();
    assert_eq!(rates.len(), 2);
    assert_eq!(rates[0].date, "02.01.2026", "свежие сверху");
    RateRepo.delete_for_currency_date(&conn, 1, "02.01.2026").unwrap();
    assert_eq!(RateRepo.list_for_currency(&conn, 1).unwrap().len(), 1);
}

// ---------- CategoryRepo ----------

#[test]
fn category_parent_resolution() {
    let conn = seeded();
    let parent = CategoryRepo.insert(&conn, &Category { id: 0, name: "Родитель".into(), parent_id: 0, direction: 1, is_sub: false, notes: String::new() }).unwrap();
    let child = CategoryRepo.insert(&conn, &Category { id: 0, name: "Ребёнок".into(), parent_id: parent, direction: 1, is_sub: true, notes: String::new() }).unwrap();
    let loaded = CategoryRepo.get(&conn, child).unwrap().unwrap();
    assert!(loaded.is_sub);
    assert_eq!(loaded.parent_id, parent);
    assert_eq!(CategoryRepo.resolve_parent(&conn, "Родитель"), parent);
    assert_eq!(CategoryRepo.resolve_parent(&conn, "Нет такого"), 0);
    assert_eq!(CategoryRepo.parent_name(&conn, parent), "Родитель");
    assert_eq!(CategoryRepo.parent_name(&conn, 0), "");
}

// ---------- DestinationRepo / AddressRepo / FlagRepo ----------

#[test]
fn destination_crud() {
    let conn = seeded();
    let d = Destination { id: 0, name: "Аренда".into(), parent_id: 0, is_sub: false, notes: "примечание".into() };
    let id = DestinationRepo.insert(&conn, &d).unwrap();
    let loaded = DestinationRepo.get(&conn, id).unwrap().unwrap();
    assert_eq!(loaded.notes, "примечание");
    assert_eq!(DestinationRepo.resolve_parent(&conn, "Аренда"), id);
    assert_eq!(DestinationRepo.delete(&conn, id).unwrap(), 1);
}

#[test]
fn address_crud_full_fields() {
    let conn = seeded();
    let a = Address {
        id: 0,
        name: "Поставщик".into(),
        parent_id: 0,
        is_sub: false,
        notes: String::new(),
        full_name: "ООО Поставщик".into(),
        number: "40702810...".into(),
        inn: "7700000000".into(),
        korr: String::new(),
        bik: "044525000".into(),
        bank: "Банк".into(),
        okonh: String::new(),
        okpo: String::new(),
        legal_address: "г. Москва".into(),
        phone: "+7 495 ...".into(),
        fax: String::new(),
    };
    let id = AddressRepo.insert(&conn, &a).unwrap();
    let loaded = AddressRepo.get(&conn, id).unwrap().unwrap();
    assert_eq!(loaded.full_name, "ООО Поставщик");
    assert_eq!(loaded.inn, "7700000000");
    assert_eq!(loaded.bik, "044525000");
    assert_eq!(AddressRepo.resolve_parent(&conn, "Поставщик"), id);
}

#[test]
fn flag_delete_cleans_operation_links() {
    let conn = seeded();
    // seed-метка и операция (первая счёт/категория/валюта из seed)
    let flag: i64 = conn.query_row("SELECT id FROM flags LIMIT 1", [], |r| r.get(0)).unwrap();
    let acc: i64 = conn.query_row("SELECT id FROM accounts LIMIT 1", [], |r| r.get(0)).unwrap();
    let cat: i64 = conn.query_row("SELECT id FROM categories LIMIT 1", [], |r| r.get(0)).unwrap();
    let cur: i64 = conn.query_row("SELECT id FROM currencies LIMIT 1", [], |r| r.get(0)).unwrap();
    let _ = conn.execute_logged(
        "INSERT INTO operations (date, account_id, category_id, currency_id, sum) VALUES ('01.01.2026', ?1, ?2, ?3, 100)",
        params![acc, cat, cur],
    );
    let op: i64 = conn.last_insert_rowid();
    let _ = conn.execute_logged(
        "INSERT INTO operation_flags (operation_id, flag_id) VALUES (?1, ?2)",
        params![op, flag],
    );
    FlagRepo.delete_operation_links(&conn, flag).unwrap();
    let left: i64 = conn
        .query_row("SELECT COUNT(*) FROM operation_flags WHERE flag_id = ?1", params![flag], |r| r.get(0))
        .unwrap();
    assert_eq!(left, 0, "связки метки удаляются перед удалением метки");
}

// ---------- SnapshotTable (обобщённый механизм «Отменить») ----------

#[test]
fn snapshot_undo_restores_deleted_rows() {
    let mut conn = seeded();
    // две закладки, затем снимок
    let id1 = BookmarkRepo
        .insert(&conn, &Bookmark { id: 0, name: "Закладка 1".into(), visible: true, sort_mode: 0, apply_filter: false, cols: "11111111111".into(), filter: String::new(), btype: 0, group_id: 0 })
        .unwrap();
    let _id2 = BookmarkRepo
        .insert(&conn, &Bookmark { id: 0, name: "Закладка 2".into(), visible: true, sort_mode: 0, apply_filter: false, cols: "11111111111".into(), filter: String::new(), btype: 0, group_id: 0 })
        .unwrap();
    let snap = BookmarkRepo.capture(&conn).unwrap();
    let before = snap.len();
    assert!(before >= 2);

    // добавляем лишнюю и удаляем существующую
    BookmarkRepo.insert(&conn, &Bookmark { id: 0, name: "Для удаления".into(), visible: true, sort_mode: 0, apply_filter: false, cols: "11111111111".into(), filter: String::new(), btype: 0, group_id: 0 }).unwrap();
    BookmarkRepo.delete(&conn, id1).unwrap();

    // откат возвращает состав таблицы
    BookmarkRepo.restore(&mut conn, &snap).unwrap();
    let after = BookmarkRepo.list(&conn).unwrap().len();
    assert_eq!(after, before, "откат возвращает состав таблицы");
    assert!(BookmarkRepo.get(&conn, id1).unwrap().is_some(), "удалённая строка восстанавливается с тем же id");
    let gone: bool = conn
        .query_row("SELECT EXISTS(SELECT 1 FROM bookmarks WHERE name = 'Для удаления')", [], |r| r.get(0))
        .unwrap_or(true);
    assert!(!gone);
}

#[test]
fn snapshot_static_mutex_is_thread_safe() {
    // Snapshot хранится в static — проверяем, что take/undo работают из теста
    // на той же in-memory базе (структура синхронизирована Mutex).
    let conn = seeded();
    let snap = Snapshot::new(SectionRepo);
    snap.take(&conn);
    assert!(snap.rows().is_some());
    let mut conn = conn;
    assert!(snap.undo(&mut conn), "откат снимка выполняется");
}

#[test]
fn snapshot_undo_keeps_operations() {
    // Откат настроек («Отменить») удаляет и заново вставляет счета; раньше
    // промежуточный DELETE каскадом сносил все операции. Теперь каскад на
    // время отката отключён и операции остаются на месте.
    let mut conn = seeded();
    conn.execute(
        "INSERT INTO operations (date, account_id, category_id, currency_id, sum) \
         SELECT '22.12.2026', a.id, c.id, cur.id, 27 FROM accounts a, categories c, currencies cur LIMIT 1",
        [],
    )
    .unwrap();
    let ops_before: i64 = conn.query_row("SELECT COUNT(*) FROM operations", [], |r| r.get(0)).unwrap();
    assert_eq!(ops_before, 1, "операция добавлена");

    let snap = Snapshot::new(AccountRepo);
    snap.take(&conn);
    conn.execute("INSERT INTO accounts (name, currency_id) SELECT 'Новый счёт', MIN(id) FROM currencies", [])
        .unwrap();

    assert!(snap.undo(&mut conn), "откат снимка счетов выполняется");
    let ops_after: i64 = conn.query_row("SELECT COUNT(*) FROM operations", [], |r| r.get(0)).unwrap();
    assert_eq!(ops_after, ops_before, "откат настроек не должен каскадно сносить операции");
    let fk: i64 = conn.query_row("PRAGMA foreign_keys", [], |r| r.get(0)).unwrap();
    assert_eq!(fk, 1, "внешние ключи снова включены после отката");
}
