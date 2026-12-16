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
/// Начало и конец экземпляров операций (тег 0B 80).
const OPS_FROM: usize = 0x11B30;
const OPS_TO: usize = 0x12982;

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
                class = Some(name);
            }
            i += 1;
            continue;
        }
        let tag = body[i + 4];
        if body[i + 5] == 0x80
            && (1..=8).contains(&tag)
            && body[i + 6..i + 10] == body[i..i + 4]
            && body[i + 10..i + 14] == [0, 0, 0, 0]
        {
            let ln = body[i + 14] as usize;
            if ln >= 1 && i + 15 + ln <= body.len() && printable(&body[i + 15..i + 15 + ln]) {
                let name = cp1251(&body[i + 15..i + 15 + ln]);
                let id = u32(&body[i..]);
                let kind = class.as_deref().and_then(class_kind);
                match kind {
                    Some("account") if seen.insert((id, "account")) => db.accounts.push(Account {
                        id,
                        name,
                        ..Default::default()
                    }),
                    Some("category") if seen.insert((id, "category")) => db.categories.push(Category {
                        id,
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
/// Операции: `[id][0B 80][id][acc][card][addr][cat][dest][sum f64][date u32]…`.
fn parse_operations(p: &[u8], db: &mut DecartDb) {
    let to = OPS_TO.min(p.len());
    if OPS_FROM >= to {
        return;
    }
    let mut starts = Vec::new();
    let mut i = OPS_FROM;
    while i + 10 <= to {
        if p[i + 4] == 0x0B && p[i + 5] == 0x80 && p[i..i + 4] == p[i + 6..i + 10] {
            starts.push(i);
            i += 9;
        }
        i += 1;
    }
    for (idx, &o) in starts.iter().enumerate() {
        let end = starts.get(idx + 1).copied().unwrap_or(to).min(to);
        if o + 42 > end {
            continue;
        }
        let money = f64le(&p[o + 30..]);
        let date_raw = u32(&p[o + 38..]);
        let acc = u32(&p[o + 10..]);
        let addr = u32(&p[o + 18..]);
        let cat = u32(&p[o + 22..]);
        let dest = u32(&p[o + 26..]);
        // строки содержания/примечания после фиксированной части
        let mut strs: Vec<String> = Vec::new();
        let mut k = o + 42;
        while k + 1 < end && k < o + 300 {
            let ln = p[k] as usize;
            if (2..=120).contains(&ln) && k + 1 + ln <= end && printable(&p[k + 1..k + 1 + ln]) {
                let s = cp1251(&p[k + 1..k + 1 + ln]);
                if strs.last() != Some(&s) {
                    strs.push(s);
                }
                k += ln;
            }
            k += 1;
        }
        let parent = if end >= o + 101 { u32(&p[end - 101..]) } else { 0 };
        db.operations.push(Operation {
            id: u32(&p[o..]),
            parent_id: parent,
            account_id: acc,
            address_id: addr,
            category_id: cat,
            destination_id: dest,
            money,
            date_raw,
            contents: strs.first().cloned().unwrap_or_default(),
            notes: strs.get(1).cloned().unwrap_or_default(),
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
    parse_dictionary(p, &mut db);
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
