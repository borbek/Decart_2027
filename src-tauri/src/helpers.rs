//! Декарт 2026 — вспомогательные функции: даты, числа, строки.
//!
//! Форматирование/разбор сумм и дат, ключи сортировки дат для SQL, календарная
//! арифметика, подписи фильтра и утилиты колонок и справочников.

use crate::ui_model::ListModel;
use std::collections::HashMap;
use rusqlite::{params, Connection};
use chrono::Datelike;
use crate::{ ComboItem, FilterDraft };

// ---------- to_ss ----------
/// Преобразует &str в String.
pub fn to_ss(s: &str) -> String {
    String::from(s)
}

// ---------- f64_to_str ----------
/// Форматирует число с двумя знаками и запятой-разделителем.
pub fn f64_to_str(v: f64) -> String {
    format!("{:.2}", v).replace('.', ",")
}

// ---------- parse_f64 ----------
/// Разбирает сумму из текста (пробелы убираются, запятая = точка); при ошибке 0.
pub fn parse_f64(s: &str) -> f64 {
    s.trim()
        .replace(' ', "")
        .replace(',', ".")
        .parse()
        .unwrap_or(0.0)
}

// ---------- digits_of_currency ----------
/// Число знаков после запятой для валюты (по умолчанию 2).
pub fn digits_of_currency(conn: &Connection, id: i64) -> i32 {
    conn.query_row("SELECT digits FROM currencies WHERE id = ?1", params![id], |r| r.get(0))
        .unwrap_or(2)
}

// ---------- format_amount ----------
/// Форматирует сумму по числу знаков валюты, с запятой-разделителем.
pub fn format_amount(conn: &Connection, v: f64, currency_id: i64) -> String {
    format_amount_digits(v, digits_of_currency(conn, currency_id))
}

// ---------- format_amount_digits ----------
/// Форматирует сумму по уже известному числу знаков валюты; без обращения к БД.
pub fn format_amount_digits(v: f64, digits: i32) -> String {
    let d = digits as usize;
    let mut out = format!("{:.*}", d.min(6), v);
    // точечный разделитель -> запятая
    if let Some(p) = out.find('.') {
        out.replace_range(p..p + 1, ",");
    }
    out
}

// ---------- currency_map ----------
/// Карта валют: id -> (число знаков, краткое обозначение — последнее слово названия).
/// Позволяет форматировать суммы строк без запроса к БД на каждую строку.
pub fn currency_map(conn: &Connection) -> HashMap<i64, (i32, String)> {
    let mut map = HashMap::new();
    if let Ok(mut st) = conn.prepare("SELECT id, digits, name FROM currencies")
        && let Ok(rows) = st.query_map([], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, i32>(1)?, r.get::<_, String>(2)?))
        }) {
        for (id, digits, name) in rows.flatten() {
            let short = name.split_whitespace().last().unwrap_or_default().to_string();
            map.insert(id, (digits, short));
        }
    }
    map
}

// ---------- parse_date_rus ----------
/// Разбирает дату «ДД.ММ.ГГГГ» в (год, месяц, день).
pub fn parse_date_rus(s: &str) -> Option<(i32, u32, u32)> {
    // формат ДД.ММ.ГГГГ
    let parts: Vec<&str> = s.split('.').collect();
    if parts.len() != 3 {
        return None;
    }
    let d: u32 = parts[0].trim().parse().ok()?;
    let m: u32 = parts[1].trim().parse().ok()?;
    let y: i32 = parts[2].trim().parse().ok()?;
    Some((y, m, d))
}

// ---------- date_to_rus ----------
/// Собирает строку даты «ДД.ММ.ГГГГ» из компонентов.
pub fn date_to_rus(y: i32, m: u32, d: u32) -> String {
    format!("{:02}.{:02}.{:04}", d, m, y)
}

// ---------- date_to_key ----------
/// Ключ ГГГГММДД для корректного сравнения/сортировки дат; None — дата не разобрана.
// Дата хранится как ДД.ММ.ГГГГ, поэтому строковое сравнение даёт неверный
// порядок между годами. Ключ ГГГГММДД сортируется лексикографически корректно.
pub fn date_to_key(s: &str) -> Option<String> {
    let (y, m, d) = parse_date_rus(s)?;
    Some(format!("{:04}{:02}{:02}", y, m, d))
}

// ---------- date_key_sql ----------
/// SQL-выражение ключа сортировки для колонки с датой ДД.ММ.ГГГГ.
// SQL-выражение, превращающее колонку с датой ДД.ММ.ГГГГ в сортируемый ключ.
pub fn date_key_sql(col: &str) -> String {
    format!("(substr({c},7,4)||substr({c},4,2)||substr({c},1,2))", c = col)
}

// ---------- rub_rate_opt ----------
/// Курс валюты к национальной на дату: последний известный не позже даты,
/// иначе самый ранний. `None` — курса нет вовсе (у валюты нет ни одной записи
/// или дата не разобрана): «единицу по умолчанию» не подставляем, иначе сумма
/// в валюте молча выдавалась бы за рубли один к одному.
// Таблица `table` отсортирована по дате (см. `RateRepo::rate_table`).
pub fn rub_rate_opt(table: &HashMap<i64, Vec<(String, f64)>>, cur: i64, date: &str) -> Option<f64> {
    let key = date_to_key(date)?;
    let list = table.get(&cur)?;
    let pos = list.partition_point(|(d, _)| *d <= key);
    let rate = if pos == 0 { list.first()?.1 } else { list[pos - 1].1 };
    if rate > 0.0 { Some(rate) } else { None }
}

// ---------- days_in_month ----------
/// Число дней в месяце указанного года.
pub fn days_in_month(year: i32, month: u32) -> u32 {
    let (y, m) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
    let date = chrono::NaiveDate::from_ymd_opt(y, m, 1).unwrap();
    date.pred_opt().unwrap().day()
}

// ---------- weekday_index ----------
/// День недели 1-го числа месяца (0 — понедельник, 6 — воскресенье).
pub fn weekday_index(year: i32, month: u32) -> i32 {
    // 0 = понедельник ... 6 = воскресенье
    match chrono::NaiveDate::from_ymd_opt(year, month, 1) {
        Some(d) => d.weekday().num_days_from_monday() as i32,
        None => 0,
    }
}

// ---------- build_calendar ----------
/// Сетка 6×7 календаря месяца и индекс «сегодня» (-1, если месяц другой).
pub fn build_calendar(year: i32, month: u32) -> (Vec<String>, i32) {
    let year = if month == 0 { year - 1 } else { year };
    let month = if month == 0 { 12 } else { month };
    let dim = days_in_month(year, month);
    let start_wd = weekday_index(year, month);

    let mut cells = Vec::with_capacity(42);
    for i in 0..42 {
        let day = (i - start_wd) + 1;
        if (1..=dim as i32).contains(&day) {
            cells.push(to_ss(&day.to_string()));
        } else {
            cells.push(to_ss(""));
        }
    }
    // индекс сегодня
    let today = chrono::Local::now();
    let mut today_idx = -1;
    if today.year() == year && today.month() == month {
        let d = today.day() as i32;
        today_idx = d - 1 + start_wd;
    }
    (cells, today_idx)
}

// ---------- national_currency_id ----------
/// id национальной валюты (по умолчанию 1).
pub fn national_currency_id(conn: &Connection) -> i64 {
    conn.query_row("SELECT id FROM currencies WHERE is_national = 1 LIMIT 1", [], |r| r.get(0))
        .unwrap_or(1)
}

// ---------- name_by_id ----------
/// Название записи справочника по id; `table` — только внутренние имена
/// таблиц (accounts, categories, destinations, addresses, flags, currencies).
pub fn name_by_id(conn: &Connection, table: &str, id: i64) -> Option<String> {
    if id <= 0 {
        return None;
    }
    let sql = format!("SELECT name FROM {} WHERE id = ?1", table);
    conn.query_row(&sql, params![id], |r| r.get::<_, String>(0)).ok()
}

// ---------- filter_label ----------
/// Текстовая подпись текущего фильтра таблицы операций: период, счёт,
/// категория, назначение, адресат, метка, направление, содержание.
pub fn filter_label(conn: &Connection, d: &FilterDraft) -> String {
    let mut parts = Vec::new();
    let from = d.from.to_string();
    let to = d.to.to_string();
    let from = from.trim();
    let to = to.trim();
    if !from.is_empty() || !to.is_empty() {
        parts.push(format!(
            "период {} — {}",
            if from.is_empty() { "…" } else { from },
            if to.is_empty() { "…" } else { to },
        ));
    }
    if d.account_id > 0 {
        let name = name_by_id(conn, "accounts", d.account_id as i64)
            .unwrap_or_else(|| format!("#{}", d.account_id));
        parts.push(format!("счёт: {name}"));
    }
    if d.category_id > 0 {
        let name = name_by_id(conn, "categories", d.category_id as i64)
            .unwrap_or_else(|| format!("#{}", d.category_id));
        parts.push(format!("категория: {name}"));
    }
    if d.destination_id > 0 {
        let name = name_by_id(conn, "destinations", d.destination_id as i64)
            .unwrap_or_else(|| format!("#{}", d.destination_id));
        parts.push(format!("назначение: {name}"));
    }
    if d.address_id > 0 {
        let name = name_by_id(conn, "addresses", d.address_id as i64)
            .unwrap_or_else(|| format!("#{}", d.address_id));
        parts.push(format!("адресат: {name}"));
    }
    if d.flag_id > 0 {
        let name = name_by_id(conn, "flags", d.flag_id as i64)
            .unwrap_or_else(|| format!("#{}", d.flag_id));
        parts.push(format!("метка: {name}"));
    }
    match d.direction {
        1 => parts.push("приход".into()),
        2 => parts.push("расход".into()),
        3 => parts.push("перевод".into()),
        _ => {}
    }
    let contents = d.contents.to_string();
    let contents = contents.trim();
    if !contents.is_empty() {
        parts.push(format!("содержит «{}»", contents));
    }
    if parts.is_empty() {
        "Фильтр: нет".into()
    } else {
        format!("Фильтр: {}", parts.join("; "))
    }
}

// ---------------------------------------------------------------------------
// Главный обработчик
// ---------------------------------------------------------------------------
// ---------- index_of ----------
/// Индекс элемента комбобокса по id (-1, если не найден).
pub fn index_of(model: &ListModel<ComboItem>, id: i32) -> i32 {
    for i in 0..model.row_count() {
        if let Some(item) = model.row_data(i)
            && item.id == id {
                return i as i32;
            }
    }
    -1
}

// ---------- period_index ----------
/// Индекс периода простого списка (none/daily/weekly/monthly).
pub fn period_index(periodicity: &str, _interval: i32) -> i32 {
    match periodicity {
        "none" | "" => 0,
        "daily" => 1,
        "weekly" => 2,
        "monthly" => 3,
        _ => 0,
    }
}

// ---------- period_from_index ----------
/// Обратное к period_index: (periodicity, interval) по индексу.
pub fn period_from_index(idx: i32) -> (String, i32) {
    match idx {
        1 => ("daily".to_string(), 1),
        2 => ("weekly".to_string(), 1),
        3 => ("monthly".to_string(), 1),
        _ => ("".to_string(), 0),
    }
}

// ---------- props_period_index ----------
/// Индекс периода окна свойств по строке periodicity (-1 — не периодическая).
// Вид периода для окна «Свойства операции»: год, квартал, месяц, неделя, день.
pub fn props_period_index(periodicity: &str) -> i32 {
    match periodicity {
        "year" | "annual" | "yearly" => 0,
        "quarter" | "quarterly" => 1,
        "month" | "monthly" => 2,
        "week" | "weekly" => 3,
        "day" | "daily" => 4,
        _ => -1,
    }
}

// ---------- props_period_from_index ----------
/// Строка periodicity по индексу периода окна свойств.
pub fn props_period_from_index(idx: i32) -> &'static str {
    match idx {
        0 => "year",
        1 => "quarter",
        2 => "month",
        3 => "week",
        4 => "day",
        _ => "",
    }
}

// ---------- today_rus ----------
/// Текущая дата в формате «ДД.ММ.ГГГГ».
pub fn today_rus() -> String {
    let n = chrono::Local::now();
    format!("{:02}.{:02}.{:04}", n.day(), n.month(), n.year())
}

// ---------- today_ym ----------
/// Текущие (год, месяц).
pub fn today_ym() -> (i32, i32) {
    let t = chrono::Local::now();
    (t.year(), t.month() as i32)
}

// ---------- cell_day ----------
/// День месяца по индексу ячейки календаря; None — ячейка вне месяца.
pub fn cell_day(year: i32, month: u32, idx: i32) -> Option<u32> {
    let start_wd = weekday_index(year, month);
    let day = (idx - start_wd) + 1;
    if (1..=days_in_month(year, month) as i32).contains(&day) {
        Some(day as u32)
    } else {
        None
    }
}

// ---------------------------------------------------------------------------
// Календари
// ---------------------------------------------------------------------------
// Все календари в программе листают месяцы и выбирают день одинаково;
// ниже — общая арифметика, чтобы логика не расползалась по копиям.

// ---------- cal_shift ----------
/// Год и месяц со сдвигом на delta месяцев (переход через границу года).
pub fn cal_shift(year: i32, month: i32, delta: i32) -> (i32, i32) {
    let total = year * 12 + (month - 1) + delta;
    (total.div_euclid(12), total.rem_euclid(12) + 1)
}

// ---------- cal_date ----------
/// Дата ДД.ММ.ГГГГ для ячейки календаря; None — ячейка вне месяца.
pub fn cal_date(year: i32, month: u32, idx: i32) -> Option<String> {
    cell_day(year, month, idx).map(|d| date_to_rus(year, month, d))
}

// ---------------------------------------------------------------------------
// Счета
// ---------------------------------------------------------------------------
// ---------- find_id_by_name ----------
/// id записи справочника по имени (первое совпадение) в уже открытом соединении.
pub fn find_id_by_name(conn: &Connection, table: &str, name: &str) -> Option<i64> {
    let sql = format!("SELECT id FROM {} WHERE name = ?1 ORDER BY id LIMIT 1", table);
    conn.query_row(&sql, params![name], |r| r.get(0)).ok()
}

// ---------------------------------------------------------------------------
// Справочники (общий диалог)
// ---------------------------------------------------------------------------
// ---------- angle_point ----------
/// Координаты точки на окружности радиуса 98 для угла в градусах (pie-диаграмма).
pub fn angle_point(deg: f64) -> (f32, f32) {
    // до 360°, отсчёт от "12 часов" по часовой (стандарт pie)
    let rad = (deg - 90.0).to_radians();
    let r = 98.0f64;
    ((r * rad.cos()) as f32, (r * rad.sin()) as f32)
}

// ---------------------------------------------------------------------------
// Колонки закладок (видимость колонок таблицы операций)
// ---------------------------------------------------------------------------
/// Число колонок таблицы операций (см. порядок в `settingsBookmarkCols`).
pub const COL_COUNT: usize = 14;
/// Индексы колонок в строке видимости `bookmarks.cols` (единый реестр).
pub const COL_DATE: usize = 0;
pub const COL_CATEGORY: usize = 1;
pub const COL_CONTENTS: usize = 2;
pub const COL_ADDRESS: usize = 3;
pub const COL_DESTINATION: usize = 4;
pub const COL_EXPENSE: usize = 5;
pub const COL_INCOME: usize = 6;
/// «Баланс» для обычных закладок, «Остаток» для долгов/ссуд.
pub const COL_BALANCE: usize = 7;
pub const COL_FLAGS: usize = 8;
pub const COL_NOTES: usize = 9;
/// «Счет/Карта» в обычной закладке, «Карта» в счёте/долгах.
pub const COL_ACCOUNT: usize = 10;
pub const COL_CURRENCY: usize = 11;
pub const COL_RUB: usize = 12;
/// «Остаток%» — начисленные проценты на головной строке долга.
pub const COL_REMAIN_PCT: usize = 13;
/// Заголовки колонок по индексам (базовые, без учёта типа вкладки).
pub const COL_TITLES: [&str; COL_COUNT] = [
    "Дата", "Категория", "Содержание", "Адресат", "Назначение", "Расход", "Приход",
    "Баланс", "Метки", "Примечание", "Счет/Карта", "Валюта", "Рубли", "Остаток%",
];
/// Пресет обычной закладки: без «Баланса» и «Остатка%».
pub const COLS_REGULAR: &str = "11111110111110";
/// Пресет закладки-счёта: «Карта», «Валюта» и «Рубли» скрыты.
pub const COLS_ACCOUNT: &str = "11111111100000";
/// Пресет закладок «Долги»/«Ссуды»: все 14 колонок.
pub const COLS_DEBT: &str = "11111111111111";
/// Строка видимости колонок по умолчанию (баланс/остаток и остаток% скрыты).
pub const DEFAULT_COLS: &str = COLS_REGULAR;
/// Фиксированное имя эксклюзивной закладки декларации.
pub const DECL_BOOKMARK_NAME: &str = "Налоговая декларация";

// ---------- preset_cols ----------
/// Строка видимости колонок пресета по типу закладки
/// (0 — обычная, 1 — счёт, 2 — «Долги», 3 — «Ссуды»).
pub fn preset_cols(btype: i64) -> &'static str {
    match btype {
        1 => COLS_ACCOUNT,
        2 | 3 => COLS_DEBT,
        _ => COLS_REGULAR,
    }
}

// ---------- bookmark_cols ----------
/// Видимые колонки сохранённой закладки: полноразмерная строка читается как
/// есть, старая короткая для обычной закладки добивается значениями по
/// умолчанию, для «Долгов»/«Ссуд» заменяется пресетом типа.
pub fn bookmark_cols(btype: i64, s: &str) -> Vec<bool> {
    let t = s.trim();
    if t.chars().count() >= COL_COUNT || (btype == 0 && !t.is_empty()) {
        cols_from_str(t)
    } else {
        cols_from_str(preset_cols(btype))
    }
}

// ---------- cols_from_str ----------
/// Строка из '0'/'1' -> вектор видимости колонок (короткая добивается значениями
/// по умолчанию; старые 11/13-символьные строки поддерживаются).
pub fn cols_from_str(s: &str) -> Vec<bool> {
    let mut v = Vec::with_capacity(COL_COUNT);
    for ch in s.chars().take(COL_COUNT) {
        v.push(ch == '1');
    }
    while v.len() < COL_COUNT {
        // «Баланс/Остаток» (7) и «Остаток%» (13) по умолчанию скрыты.
        v.push(v.len() != 7 && v.len() != 13);
    }
    v
}

// ---------- cols_to_str ----------
/// Вектор видимости колонок -> строка из '0'/'1'.
pub fn cols_to_str(v: &[bool]) -> String {
    let mut s = String::new();
    for &b in v.iter().take(COL_COUNT) {
        s.push(if b { '1' } else { '0' });
    }
    while s.len() < COL_COUNT {
        s.push(if s.len() == 7 || s.len() == 13 { '0' } else { '1' });
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn date_key_orders_across_years() {
        // строковое сравнение самих дат даёт неверный порядок между годами
        assert!("31.12.2025" > "01.01.2026");
        let a = date_to_key("31.12.2025").unwrap();
        let b = date_to_key("01.01.2026").unwrap();
        assert!(a < b);
    }

    #[test]
    fn date_key_orders_within_year() {
        let a = date_to_key("05.03.2026").unwrap();
        let b = date_to_key("21.11.2026").unwrap();
        assert!(a < b);
        assert_eq!(a, "20260305");
    }

    #[test]
    fn date_key_rejects_garbage() {
        assert!(date_to_key("").is_none());
        assert!(date_to_key("2026-01-01").is_none());
    }

    #[test]
    fn date_key_sql_builds_expression() {
        assert_eq!(date_key_sql("o.date"), "(substr(o.date,7,4)||substr(o.date,4,2)||substr(o.date,1,2))");
    }

    #[test]
    fn rus_date_roundtrip() {
        let (y, m, d) = parse_date_rus("22.09.2026").unwrap();
        assert_eq!(date_to_rus(y, m, d), "22.09.2026");
    }

    #[test]
    fn cols_roundtrip() {
        let v = cols_from_str("10101010101010");
        assert_eq!(v.len(), COL_COUNT);
        assert_eq!(cols_to_str(&v), "10101010101010");
        // короткая строка добивается видимыми колонками, кроме «Баланса» и «Остатка%»
        let mut expected = vec![true; COL_COUNT];
        expected[COL_BALANCE] = false;
        expected[COL_REMAIN_PCT] = false;
        assert_eq!(cols_from_str("1"), expected);
        assert_eq!(cols_from_str(DEFAULT_COLS), expected);
        // старая 11-символьная строка «Долгов» даёт полный пресет
        assert!(bookmark_cols(2, "11111111111")[COL_REMAIN_PCT]);
        assert!(bookmark_cols(2, "11111111111")[COL_BALANCE]);
        // старая строка обычной закладки читается с добором по умолчанию
        assert!(!bookmark_cols(0, "11111111111")[COL_REMAIN_PCT]);
    }

    #[test]
    fn cal_shift_crosses_year_boundaries() {
        assert_eq!(cal_shift(2026, 1, -1), (2025, 12));
        assert_eq!(cal_shift(2026, 12, 1), (2027, 1));
        assert_eq!(cal_shift(2026, 6, 0), (2026, 6));
        assert_eq!(cal_shift(2026, 3, -14), (2025, 1));
    }

    #[test]
    fn cal_date_matches_cell_day() {
        // ячейки вне месяца не дают даты
        assert_eq!(cal_date(2026, 2, -1), None);
        // 1 марта 2026 — воскресенье, значит первая ячейка сетки пустая
        let first = (0..42).find_map(|i| cal_date(2026, 3, i));
        assert_eq!(first.as_deref(), Some("01.03.2026"));
    }
}
