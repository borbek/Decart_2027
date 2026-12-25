//! Чтение операций из существующей базы Decart 2027 в режиме «только чтение».
//! Бизнес-логика не копируется: это минимальный срез для проверки GPUI Kit
//! на реальных данных и объёме строк.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OpenFlags};

/// Строка таблицы операций (плоская модель для `TableDelegate`).
#[derive(Clone, Debug)]
pub struct OpRow {
    pub id: i64,
    pub account_id: i64,
    pub date: String,
    pub account: String,
    pub category: String,
    pub destination: String,
    pub contents: String,
    pub sum: f64,
    pub currency: String,
    /// Сумма в национальной валюте; `None`, если курса на дату нет.
    pub rub: Option<f64>,
    /// Накопительный баланс счёта на момент операции (в национальной валюте).
    pub balance: Option<f64>,
    pub is_income: bool,
}

/// Сводка для строки состояния прототипа.
#[derive(Debug)]
pub struct LoadInfo {
    pub path: PathBuf,
    pub rows: usize,
    pub without_rate: usize,
}

/// Кандидаты источников в порядке приоритета: явный аргумент, рабочая база,
/// её резервная копия и локальная фикстура прототипа.
/// Все файлы открываются только на чтение.
pub fn candidate_paths() -> Vec<PathBuf> {
    let mut paths = Vec::new();
    // Первый не-флаговый аргумент — явный путь к базе (полезно и для тестов).
    if let Some(arg) = std::env::args().nth(1) {
        if !arg.starts_with('-') || Path::new(&arg).is_file() {
            paths.push(PathBuf::from(arg));
        }
    }
    let app_dir = {
        #[cfg(windows)]
        {
            std::env::var("APPDATA")
                .ok()
                .map(|p| PathBuf::from(p).join("ru.decart.decart2027"))
        }
        #[cfg(not(windows))]
        {
            std::env::var("HOME")
                .ok()
                .map(|p| PathBuf::from(p).join("Library/Application Support/ru.decart.decart2027"))
        }
    };
    if let Some(dir) = app_dir {
        paths.push(dir.join("decart_2027.db"));
        paths.push(dir.join("decart_2027.bak"));
    }
    paths.push(PathBuf::from("gpui-proto/data/decart_2027.bak"));
    paths
}

/// Загружает первый непустой источник из списка кандидатов.
pub fn load_default() -> Result<(Vec<OpRow>, LoadInfo), String> {
    let paths = candidate_paths();
    let mut last_err = "не найдено ни одного файла базы".to_string();
    for path in paths {
        match load_ops(&path) {
            Ok((rows, info)) if !rows.is_empty() => return Ok((rows, info)),
            Ok(_) => last_err = format!("{}: нет операций", path.display()),
            Err(err) => last_err = err,
        }
    }
    Err(last_err)
}

/// Дата `ДД.ММ.ГГГГ` → ключ сортировки `ГГГГММДД`.
fn date_to_key(date: &str) -> Option<String> {
    let p: Vec<&str> = date.split('.').collect();
    if p.len() != 3 || p[0].len() != 2 || p[1].len() != 2 || p[2].len() != 4 {
        return None;
    }
    if p.iter().any(|s| !s.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }
    Some(format!("{}{}{}", p[2], p[1], p[0]))
}

/// Курс к национальной валюте: последний не позже даты, иначе самый ранний.
/// Без записи курса возвращается `None` — единицу по умолчанию не подставляем.
fn rate_on(
    rates: &HashMap<i64, Vec<(String, f64)>>,
    currency_id: i64,
    date_key: &str,
) -> Option<f64> {
    let list = rates.get(&currency_id)?;
    let pos = list.partition_point(|(d, _)| d.as_str() <= date_key);
    let rate = if pos == 0 { list.first()?.1 } else { list[pos - 1].1 };
    (rate > 0.0).then_some(rate)
}

/// Загружает операции из базы без всякой записи в неё.
pub fn load_ops(path: &Path) -> Result<(Vec<OpRow>, LoadInfo), String> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("{path:?}: {e}"))?;

    let national_id: i64 = conn
        .query_row(
            "SELECT id FROM currencies WHERE is_national = 1 LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let mut rates: HashMap<i64, Vec<(String, f64)>> = HashMap::new();
    {
        let mut st = conn
            .prepare("SELECT currency_id, date, amount, nominal FROM rates")
            .map_err(|e| e.to_string())?;
        let rows = st
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, f64>(2)?,
                    r.get::<_, i64>(3)?,
                ))
            })
            .map_err(|e| e.to_string())?;
        for item in rows {
            let (cur, date, amount, nominal) = item.map_err(|e| e.to_string())?;
            let Some(key) = date_to_key(&date) else { continue };
            let n = if nominal > 0 { nominal as f64 } else { 1.0 };
            rates.entry(cur).or_default().push((key, amount / n));
        }
        for list in rates.values_mut() {
            list.sort_by(|a, b| a.0.cmp(&b.0));
        }
    }

    let sql = "SELECT o.id, o.date, COALESCE(a.name, ''), COALESCE(c.name, ''), \
               COALESCE(d.name, ''), o.contents, o.sum, COALESCE(cur.name, ''), \
               o.currency_id, o.is_income, o.account_id \
               FROM operations o \
               LEFT JOIN accounts a ON a.id = o.account_id \
               LEFT JOIN categories c ON c.id = o.category_id \
               LEFT JOIN destinations d ON d.id = o.destination_id \
               LEFT JOIN currencies cur ON cur.id = o.currency_id \
               ORDER BY substr(o.date, 7, 4) || substr(o.date, 4, 2) || substr(o.date, 1, 2) DESC, o.id DESC";
    let mut st = conn.prepare(sql).map_err(|e| e.to_string())?;
    let rows = st
        .query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, f64>(6)?,
                r.get::<_, String>(7)?,
                r.get::<_, i64>(8)?,
                r.get::<_, i64>(9)? == 1,
                r.get::<_, i64>(10)?,
            ))
        })
        .map_err(|e| e.to_string())?;

    let mut out: Vec<OpRow> = Vec::new();
    for item in rows {
        let (id, date, account, category, destination, contents, sum, currency, cur_id, is_income, account_id) =
            item.map_err(|e| e.to_string())?;
        let rub = if cur_id == national_id && national_id != 0 {
            Some(sum)
        } else {
            date_to_key(&date).and_then(|key| rate_on(&rates, cur_id, &key).map(|rate| sum * rate))
        };
        out.push(OpRow {
            id,
            account_id,
            date,
            account,
            category,
            destination,
            contents,
            sum,
            currency,
            rub,
            balance: None,
            is_income,
        });
    }

    // Баланс по счёту: хронологический накопительный итог в национальной валюте.
    let mut chrono: Vec<usize> = (0..out.len()).collect();
    chrono.sort_by(|&a, &b| {
        let ka = date_to_key(&out[a].date).unwrap_or_default();
        let kb = date_to_key(&out[b].date).unwrap_or_default();
        ka.cmp(&kb)
            .then_with(|| out[a].id.cmp(&out[b].id))
    });
    let mut balances: HashMap<i64, Option<f64>> = HashMap::new();
    let mut running: HashMap<i64, f64> = HashMap::new();
    for ix in chrono {
        let row = &out[ix];
        let acc = row.account_id;
        let signed = if row.is_income { row.rub } else { row.rub.map(|v| -v) };
        if let Some(v) = signed {
            let cur = running.entry(acc).or_default();
            *cur += v;
            balances.insert(row.id, Some(*cur));
        } else {
            balances.insert(row.id, None);
        }
    }
    let without_rate = out.iter().filter(|r| r.rub.is_none()).count();
    for row in &mut out {
        row.balance = balances.get(&row.id).copied().flatten();
    }

    let info = LoadInfo {
        path: path.to_path_buf(),
        rows: out.len(),
        without_rate,
    };
    Ok((out, info))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_real_db_with_cyrillic() {
        let (rows, info) = load_default().expect("база должна открываться");
        assert!(info.rows > 0, "в базе нет операций");
        assert!(
            rows.iter().any(|r| {
                [&r.account, &r.category, &r.destination, &r.contents, &r.currency]
                    .iter()
                    .any(|s| s.chars().any(|c| !c.is_ascii()))
            }),
            "не найдены русские названия"
        );
        println!("строк: {}, без курса: {}", info.rows, info.without_rate);
        for r in rows.iter().take(5) {
            println!(
                "{} | {} | {} | {} | {:.2} | {:?} | {:?}",
                r.date, r.account, r.category, r.contents, r.sum, r.rub, r.balance
            );
        }
    }
}
