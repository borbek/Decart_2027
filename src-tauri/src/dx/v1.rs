//! Разбор старого формата v1 (.DX с маркерными записями FC 53 57 3D).
//!
//! Порт основной логики `convertV1` из Go-референса `decart2sqlite`:
//! маркерные записи, справочник (inline-классы + объекты), валюты и операции.
//! Диагностические таблицы Go-утилиты (records/pages/slots) здесь не нужны.

use std::collections::HashSet;

use super::models::*;
use super::{cp1251, f64le, printable, read_formula, read_version, u16, u32};

/// Маркер записи v1.
const MARKER: [u8; 4] = [0xFC, 0x53, 0x57, 0x3D];
/// Начало области данных.
const SCHEMA_END: usize = 0x12C00;
/// Большая «словарная» запись.
const REC1_OFF: usize = 0x2B73;
const REC1_END: usize = 0x129ED;
// ---------- find ----------
fn find(buf: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() || buf.len() < needle.len() {
        return None;
    }
    let last = buf.len() - needle.len();
    (from..=last).find(|&i| &buf[i..i + needle.len()] == needle)
}

// ---------- Rec ----------
/// Маркерная запись: тип и данные между заголовком и следующей записью.
struct Rec {
    typ: [u8; 4],
    data_from: usize,
    end: usize,
}

// ---------- find_recs ----------
fn find_recs(p: &[u8]) -> Vec<Rec> {
    let mut offs = Vec::new();
    let mut pos = 0usize;
    while let Some(i) = find(p, &MARKER, pos) {
        if i + 8 > p.len() {
            break;
        }
        offs.push(i);
        pos = i + 4;
    }
    let mut out = Vec::with_capacity(offs.len());
    for (k, &off) in offs.iter().enumerate() {
        let end = offs.get(k + 1).copied().unwrap_or(p.len());
        let mut typ = [0u8; 4];
        typ.copy_from_slice(&p[off + 4..off + 8]);
        out.push(Rec { typ, data_from: off + 8, end });
    }
    out
}

// ---------- parse_currencies ----------
/// Валюты: записи `[id][04 80][id]…` и первая inline-класс-запись CDataCurrency.
fn parse_currencies(p: &[u8], start: usize, end: usize, db: &mut DecartDb) {
    let end = end.min(p.len());
    if start >= end {
        return;
    }
    let mut starts: Vec<usize> = Vec::new();
    let mut needle = vec![0xFF, 0xFF, 0x00, 0x00, 0x0D, 0x00];
    needle.extend_from_slice(b"CDataCurrency");
    if let Some(m) = find(&p[start..end], &needle, 0)
        && m >= 4
    {
        starts.push(start + m - 4);
    }
    let mut i = start;
    while i + 10 <= end {
        if p[i + 4] == 0x04 && p[i + 5] == 0x80 && p[i..i + 4] == p[i + 6..i + 10] {
            starts.push(i);
            i += 9;
        }
        i += 1;
    }
    starts.sort_unstable();

    for (idx, &o) in starts.iter().enumerate() {
        let e = starts.get(idx + 1).copied().unwrap_or(end).min(end);
        if o + 32 > e {
            continue;
        }
        let (ln, nm_start) = if p[o + 4] == 0x04 && p[o + 5] == 0x80 {
            (p[o + 14] as usize, o + 15)
        } else {
            (p[o + 31] as usize, o + 32)
        };
        let name = if ln >= 1 && nm_start + ln <= e && printable(&p[nm_start..nm_start + ln]) {
            cp1251(&p[nm_start..nm_start + ln])
        } else {
            String::new()
        };
        let (mut iso, mut digits, mut national) = (0u32, 0u32, 0u32);
        let mut k = o + 30;
        while k + 12 <= e {
            if p[k + 4] == 0x02
                && p[k + 5] == 0
                && p[k + 6] == 0
                && p[k + 7] == 0
                && (p[k + 8] == 0 || p[k + 8] == 1)
                && p[k + 9] == 0
                && p[k + 10] == 0
                && p[k + 11] == 0
            {
                let v = u32(&p[k..]);
                if v > 0 && v < 1000 {
                    iso = v;
                    digits = u32(&p[k + 4..]);
                    national = u32(&p[k + 8..]);
                }
            }
            k += 1;
        }
        db.currencies.push(Currency {
            id: u32(&p[o..]),
            name,
            iso,
            digits,
            national,
            off: o,
            raw: p[o..e].to_vec(),
        });
    }
}

// ---------- parse_rates ----------
/// Курсы валют: первая запись 24 б сразу после класса `CDataCurrencyRate`
/// (после 4 байт дублированного id класса), далее 34-б записи с тегом 05 80.
fn parse_rates(p: &[u8], db: &mut DecartDb) {
    let needle = b"CDataCurrencyRate";
    let Some(rel) = find(p, needle, 0) else { return };
    let start = rel + needle.len() + 4;
    if start + 24 > p.len() {
        return;
    }
    let mut o = start;
    db.rates.push(CurrencyRate {
        currency_id: u32(&p[o..o + 4]),
        date_raw: u32(&p[o + 4..o + 8]),
        national: f64le(&p[o + 8..o + 16]),
        foreign_in: f64le(&p[o + 16..o + 24]),
        off: o,
        raw: p[o..o + 24].to_vec(),
    });
    o += 24;
    while o + 34 <= p.len() {
        if p[o + 4] == 0x05 && p[o + 5] == 0x80 && p[o..o + 4] == p[o + 6..o + 10] {
            db.rates.push(CurrencyRate {
                currency_id: u32(&p[o + 10..o + 14]),
                date_raw: u32(&p[o + 14..o + 18]),
                national: f64le(&p[o + 18..o + 26]),
                foreign_in: f64le(&p[o + 26..o + 34]),
                off: o,
                raw: p[o..o + 34].to_vec(),
            });
            o += 34;
        } else {
            break;
        }
    }
}

// ---------- parse_accounts_v1 ----------
/// Счета v1: записи `[id][02 80][id][parent][len][name]` по всему файлу
/// (они лежат вне большой словарной записи) и первый объект класса
/// `CDataCardAccount` сразу после имени класса.
fn parse_accounts_v1(p: &[u8], db: &mut DecartDb) {
    let push_account = |db: &mut DecartDb, id: u32, parent: u32, name: String| {
        if !db.accounts.iter().any(|a| a.id == id) {
            db.accounts.push(Account {
                id,
                name,
                tag: 2,
                parent_id: if parent == id { 0 } else { parent },
                ..Default::default()
            });
        }
    };

    let mut i = 0usize;
    while i + 15 <= p.len() {
        if p[i + 4] == 0x02 && p[i + 5] == 0x80 && p[i..i + 4] == p[i + 6..i + 10] {
            let ln = p[i + 14] as usize;
            if ln >= 1 && ln <= 120 && i + 15 + ln <= p.len() && printable(&p[i + 15..i + 15 + ln]) {
                let id = u32(&p[i..i + 4]);
                let parent = u32(&p[i + 10..i + 14]);
                let name = cp1251(&p[i + 15..i + 15 + ln]);
                push_account(db, id, parent, name);
                i += 14 + ln;
                continue;
            }
        }
        i += 1;
    }

    let needle = b"CDataCardAccount";
    let mut idx = 0usize;
    while let Some(rel) = find(p, needle, idx) {
        let obj = rel + needle.len();
        if obj + 9 <= p.len() {
            let id = u32(&p[obj..obj + 4]);
            let parent = u32(&p[obj + 4..obj + 8]);
            let ln = p[obj + 8] as usize;
            if ln >= 1 && ln <= 120 && obj + 9 + ln <= p.len() && printable(&p[obj + 9..obj + 9 + ln]) {
                let name = cp1251(&p[obj + 9..obj + 9 + ln]);
                push_account(db, id, parent, name);
            }
        }
        idx = rel + 1;
    }
}

// ---------- class_kind ----------
/// Куда отнести объект словаря по имени класса.
fn class_kind(name: &str) -> Option<&'static str> {
    let n = name.to_lowercase();
    if n.contains("account") {
        Some("account")
    } else if n.contains("category") {
        Some("category")
    } else if n.contains("address") {
        Some("address")
    } else if n.contains("destination") {
        Some("destination")
    } else if n.contains("flag") {
        Some("flag")
    } else {
        None
    }
}

// ---------- parse_dictionary ----------
/// Объекты справочника внутри большой записи: имя класса + `[id][tag 80][id]…`.
fn parse_dictionary(p: &[u8], db: &mut DecartDb) {
    let from = REC1_OFF + 8;
    let to = REC1_END.min(p.len());
    if from >= to {
        return;
    }
    let body = &p[from..to];
    let mut class: Option<String> = None;
    let mut seen: HashSet<(u32, &'static str)> = HashSet::new();
    let mut i = 0usize;
    while i + 15 <= body.len() {
        if body[i..i + 4] == [0xFF, 0xFF, 0x00, 0x00] && i >= 4 {
            let ln = u16(&body[i + 4..]) as usize;
            if ln >= 2 && i + 6 + ln <= body.len() && printable(&body[i + 6..i + 6 + ln]) {
                let name = cp1251(&body[i + 6..i + 6 + ln]);
                db.classes.push(Class { id: u32(&body[i - 4..]), name: name.clone(), off: from + i });
                // Первый объект inline-класса категории идёт без тега:
                // [id][parent_id][len][name].
                if name == "CDataCategory" {
                    let obj = i + 6 + ln;
                    if obj + 9 <= body.len() {
                        let cln = body[obj + 8] as usize;
                        if cln >= 1 && obj + 9 + cln <= body.len() && printable(&body[obj + 9..obj + 9 + cln]) {
                            let id = u32(&body[obj..]);
                            let parent = u32(&body[obj + 4..]);
                            if seen.insert((id, "category")) {
                                db.categories.push(Category {
                                    id,
                                    parent_id: if parent == id { 0 } else { parent },
                                    name: cp1251(&body[obj + 9..obj + 9 + cln]),
                                    off: from + obj,
                                    ..Default::default()
                                });
                            }
                        }
                    }
                }
                class = Some(name);
            }
            i += 1;
            continue;
        }
        let tag = body[i + 4];
        if body[i + 5] == 0x80
            && (1..=8).contains(&tag)
            && body[i + 6..i + 10] == body[i..i + 4]
        {
            let ln = body[i + 14] as usize;
            if ln >= 1 && i + 15 + ln <= body.len() && printable(&body[i + 15..i + 15 + ln]) {
                let name = cp1251(&body[i + 15..i + 15 + ln]);
                let id = u32(&body[i..]);
                let parent = u32(&body[i + 10..]);
                let kind = class.as_deref().and_then(class_kind);
                match kind {
                    Some("account") if seen.insert((id, "account")) && !db.accounts.iter().any(|a| a.id == id) => db.accounts.push(Account {
                        id,
                        name,
                        tag: 2,
                        ..Default::default()
                    }),
                    Some("category") if seen.insert((id, "category")) => db.categories.push(Category {
                        id,
                        parent_id: if parent == id { 0 } else { parent },
                        name,
                        ..Default::default()
                    }),
                    Some("address") if seen.insert((id, "address")) => db.addresses.push(Address {
                        id,
                        name,
                        ..Default::default()
                    }),
                    Some("destination") if seen.insert((id, "destination")) => db.destinations.push(Destination {
                        id,
                        name,
                        ..Default::default()
                    }),
                    Some("flag") if seen.insert((id, "flag")) => db.flags.push(Flag {
                        id,
                        name,
                        ..Default::default()
                    }),
                    _ => {}
                }
                i += 14 + ln;
                continue;
            }
        }
        i += 1;
    }
}

// ---------- parse_operations ----------
/// Строки записи операции: после фиксированной части идут 8 служебных байт,
/// затем `[len][содержание]` и сразу `[len][примечание]` (пустая строка — len 0).
fn parse_op_strings(p: &[u8], from: usize, end: usize) -> (String, String) {
    let mut contents = String::new();
    let mut notes = String::new();
    if from >= end {
        return (contents, notes);
    }
    let l1 = p[from] as usize;
    let s1 = from + 1;
    let mut next = s1 + l1;
    if l1 > 0 && l1 <= 120 && next <= end && printable(&p[s1..next]) {
        contents = cp1251(&p[s1..next]);
    }
    if next < end {
        let l2 = p[next] as usize;
        let s2 = next + 1;
        next = s2 + l2;
        if l2 > 0 && l2 <= 120 && next <= end && printable(&p[s2..next]) {
            notes = cp1251(&p[s2..next]);
        }
    }
    (contents, notes)
}

/// Операции v1 лежат в нескольких местах файла, а не только в жёсткой зоне:
/// основной тег `0B 80` (DECART.DX), в DECART4.DX — `0C 80`, плюс первый
/// объект сразу после inline-класса `CDataOperation`. Пустые записи-заглушки
/// (нулевая категория и нулевая сумма) пропускаем, как и в эталонных `.DXT`.
fn parse_operations(p: &[u8], db: &mut DecartDb) {
    let accs: HashSet<u32> = db.accounts.iter().map(|a| a.id).collect();
    let mut starts: Vec<usize> = Vec::new();
    let mut i = 0usize;
    while i + 42 <= p.len() {
        if p[i + 5] == 0x80
            && (p[i + 4] == 0x0B || p[i + 4] == 0x0C)
            && p[i..i + 4] == p[i + 6..i + 10]
        {
            let acc = u32(&p[i + 10..i + 14]);
            let cat = u32(&p[i + 22..i + 26]);
            let money = f64le(&p[i + 30..i + 38]);
            let date = u32(&p[i + 38..i + 42]);
            if acc != 0
                && accs.contains(&acc)
                && (600_000_000..=4_000_000_000).contains(&date)
                && !(cat == 0 && money == 0.0)
            {
                starts.push(i);
                i += 10;
                continue;
            }
        }
        i += 1;
    }
    starts.sort_unstable();
    let known: HashSet<u32> = starts.iter().map(|&o| u32(&p[o..o + 4])).collect();

    for (idx, &o) in starts.iter().enumerate() {
        let end = starts.get(idx + 1).copied().unwrap_or(p.len());
        if o + 42 > end {
            continue;
        }
        let id = u32(&p[o..]);
        let money = f64le(&p[o + 30..]);
        let date_raw = u32(&p[o + 38..]);
        let acc = u32(&p[o + 10..]);
        let addr = u32(&p[o + 18..]);
        let cat = u32(&p[o + 22..]);
        let dest = u32(&p[o + 26..]);
        let (contents, notes) = parse_op_strings(p, o + 50, end);
        let mut parent = if idx + 1 < starts.len() && end >= o + 101 {
            u32(&p[end - 101..])
        } else {
            id
        };
        if parent == 0 || !known.contains(&parent) {
            parent = id;
        }
        if db.operations.iter().any(|op| op.id == id) {
            continue;
        }
        db.operations.push(Operation {
            id,
            parent_id: parent,
            account_id: acc,
            address_id: addr,
            category_id: cat,
            destination_id: dest,
            money,
            date_raw,
            contents,
            notes,
            ..Default::default()
        });
    }

    // Первый объект класса CDataOperation (без тега):
    // [id][acc][card][addr][cat][dest][sum f64][date u32]…
    let needle = b"CDataOperation";
    let mut pos = 0usize;
    while let Some(rel) = find(p, needle, pos) {
        let obj = rel + needle.len();
        pos = rel + 1;
        if obj + 36 > p.len() {
            continue;
        }
        let id = u32(&p[obj..]);
        let acc = u32(&p[obj + 4..]);
        let cat = u32(&p[obj + 16..]);
        let money = f64le(&p[obj + 24..]);
        let date = u32(&p[obj + 32..]);
        if acc == 0
            || !accs.contains(&acc)
            || !(600_000_000..=4_000_000_000).contains(&date)
            || (cat == 0 && money == 0.0)
            || db.operations.iter().any(|op| op.id == id)
        {
            continue;
        }
        let end = (obj + 165).min(p.len());
        let (contents, notes) = parse_op_strings(p, obj + 44, end);
        db.operations.push(Operation {
            id,
            parent_id: id,
            account_id: acc,
            card_id: u32(&p[obj + 8..]),
            address_id: u32(&p[obj + 12..]),
            category_id: cat,
            destination_id: u32(&p[obj + 20..]),
            money,
            date_raw: date,
            contents,
            notes,
            ..Default::default()
        });
    }
}

// ---------- field_name ----------
/// Проверенные имена счётов v1 (ключи — 4 байта как в файле).
const FIELD_NAMES: [([u8; 4], &str); 21] = [
    ([0x7A, 0x18, 0xBF, 0x05], "211 1 е"),
    ([0x75, 0x28, 0x8C, 0x7E], "19 T E"),
    ([0x8B, 0x06, 0x21, 0x1A], "Вклад Катя $ Моск"),
    ([0x89, 0x6C, 0x2F, 0x70], "рур"),
    ([0x37, 0x76, 0xD4, 0x60], "Долги"),
    ([0x06, 0x61, 0x55, 0x4C], "Наличные"),
    ([0x13, 0x4E, 0x94, 0x0B], "Брунато"),
    ([0xAB, 0x23, 0x15, 0x14], "Моском я €"),
    ([0xA4, 0x56, 0x8D, 0x38], "19 Т рур"),
    ([0x5A, 0x61, 0xB1, 0x13], "ЮНИКРЕДИТ"),
    ([0x13, 0x49, 0x56, 0x4C], "Ссуды"),
    ([0xF3, 0x13, 0x04, 0x21], "Дербенев"),
    ([0x77, 0x16, 0xC1, 0x4F], "Все данные"),
    ([0x12, 0x28, 0xAF, 0x12], "Лонгасы"),
    ([0x31, 0x6E, 0x4E, 0x5D], "Евро"),
    ([0x22, 0x19, 0xA8, 0x36], "Рубли"),
    ([0x97, 0x43, 0x89, 0x13], "Вклад Я рур 2014"),
    ([0x45, 0x16, 0xFD, 0x6D], "Вклад Катя Евро Моск"),
    ([0x4E, 0x05, 0xBE, 0x09], "Наличные"),
    ([0xC2, 0x34, 0x93, 0x2A], "Моском я $"),
    ([0xA1, 0x77, 0x9F, 0x6C], "19 Т $"),
];

fn field_name(key: &[u8]) -> Option<&'static str> {
    FIELD_NAMES.iter().find(|(k, _)| k == key).map(|(_, n)| *n)
}

// ---------- parse_pages ----------
/// Страницы данных: счета (`[field][0E 80]…`) и справочники по секциям
/// 1 — категории, 2 — адреса, 3 — назначения, 4 — метки.
fn parse_pages(p: &[u8], db: &mut DecartDb) {
    let mut acc_ids: HashSet<u32> = db.accounts.iter().map(|a| a.id).collect();
    let mut cat_ids: HashSet<u32> = db.categories.iter().map(|c| c.id).collect();
    let mut addr_ids: HashSet<u32> = db.addresses.iter().map(|a| a.id).collect();
    let mut dst_ids: HashSet<u32> = db.destinations.iter().map(|d| d.id).collect();
    let mut flag_ids: HashSet<u32> = db.flags.iter().map(|f| f.id).collect();

    for r in find_recs(p) {
        if r.typ != [0x5A, 0x61, 0xB1, 0x13] {
            continue;
        }
        let body = &p[r.data_from..r.end];
        let mut o = 0usize;
        for si in 0..4 {
            if o + 4 > body.len() {
                break;
            }
            let cnt = u32(&body[o..]) as usize;
            if cnt == 0 || cnt > 5000 || o + 4 + cnt * 18 > body.len() {
                break;
            }
            for k in 0..cnt {
                let s = &body[o + 4 + k * 18..o + 4 + k * 18 + 18];
                if s[4] != 0x0F || s[5] != 0x80 {
                    continue;
                }
                let id = u32(&s[0..4]);
                match si {
                    0 => {
                        if cat_ids.insert(id) {
                            db.categories.push(Category { id, name: format!("Категория {id}"), ..Default::default() });
                        }
                    }
                    1 => {
                        if addr_ids.insert(id) {
                            db.addresses.push(Address { id, name: format!("Адрес {id}"), ..Default::default() });
                        }
                    }
                    2 => {
                        if dst_ids.insert(id) {
                            db.destinations.push(Destination { id, name: format!("Назначение {id}"), ..Default::default() });
                        }
                    }
                    _ => {
                        if flag_ids.insert(id) {
                            db.flags.push(Flag { id, name: format!("Метка {id}"), ..Default::default() });
                        }
                    }
                }
            }
            o += 4 + cnt * 18;
            if o + 6 > body.len() {
                break;
            }
            let cc = u32(&body[o + 2..]) as usize;
            if cc == 0 || cc > 5000 || o + 6 + cc * 4 > body.len() {
                break;
            }
            o += 6 + cc * 4;
        }
        // привязка страницы к счёту
        if o + 18 <= body.len() && body[o + 4] == 0x0E && body[o + 5] == 0x80 {
            let fid = u32(&body[o..]);
            if acc_ids.insert(fid) {
                let name = field_name(&body[o..o + 4])
                    .map(|s| s.to_string())
                    .unwrap_or_else(|| format!("Счёт {fid}"));
                db.accounts.push(Account { id: fid, name, ..Default::default() });
            }
        }
    }
}

// ---------- ensure_refs ----------
/// Гарантирует наличие справочников, на которые ссылаются операции:
/// без этого внешние ключи не дадут импортировать строки.
fn ensure_refs(db: &mut DecartDb) {
    let mut acc: HashSet<u32> = db.accounts.iter().map(|a| a.id).collect();
    let mut cat: HashSet<u32> = db.categories.iter().map(|c| c.id).collect();
    let mut addr: HashSet<u32> = db.addresses.iter().map(|a| a.id).collect();
    let mut dst: HashSet<u32> = db.destinations.iter().map(|d| d.id).collect();
    let refs: Vec<(u32, u32, u32, u32)> = db
        .operations
        .iter()
        .map(|o| (o.account_id, o.category_id, o.address_id, o.destination_id))
        .collect();
    for (a, c, ad, d) in refs {
        if a > 0 && acc.insert(a) {
            db.accounts.push(Account { id: a, name: format!("Счёт {a}"), ..Default::default() });
        }
        if c > 0 && cat.insert(c) {
            db.categories.push(Category { id: c, name: format!("Категория {c}"), ..Default::default() });
        }
        if ad > 0 && addr.insert(ad) {
            db.addresses.push(Address { id: ad, name: format!("Адрес {ad}"), ..Default::default() });
        }
        if d > 0 && dst.insert(d) {
            db.destinations.push(Destination { id: d, name: format!("Назначение {d}"), ..Default::default() });
        }
    }
}

// ---------- parse ----------
/// Разобрать v1-базу.
pub fn parse(p: &[u8]) -> DecartDb {
    let mut db = DecartDb { version: read_version(p), formula: read_formula(p), ..Default::default() };
    let recs = find_recs(p);
    for r in &recs {
        if r.typ == [0x5A, 0x61, 0xB1, 0x13] {
            db.v1_pages.push(V1Page {
                off: r.data_from,
                typ: u32(&r.typ),
                size: r.end.saturating_sub(r.data_from),
                data: p[r.data_from..r.end].to_vec(),
            });
        }
    }
    // конец зоны валют — начало класса CDataCurrencyRate
    let mut cur_end = p.len();
    if let Some(rp) = find(p, b"CDataCurrencyRate", 0)
        && rp >= 10
    {
        cur_end = rp - 10;
    }
    parse_currencies(p, REC1_OFF, cur_end, &mut db);
    parse_rates(p, &mut db);
    parse_dictionary(p, &mut db);
    parse_accounts_v1(p, &mut db);
    parse_pages(p, &mut db);
    parse_operations(p, &mut db);
    ensure_refs(&mut db);
    let _ = SCHEMA_END;
    db
}

#[cfg(test)]
mod tests {
    #[test]
    fn prints_v1_class_names() {
        let p = std::path::Path::new(r"F:\DecartCommon\DECART.DX");
        if !p.exists() {
            return;
        }
        let raw = std::fs::read(p).unwrap();
        let plain = super::super::decrypt_file(&raw);
        let db = super::parse(&plain);
        let mut names: Vec<String> = db.classes.iter().map(|c| c.name.clone()).collect();
        names.sort();
        names.dedup();
        println!("classes: {names:?}");
        println!(
            "accounts: {}, categories: {}, destinations: {}, addresses: {}, flags: {}, ops: {}",
            db.accounts.len(), db.categories.len(), db.destinations.len(),
            db.addresses.len(), db.flags.len(), db.operations.len()
        );
    }
}
