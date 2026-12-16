//! Чтение баз «Декарта» (.DX/.BX): расшифровка и разбор.
//!
//! Формат (потоковый шифр + v1/v2 раскладки) разобран в Go-референсе
//! `decart2sqlite`; здесь порт рабочих частей и диспетчер версий.

pub mod crypto;
pub mod models;
mod v1;
mod v2;

use models::DecartDb;

/// Смещение заголовка БД (версия).
const HEADER_OFF: usize = 1000;
/// Смещение формулы в заголовке.
const FORMULA_OFF: usize = HEADER_OFF + 0x40;

// ---------- u16 ----------
pub fn u16(b: &[u8]) -> u16 {
    if b.len() < 2 {
        return 0;
    }
    u16::from_le_bytes([b[0], b[1]])
}

// ---------- u32 ----------
pub fn u32(b: &[u8]) -> u32 {
    if b.len() < 4 {
        return 0;
    }
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

// ---------- f64le ----------
pub fn f64le(b: &[u8]) -> f64 {
    if b.len() < 8 {
        return 0.0;
    }
    let mut a = [0u8; 8];
    a.copy_from_slice(&b[0..8]);
    f64::from_le_bytes(a)
}

// ---------- cp1251 ----------
pub fn cp1251(b: &[u8]) -> String {
    encoding_rs::WINDOWS_1251.decode(b).0.into_owned()
}

// ---------- printable ----------
pub fn printable(b: &[u8]) -> bool {
    b.iter().all(|&x| x >= 0x20 && x != 0x7F)
}

// ---------- read_version ----------
pub fn read_version(p: &[u8]) -> Option<u32> {
    if p.len() >= HEADER_OFF + 4 {
        Some(u32(&p[HEADER_OFF..]))
    } else {
        None
    }
}

// ---------- read_formula ----------
pub fn read_formula(p: &[u8]) -> Option<String> {
    if p.len() <= FORMULA_OFF + 1 {
        return None;
    }
    let len = p[FORMULA_OFF] as usize;
    if FORMULA_OFF + 1 + len <= p.len() {
        Some(String::from_utf8_lossy(&p[FORMULA_OFF + 1..FORMULA_OFF + 1 + len]).into_owned())
    } else {
        None
    }
}

// ---------- decrypt_file ----------
/// Расшифровать файл .DX целиком.
pub fn decrypt_file(data: &[u8]) -> Vec<u8> {
    let k = crypto::keystream();
    crypto::decrypt(data, &k)
}

// ---------- parse ----------
/// Разобрать расшифрованный буфер в модель: v1 — по маркерным записям,
/// v2 — по сплошному layout без маркеров.
pub fn parse(data: &[u8]) -> DecartDb {
    let is_v1 = data.windows(4).any(|w| w == [0xFC, 0x53, 0x57, 0x3D]);
    if is_v1 {
        v1::parse(data)
    } else {
        v2::parse(data)
    }
}
