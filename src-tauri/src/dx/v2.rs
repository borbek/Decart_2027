//! Парсер v2-формата .DX (большие реальные базы без маркеров FC 53 57 3D).
//!
//! Порт логики `convertV2` из Go-утилиты `decart2sqlite`:
//! - inline-классы `[id][FF FF 00 00][len 2][name]`
//! - словарь `[id][tag 80][id][0000 0000][len][name]` (валюты 04, курсы 05,
//!   адреса 03, назначения 06, категории 07, флаги 09, разделы 10)
//! - операции `[id][0D 80][id][acc][card][addr][cat][dest][sum f64][date u32]`,
//!   parent_id на end-101, section_id на +0x54
//! - связи «операция → флаг» `[key][0A 80][key][op][flag]`

#![allow(clippy::collapsible_if)] // порт с Go-референса: ветвления сохранены как есть

use super::models::*;
use super::{cp1251, f64le, printable, u16, u32, read_formula, read_version};

/// Начало сканирования (после соли/заголовка).
const SCAN_START: usize = 0x200;

/// Разобрать v2-базу.
pub fn parse(p: &[u8]) -> DecartDb {
    let mut db = DecartDb {
        version: read_version(p),
        formula: read_formula(p),
        ..Default::default()
    };

    collect_classes(p, &mut db);
    parse_fields(p, &mut db);
    parse_objects(p, &mut db);
    parse_raw_objects(p, &mut db);
    parse_currencies(p, &mut db);
    parse_flags(p, &mut db);
    parse_sections(p, &mut db);
    parse_percent_rates(p, &mut db);
    drop_service_percents(&mut db);
    parse_operations(p, &mut db);
    parse_op_flags(p, &mut db);
    db
}

/// Найти первый маркер операций `[id][0D 80][id]` (зона данных) либо len(p).
fn ops_start(p: &[u8]) -> usize {
    for i in SCAN_START..p.len().saturating_sub(10) {
        if p[i + 4] == 0x0D && p[i + 5] == 0x80 && p[i..i + 4] == p[i + 6..i + 10] {
            return i;
        }
    }
    p.len()
}

/// Собрать inline-классы: `[id 4][FF FF 00 00][len 2][имя]` по всему файлу.
fn collect_classes(p: &[u8], db: &mut DecartDb) {
    let mut i = SCAN_START;
    while i + 6 <= p.len() {
        if p[i..i + 4] == [0xFF, 0xFF, 0x00, 0x00] {
            let ln = u16(&p[i + 4..i + 6]) as usize;
            if ln >= 2 && i + 6 + ln <= p.len() {
                let name = &p[i + 6..i + 6 + ln];
                if printable(name) {
                    let id = if i >= 4 { u32(&p[i - 4..i]) } else { 0 };
                    db.classes.push(Class { id, name: cp1251(name), off: i.saturating_sub(4) });
                    i += 6 + ln;
                    continue;
                }
            }
        }
        i += 1;
    }
    db.classes.sort_by_key(|c| c.off);
    db.classes.dedup_by_key(|c| c.off);
}

/// Заголовочные поля (счета/вкладки) @0x608..0x1007 — теги 01/02.
fn parse_fields(p: &[u8], db: &mut DecartDb) {
    let end = p.len().min(0x1007);
    let mut i = 0x608usize;
    while i + 19 <= end {
        let tag = p[i + 4];
        if p[i + 5] == 0x80 && (tag == 1 || tag == 2) {
            if p[i + 6..i + 10] == p[i..i + 4] && p[i + 10..i + 14] == [0, 0, 0, 0] {
                let ln = p[i + 14] as usize;
                if ln >= 1 && i + 15 + ln <= end && printable(&p[i + 15..i + 15 + ln]) {
                    let id = u32(&p[i..i + 4]);
                    let name = cp1251(&p[i + 15..i + 15 + ln]);
                    let tab_type = u32(&p[i + 15 + ln..i + 19 + ln]);
                    let _raw_len = (15 + ln).min(end - i);
                    db.accounts.push(Account {
                        id,
                        name,
                        tag: tag as u32,
                        tab_type,
                        off: i,
                        raw: p[i..(i + 15 + ln).min(end)].to_vec(),
                        ..Default::default()
                    });
                    i += 14 + ln;
                    continue;
                }
            }
        }
        i += 1;
    }
}

/// Словарь объектов (адреса, назначения, категории, счета/вкладки) по тегам.
fn parse_objects(p: &[u8], db: &mut DecartDb) {
    let end = ops_start(p);
    for tag in [0x03u8, 0x06, 0x07] {
        parse_tag_records(p, end, tag, db);
    }
    parse_accounts(p, end, db);
    parse_requisites(p, end, db);
    // первый объект каждого класса (без тега 80, сразу после имени класса)
    parse_tagless_first(p, db);
    // привязка реквизитов к счетам и наследование по parent_id
    attach_requisites(db);
}

/// Записи `[id][tag 80][id][zeros][len][name]` с тегом tag.
fn parse_tag_records(p: &[u8], end: usize, tag: u8, db: &mut DecartDb) {
    let mut i = SCAN_START;
    while i + 15 <= end {
        if p[i + 4] == tag && p[i + 5] == 0x80 && p[i..i + 4] == p[i + 6..i + 10] {
            let id = u32(&p[i..i + 4]);
            let parent = u32(&p[i + 10..i + 14]);
            let ln = p[i + 14] as usize;
            if ln >= 1 && i + 15 + ln <= end && printable(&p[i + 15..i + 15 + ln]) {
                let name = cp1251(&p[i + 15..i + 15 + ln]);
                let raw = p[i..(i + 15 + ln).min(end)].to_vec();
                match tag {
                    0x03 => db.addresses.push(Address { id, parent_id: parent, name, off: i, raw }),
                    0x06 => db.destinations.push(Destination { id, name, off: i, raw }),
                    0x07 => {
                        let mut tt = 0u32;
                        if i + 15 + ln + 4 <= end {
                            tt = u32(&p[i + 15 + ln..i + 19 + ln]);
                        }
                        db.categories.push(Category { id, parent_id: parent, name, tag: tt, off: i, raw });
                    }
                    _ => {}
                }
                i += 14 + ln;
                continue;
            }
        }
        i += 1;
    }
}

/// Счета (тег 02 80) в зоне словаря: `[id][02 80][id][parent][len][name]`.
/// parent — родительский счёт (напр. «ВТБ карта» → «ВТБ»), если он сам, то 0.
fn parse_accounts(p: &[u8], end: usize, db: &mut DecartDb) {
    let mut i = SCAN_START;
    while i + 15 <= end {
        if p[i + 4] == 0x02 && p[i + 5] == 0x80 && p[i..i + 4] == p[i + 6..i + 10] {
            let id = u32(&p[i..i + 4]);
            let parent = u32(&p[i + 10..i + 14]);
            let ln = p[i + 14] as usize;
            if ln >= 1 && i + 15 + ln <= end && printable(&p[i + 15..i + 15 + ln]) {
                let name = cp1251(&p[i + 15..i + 15 + ln]);
                // не дублируем учёт добавленный из header-зоны (0x608..0x1007)
                if !db.accounts.iter().any(|a| a.id == id) {
                    db.accounts.push(Account {
                        id,
                        name,
                        tag: 2,
                        parent_id: if parent == id { 0 } else { parent },
                        off: i,
                        raw: p[i..(i + 15 + ln).min(end)].to_vec(),
                        ..Default::default()
                    });
                }
                i += 14 + ln;
                continue;
            }
        }
        i += 1;
    }
}

/// Реквизиты банка счёта. В файле они лежат как tagless объект
/// `[id][id][00 00][len][имя][len счёт][00][len корр][len бик]`, размещённый
/// внутри области записи владеющего счёта (тег 02). Здесь находим такие блоки
/// и привязываем их к счёту, чья запись содержит смещение блока.
fn parse_requisites(p: &[u8], end: usize, db: &mut DecartDb) {
    // 1) реквизиты прямо после имени счёта (в той же записи)
    for (account_id, req) in extract_inline_requisites(p, end) {
        if let Some(a) = db.accounts.iter_mut().find(|a| a.id == account_id) {
            a.reqs = req;
        }
    }
    // 2) tagless объекты банка: [id][id][00 00][len][имя][...цифры...]
    //    и привязка к счёту, чья запись содержит этот смещение.
    let mut accounts_sorted: Vec<usize> = db.accounts.iter().map(|a| a.off).collect();
    accounts_sorted.sort_unstable();
    let mut i = SCAN_START;
    while i + 18 <= end {
        if p[i + 4..i + 8] == p[i..i + 4]
            && p[i + 8] == 0x00 && p[i + 9] == 0x00
            && p[i + 10] != 0x00
        {
            let ln = p[i + 10] as usize;
            if ln >= 1 && i + 11 + ln <= end && printable(&p[i + 11..i + 11 + ln]) {
                if let Some(r) = digits_tail(&p[i + 11 + ln..end.min(i + 11 + ln + 90)]) {
                    // владеющий счёт = последний счёт с off <= i
                    let owner = accounts_sorted.iter().rev().find(|&&o| o <= i).copied();
                    if let Some(oo) = owner {
                        if let Some(a) = db.accounts.iter_mut().find(|a| a.off == oo) {
                            if a.reqs.num.is_empty() {
                                a.reqs = r;
                            }
                        }
                    }
                }
            }
            i += 1;
        }
        i += 1;
    }
}

/// Реквизиты, лежащие прямо в хвосте записи счёта (внутри той же записи тег 02),
/// сразу после имени: `[len>=9][цифры счёт][00][len>=9][корр][len=9][бик]`.
fn extract_inline_requisites(p: &[u8], end: usize) -> Vec<(u32, AccountReqs)> {
    let mut out = Vec::new();
    let mut i = SCAN_START;
    while i + 15 <= end {
        if p[i + 4] == 0x02 && p[i + 5] == 0x80 && p[i..i + 4] == p[i + 6..i + 10] {
            let id = u32(&p[i..i + 4]);
            let ln = p[i + 14] as usize;
            if ln >= 1 && i + 15 + ln + 15 <= end {
                if let Some(r) = digits_after_name(&p[i + 15 + ln..end.min(i + 15 + ln + 90)]) {
                    out.push((id, r));
                }
            }
            i += 14 + ln;
        } else {
            i += 1;
        }
    }
    out
}

/// Разобрать хвост сразу после имени: `[len][цифры][00][len][цифры][len][цифры]`.
fn digits_after_name(tail: &[u8]) -> Option<AccountReqs> {
    let mut p = 0usize;
    let mut req = AccountReqs::default();
    let mut field = 0u8; // 0=num, 1=corr, 2=bik
    while p + 1 < tail.len() && field < 3 {
        let ln = tail[p] as usize;
        if ln < 9 || p + 1 + ln > tail.len() || !is_digits(&tail[p + 1..p + 1 + ln]) {
            if tail[p] == 0x00 {
                p += 1;
                continue;
            }
            return if field == 0 { None } else { Some(req) };
        }
        let s = cp1251(&tail[p + 1..p + 1 + ln]);
        match field {
            0 => req.num = s,
            1 => req.corr = s,
            2 => req.bik = s,
            _ => {}
        }
        field += 1;
        p += 1 + ln;
    }
    if field >= 1 { Some(req) } else { None }
}

fn digits_tail(tail: &[u8]) -> Option<AccountReqs> {
    digits_after_name(tail)
}

fn is_digits(s: &[u8]) -> bool {
    !s.is_empty() && s.iter().all(|b| (0x30..=0x39).contains(b))
}

/// Наследование реквизитов по parent_id.
fn attach_requisites(db: &mut DecartDb) {
    let merged: Vec<(u32, AccountReqs)> =
        db.accounts.iter().map(|a| (a.id, a.reqs.clone())).collect();
    for a in db.accounts.iter_mut() {
        if a.reqs.num.is_empty() && a.parent_id != 0 {
            if let Some((_, pr)) = merged.iter().find(|(id, pr)| *id == a.parent_id && !pr.num.is_empty()) {
                a.reqs = pr.clone();
            }
        }
    }
}

/// Сырые объекты словаря для таблицы objects (как в Go convertV2):
/// теги 1..8 в зоне 0x200..opsStart, формат [id][tag 80][id][0000][len][name].
fn parse_raw_objects(p: &[u8], db: &mut DecartDb) {
    let end = ops_start(p).min(p.len());
    let mut i = SCAN_START;
    while i + 19 <= end {
        let b = &p[i..];
        let tag = b[4];
        if b[5] == 0x80 && (1..=8).contains(&tag) {
            if b[6..10] == b[0..4] && b[10..14] == [0, 0, 0, 0] {
                let ln = b[14] as usize;
                if ln >= 1 && i + 15 + ln <= end && printable(&b[15..15 + ln]) {
                    let id = u32(b);
                    let name = cp1251(&b[15..15 + ln]);
                    db.objects.push(RawObject {
                        off: i,
                        id,
                        name,
                        tag: tag as u32,
                        raw: b[0..15 + ln].to_vec(),
                    });
                    i += 14 + ln;
                    continue;
                }
            }
        }
        i += 1;
    }
}

/// Первый объект сразу после inline-класса, без тега:
/// `[id][00000000][len][name]` (адреса/назначения/флаги) или
/// `[id][parent][len][name]` (категории).
fn parse_tagless_first(p: &[u8], db: &mut DecartDb) {
    for (cls, kind) in [
        ("CDataAddress", 0u8),
        ("CDataCategory", 1u8),
        ("CDataFlag", 2u8),
        ("CDataDestination", 3u8),
        ("CDataCardAccount", 4u8),
    ] {
        let needle = cls.as_bytes();
        let mut idx = 0;
        while let Some(rel) = find(p, needle, idx) {
            // класс: id(4)+[FF FF 00 00]+len(2)+name — объект сразу после имени
            let name_start = rel + needle.len();
            if name_start + 9 <= p.len() {
                let id = u32(&p[name_start..name_start + 4]);
                let parent = u32(&p[name_start + 4..name_start + 8]);
                let ln = p[name_start + 8] as usize;
                if ln >= 1 && name_start + 9 + ln <= p.len() && printable(&p[name_start + 9..name_start + 9 + ln]) {
                    let name = cp1251(&p[name_start + 9..name_start + 9 + ln]);
                    let off = name_start;
                    let raw = p[name_start..(name_start + 9 + ln).min(p.len())].to_vec();
                    match kind {
                        0 => {
                            if !db.addresses.iter().any(|a| a.id == id) {
                                db.addresses.push(Address { id, parent_id: 0, name, off, raw });
                            }
                        }
                        1 => {
                            if !db.categories.iter().any(|a| a.id == id) {
                                db.categories.push(Category { id, parent_id: parent, name, tag: 0, off, raw });
                            }
                        }
                        2 => {
                            let mut color = 0u32;
                            let mut sign = 0u32;
                            let name_end = name_start + 9 + ln;
                            if name_end + 134 <= p.len() {
                                color = u32(&p[name_end + 114..name_end + 118]);
                                sign = u32(&p[name_end + 130..name_end + 134]);
                            }
                            if let Some(e) = db.flags.iter_mut().find(|a| a.id == id) {
                                e.name = name;
                                e.color = color;
                                e.sign = sign;
                                e.off = off;
                                e.raw = raw;
                            } else {
                                db.flags.push(Flag { id, name, color, sign, class: 0, off, raw });
                            }
                        }
                        3 if !db.destinations.iter().any(|a| a.id == id) => {
                            db.destinations.push(Destination { id, name, off, raw });
                        }
                        // CDataCardAccount — карточный/наличный счёт, не попавший
                        // в тег 02 (например «Наличные $»).
                        4 if !db.accounts.iter().any(|a| a.id == id) => {
                            db.accounts.push(Account {
                                id,
                                name,
                                tag: 2,
                                parent_id: parent,
                                off,
                                raw,
                                ..Default::default()
                            });
                        }
                        _ => {}
                    }
                }
            }
            idx = rel + 1;
        }
    }
}

/// Валюты: inline-класс CDataCurrency (первая запись-класс) + записи тега 04 80.
fn parse_currencies(p: &[u8], db: &mut DecartDb) {
    // конец зоны валют = начало inline объяснения CDataCurrencyRate
    let end_zone = find(p, b"CDataCurrencyRate", 0)
        .map(|r| r.saturating_sub(10))
        .unwrap_or(p.len());
    let end = end_zone.min(ops_start(p)).min(p.len());
    let mut cur_starts: Vec<usize> = Vec::new();

    // inline-класс: [id][FF FF 00 00][0D 00]CDataCurrency → старт = id
    let mut needle = [0xFF, 0xFF, 0x00, 0x00, 0x0D, 0x00].to_vec();
    needle.extend_from_slice(b"CDataCurrency");
    let mut body = p;
    let mut idx = 0usize;
    while let Some(rel) = body.windows(needle.len()).position(|w| w == needle.as_slice()) {
        let m = idx + rel;
        if m >= 4 {
            cur_starts.push(m - 4);
        }
        idx = m + 1;
        body = &p[idx..];
    }

    // тег 04 80
    let mut i = SCAN_START;
    while i + 10 <= end {
        if p[i + 4] == 0x04 && p[i + 5] == 0x80 && p[i..i + 4] == p[i + 6..i + 10] {
            if !cur_starts.contains(&i) {
                cur_starts.push(i);
            }
            i += 10;
        } else {
            i += 1;
        }
    }
    cur_starts.sort_unstable();

    for (k, &o) in cur_starts.iter().enumerate() {
        let e = cur_starts.get(k + 1).copied().unwrap_or(end);
        if o + 10 > e {
            continue;
        }
        // [id][04 80][id][0000][len][name] либо inline class запись
        let (ln, name_start) = if o + 32 <= e && p[o + 4] == 0x04 && p[o + 5] == 0x80 {
            (p[o + 14] as usize, o + 15)
        } else {
            (p[o + 31] as usize, o + 32)
        };
        let mut name = String::new();
        if ln >= 1 && name_start + ln <= e && printable(&p[name_start..name_start + ln]) {
            name = cp1251(&p[name_start..name_start + ln]);
        }
        let id = u32(&p[o..o + 4]);
        let raw = p[o..e.min(o + 0x80)].to_vec();
        let c = db.currencies.iter_mut().find(|c| c.id == id);
        match c {
            Some(cc) => {
                if cc.name.is_empty() {
                    cc.name = name;
                    cc.off = o;
                    cc.raw = raw;
                }
            }
            None => db.currencies.push(Currency { id, name, off: o, raw, ..Default::default() }),
        }
        // iso/digits/national из хвоста (сканируем до конца записи, последний кандидат)
        if o + 42 <= e {
            let tail = &p[o + 30..e];
            let mut j = 0usize;
            while j + 12 <= tail.len() {
                if tail[j + 4] == 0x02
                    && tail[j + 5..j + 8] == [0, 0, 0]
                    && (tail[j + 8] == 0 || tail[j + 8] == 1)
                    && tail[j + 9] == 0
                    && tail[j + 10] == 0
                    && tail[j + 11] == 0
                {
                    let v = u32(&tail[j..j + 4]);
                    if v > 0 && v < 1000 {
                        if let Some(cc) = db.currencies.iter_mut().find(|c| c.id == id) {
                            cc.iso = v;
                            cc.digits = u32(&tail[j + 4..j + 8]);
                            cc.national = u32(&tail[j + 8..j + 12]);
                        }
                    }
                }
                j += 1;
            }
        }
    }

    parse_rates(p, db);
}

/// Курсы валют: зона CDataCurrencyRate.
/// Первая запись: [cur][date][nat f64][for f64] (24 б) прямо после имени класса,
/// далее 34-байтные [rid][05 80][rid][cur][date][nat f64][for f64].
fn parse_rates(p: &[u8], db: &mut DecartDb) {
    let needle = b"CDataCurrencyRate";
    if let Some(rel) = find(p, needle, 0) {
        let name_end = rel + needle.len();
        if name_end + 4 + 24 <= p.len() {
            // пропускаем 4 байта дублированного id класса
            let start = name_end + 4;
            let mut o = start;
            // первая запись 24 байта
            if o + 24 <= p.len() {
                let cur = u32(&p[o..o + 4]);
                let date = u32(&p[o + 4..o + 8]);
                let nat = f64le(&p[o + 8..o + 16]);
                let forv = f64le(&p[o + 16..o + 24]);
                db.rates.push(CurrencyRate { currency_id: cur, date_raw: date, national: nat, foreign_in: forv, off: o, raw: p[o..o + 24].to_vec() });
                o += 24;
            }
            // далее 34-байтные записи
            while o + 34 <= p.len() {
                if p[o + 4] == 0x05 && p[o + 5] == 0x80 && p[o..o + 4] == p[o + 6..o + 10] {
                    let cur = u32(&p[o + 10..o + 14]);
                    let date = u32(&p[o + 14..o + 18]);
                    let nat = f64le(&p[o + 18..o + 26]);
                    let forv = f64le(&p[o + 26..o + 34]);
                    db.rates.push(CurrencyRate { currency_id: cur, date_raw: date, national: nat, foreign_in: forv, off: o, raw: p[o..o + 34].to_vec() });
                    o += 34;
                } else {
                    break;
                }
            }
        }
    }
}

/// Флаги: тег 09 80 + color на name_end+114, sign на name_end+130.
fn parse_flags(p: &[u8], db: &mut DecartDb) {
    let end = p.len();
    let mut i = SCAN_START;
    while i + 19 <= end {
        if p[i + 4] == 0x09 && p[i + 5] == 0x80 && p[i..i + 4] == p[i + 6..i + 10] {
            let id = u32(&p[i..i + 4]);
            let ln = p[i + 14] as usize;
            if ln >= 1 && i + 15 + ln <= end && printable(&p[i + 15..i + 15 + ln]) {
                let name = cp1251(&p[i + 15..i + 15 + ln]);
                let name_end = i + 15 + ln;
                let mut color = 0u32;
                let mut sign = 0u32;
                if name_end + 134 <= end {
                    color = u32(&p[name_end + 114..name_end + 118]);
                    sign = u32(&p[name_end + 130..name_end + 134]);
                }
                if let Some(e) = db.flags.iter_mut().find(|f| f.id == id) {
                    e.color = color;
                    e.sign = sign;
                    e.name = name;
                    e.off = i;
                    e.raw = p[i..(i + 15 + ln).min(end)].to_vec();
                } else {
                    db.flags.push(Flag { id, name, color, sign, class: 0, off: i, raw: p[i..(i + 15 + ln).min(end)].to_vec() });
                }
                i += 14 + ln;
                continue;
            }
        }
        i += 1;
    }
}

/// Разделы: тег 10 80 `[id][10 80][id][00000000][len][name]`.
fn parse_sections(p: &[u8], db: &mut DecartDb) {
    let mut i = SCAN_START;
    while i + 19 <= p.len() {
        if p[i + 4] == 0x10 && p[i + 5] == 0x80 && p[i..i + 4] == p[i + 6..i + 10]
            && p[i + 10..i + 14] == [0, 0, 0, 0]
        {
            let id = u32(&p[i..i + 4]);
            let ln = p[i + 14] as usize;
            if (2..=60).contains(&ln) && i + 15 + ln <= p.len() && printable(&p[i + 15..i + 15 + ln]) {
                let name = cp1251(&p[i + 15..i + 15 + ln]);
                db.sections.push(Section { id, name, off: i, raw: p[i..(i + 15 + ln).min(p.len())].to_vec() });
                i += 14 + ln;
                continue;
            }
        }
        i += 1;
    }
}

/// Настройки «Начисление процентов» счёта (класс CDataPercentRates).
/// Записи в v2 — тег `0C 80`:
/// `[id][0C 80][id][аккаунт][размерность u32][0000 0000]? … [double значение]`.
/// Разметка (от начала id): +10 аккаунт, +14 размерность (0..4: 0=год,1=квартал,
/// 2=месяц,3=неделя,4=день), +18 double значение.
fn parse_percent_rates(p: &[u8], db: &mut DecartDb) {
    let end = ops_start(p).min(p.len());
    let mut i = SCAN_START;
    while i + 26 <= end {
        if p[i + 4] == 0x0C && p[i + 5] == 0x80 && p[i..i + 4] == p[i + 6..i + 10] {
            let id = u32(&p[i..i + 4]);
            let account_id = u32(&p[i + 10..i + 14]);
            let unit = u32(&p[i + 14..i + 18]);
            let value = f64le(&p[i + 18..i + 26]);
            if value.is_nan() || value.abs() > 1e9 || unit > 4 {
                i += 1;
                continue;
            }
            db.percent_rates.push(PercentRate {
                id,
                account_id,
                unit,
                value,
                kind: percent_kind(id),
                off: i,
                raw: p[i..(i + 26).min(end)].to_vec(),
            });
            i += 18;
            continue;
        }
        i += 1;
    }
}

/// Отбросить «служебные» настройки процентов, привязанные к несуществующим в
/// базе счетам (account_id нет среди db.accounts). Decart иногда записывает
/// дефолтную/ошибочную запись CDataPercentRates с битым id счёта — такие в
/// интерфейсе не показываются и их не должно быть в конвертере.
fn drop_service_percents(db: &mut DecartDb) {
    let valid: std::collections::HashSet<u32> =
        db.accounts.iter().map(|a| a.id).collect();
    db.percent_rates.retain(|p| valid.contains(&p.account_id) || p.account_id == 0);
}

/// Роль записи процентов по фиксированному id (v2):
/// `0x7F437E90` = период начисления, `0x63CA75A2` = процентная ставка.
fn percent_kind(id: u32) -> String {
    match id {
        0x7F_43_7E_90 => "period".to_string(),
        0x63_CA_75_A2 => "rate".to_string(),
        _ => String::new(),
    }
}

/// Строки операции (содержимое, примечание): после даты идут 8 служебных
/// байт, затем `[len][содержание]` и сразу `[len][примечание]`
/// (пустая строка — len 0).
fn extract_operation_strings(p: &[u8], from: usize, to: usize) -> (String, String) {
    let mut contents = String::new();
    let mut notes = String::new();
    if from >= to {
        return (contents, notes);
    }
    let l1 = p[from] as usize;
    let s1 = from + 1;
    let mut next = s1 + l1;
    if l1 > 0 && next <= to && printable(&p[s1..next]) {
        contents = cp1251(&p[s1..next]);
    }
    if next < to {
        let l2 = p[next] as usize;
        let s2 = next + 1;
        next = s2 + l2;
        if l2 > 0 && next <= to && printable(&p[s2..next]) {
            notes = cp1251(&p[s2..next]);
        }
    }
    (contents, notes)
}

/// Служебная «пустая» операция: сумма 0, нет строк и реквизитов.
fn is_empty_operation(op: &Operation) -> bool {
    op.money == 0.0
        && op.contents.is_empty()
        && op.notes.is_empty()
        && op.address_id == 0
        && op.category_id == 0
        && op.destination_id == 0
}

/// Собирает операцию из блока с фиксированной раскладкой, начиная с `fields`:
#[allow(clippy::too_many_arguments)]
fn make_operation(
    p: &[u8],
    id: u32,
    fields: usize,
    end: usize,
    parent_id: u32,
    sec_ids: &std::collections::HashSet<u32>,
    off: usize,
) -> Operation {
    let account_id = u32(&p[fields..fields + 4]);
    let card_id = u32(&p[fields + 4..fields + 8]);
    let address_id = u32(&p[fields + 8..fields + 12]);
    let category_id = u32(&p[fields + 12..fields + 16]);
    let destination_id = u32(&p[fields + 16..fields + 20]);
    let money = f64le(&p[fields + 20..fields + 28]);
    let date_raw = u32(&p[fields + 28..fields + 32]);
    let (contents, notes) = extract_operation_strings(p, fields + 40, end);

    // tag_key: после [C0 01][..., ], u32 на rel+13
    let mut tag_key = 0u32;
    if fields + 32 < end
        && let Some(rel) = find(&p[fields + 32..end.min(fields + 0xF6)], &[0xC0, 0x01], 0)
    {
        let base = fields + 32 + rel;
        if base + 17 <= end {
            tag_key = u32(&p[base + 13..base + 17]);
        }
    }

    // sdate: ищем u32 в диапазоне 2020.. (0x53..0x60)
    let mut sdate_raw = 0u32;
    let scan_end = end.min(fields + 0xF6);
    let mut k = fields + 20;
    while k + 4 <= scan_end {
        let v = u32(&p[k..k + 4]);
        if (0x5300_0000..=0x6000_0000).contains(&v) {
            sdate_raw = v;
        }
        k += 1;
    }

    // section_id: шаблон раздела — на +0x54 от начала записи
    let mut section_id = 0u32;
    let sec_off = fields + 0x4A;
    if sec_off + 4 <= end {
        let s = u32(&p[sec_off..sec_off + 4]);
        if sec_ids.contains(&s) {
            section_id = s;
        }
    }

    Operation {
        id,
        parent_id,
        section_id,
        account_id,
        card_id,
        address_id,
        category_id,
        destination_id,
        money,
        date_raw,
        contents,
        notes,
        sdate_raw,
        tag_key,
        off,
        raw: p[off..end.min(off + 0x80)].to_vec(),
    }
}

/// Записи операций с заголовком `[id][tag 80][id]`: основной тег 0D 80,
/// а в части файлов (например MY1.DX) операции лежат с тегом 0B 80.
fn parse_operation_records(
    p: &[u8],
    db: &mut DecartDb,
    tag: u8,
    sec_ids: &std::collections::HashSet<u32>,
    start: usize,
) {
    let mut starts: Vec<usize> = Vec::new();
    let mut i = start;
    while i + 10 <= p.len() {
        if p[i + 4] == tag && p[i + 5] == 0x80 && p[i..i + 4] == p[i + 6..i + 10] {
            let ok = if tag == 0x0B {
                // В других файлах тег 0B 80 встречается у служебных записей
                // другого формата — отбираем только операции с известным
                // счётом, корректной категорией и датой.
                let acc = u32(&p[i + 10..i + 14]);
                let cat = u32(&p[i + 22..i + 26]);
                let date = u32(&p[i + 38..i + 42]);
                acc != 0
                    && (600_000_000..=4_000_000_000).contains(&date)
                    && db.accounts.iter().any(|a| a.id == acc)
                    && (cat == 0 || db.categories.iter().any(|c| c.id == cat))
            } else {
                true
            };
            if ok {
                starts.push(i);
                i += 10;
                continue;
            }
        }
        i += 1;
    }

    for (idx, &o) in starts.iter().enumerate() {
        let end = if idx + 1 < starts.len() {
            starts[idx + 1]
        } else if tag == 0x0B {
            (o + 165).min(p.len())
        } else {
            p.len()
        };
        if o + 42 > end {
            continue;
        }
        let id = u32(&p[o..o + 4]);
        let is_last = idx + 1 >= starts.len();
        let parent_id = if tag == 0x0B {
            if o + 68 <= p.len() { u32(&p[o + 64..o + 68]) } else { 0 }
        } else if !is_last && end >= o + 101 {
            u32(&p[end - 101..end - 97])
        } else {
            0
        };
        let op = make_operation(p, id, o + 10, end, parent_id, sec_ids, o);
        if is_empty_operation(&op) {
            continue;
        }
        if !db.operations.iter().any(|x| x.id == op.id) {
            db.operations.push(op);
        }
    }
}

/// Первый объект сразу после inline-класса `CDataOperation` (без тега):
/// `[id][acc][card][addr][cat][dest][sum f64][date]...`.
/// В файле может встречаться подстрока `CDataOperationFlag`, поэтому ищем
/// именно определение класса с длиной имени 14 и разбираем все совпадения.
fn parse_first_operation(p: &[u8], db: &mut DecartDb, sec_ids: &std::collections::HashSet<u32>) {
    let needle = b"CDataOperation";
    let mut pos = 0usize;
    while let Some(rel) = find(p, needle, pos) {
        pos = rel + 1;
        if rel < 6
            || p[rel - 6..rel - 2] != [0xFF, 0xFF, 0x00, 0x00]
            || u16(&p[rel - 2..rel]) as usize != needle.len()
        {
            continue;
        }
        let obj = rel + needle.len();
        if obj + 36 > p.len() {
            continue;
        }
        let id = u32(&p[obj..obj + 4]);
        let acc = u32(&p[obj + 4..obj + 8]);
        let cat = u32(&p[obj + 16..obj + 20]);
        let date = u32(&p[obj + 32..obj + 36]);
        if acc == 0
            || !(600_000_000..=4_000_000_000).contains(&date)
            || !db.accounts.iter().any(|a| a.id == acc)
            || (cat != 0 && !db.categories.iter().any(|c| c.id == cat))
            || db.operations.iter().any(|op| op.id == id)
        {
            continue;
        }
        let end = (obj + 159).min(p.len());
        let op = make_operation(p, id, obj + 4, end, 0, sec_ids, obj);
        if is_empty_operation(&op) {
            continue;
        }
        db.operations.push(op);
    }
}

/// Операции: теги 0D 80 (основной) и 0B 80 (альтернативный), а также
/// первый объект класса CDataOperation. Запись — фиксированная разметка:
/// +10 acc, +14 card, +18 addr, +22 cat, +26 dest, +30 sum f64, +38 date u32,
/// строки после +42, parent_id на end-101 (для 0D), section_id на +0x54.
fn parse_operations(p: &[u8], db: &mut DecartDb) {
    let sec_ids: std::collections::HashSet<u32> =
        db.sections.iter().map(|s| s.id).collect();
    let start = ops_start(p);
    parse_operation_records(p, db, 0x0D, &sec_ids, start);
    parse_operation_records(p, db, 0x0B, &sec_ids, SCAN_START);
    parse_first_operation(p, db, &sec_ids);
}

/// Связи «операция → флаг»: `[key][0A 80][key][op][flag]` (18 б),
/// плюс первый объект inline-класса `CDataOperationFlag`:
/// `[class id][op][flag][key]`.
fn parse_op_flags(p: &[u8], db: &mut DecartDb) {
    let mut i = SCAN_START;
    while i + 18 <= p.len() {
        if p[i + 4] == 0x0A && p[i + 5] == 0x80 && p[i..i + 4] == p[i + 6..i + 10] {
            let key = u32(&p[i..i + 4]);
            let op = u32(&p[i + 10..i + 14]);
            let flag = u32(&p[i + 14..i + 18]);
            if op != 0 && flag != 0 {
                db.op_flags.push(OperationFlagLink { key_val: key, op_id: op, flag_id: flag, off: i });
            }
            i += 18;
        } else {
            i += 1;
        }
    }

    let needle = b"CDataOperationFlag";
    let mut pos = 0usize;
    while let Some(rel) = find(p, needle, pos) {
        pos = rel + 1;
        if rel < 6
            || p[rel - 6..rel - 2] != [0xFF, 0xFF, 0x00, 0x00]
            || u16(&p[rel - 2..rel]) as usize != needle.len()
        {
            continue;
        }
        let obj = rel + needle.len();
        if obj + 16 > p.len() {
            continue;
        }
        let op = u32(&p[obj + 4..obj + 8]);
        let flag = u32(&p[obj + 8..obj + 12]);
        let key = u32(&p[obj + 12..obj + 16]);
        if op != 0 && flag != 0 {
            db.op_flags.push(OperationFlagLink { key_val: key, op_id: op, flag_id: flag, off: obj });
        }
    }
}

/// Поиск подстроки, аналог bytes.Index(buf, needle) с начальным смещением.
fn find(buf: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() || from >= buf.len() {
        return None;
    }
    buf.get(from..)?.windows(needle.len()).position(|w| w == needle).map(|p| p + from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_after() {
        let b = b"abc def abc";
        assert_eq!(find(b, b"abc", 0), Some(0));
        assert_eq!(find(b, b"abc", 1), Some(8));
        assert_eq!(find(b, b"zzz", 0), None);
    }
}