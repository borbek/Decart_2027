//! Декарт 2026 — загрузка курсов валют с сайта ЦБ РФ (XML_daily).
//!
//! Скачивает ежедневную выгрузку `XML_daily.asp`, декодирует её из
//! windows-1251 и разбирает в список курсов с датой публикации.

use std::io::Read;

// ---------- CbrRate ----------
/// Один курс валюты из выгрузки ЦБ: цифровой и буквенный коды, название,
/// номинал и стоимость номинала в рублях.
#[derive(Debug, Clone)]
pub struct CbrRate {
    pub num_code: i64,
    pub char_code: String,
    pub name: String,
    pub nominal: i64,
    pub value: f64,
}

/// Адрес ежедневной выгрузки курсов ЦБ РФ (windows-1251).
pub const CBR_URL: &str = "https://www.cbr.ru/scripts/XML_daily.asp";

// ---------- fetch_daily ----------
/// Скачивает и разбирает дневную выгрузку. Возвращает (дата из атрибута
/// Date, список курсов).
pub fn fetch_daily() -> Result<(String, Vec<CbrRate>), String> {
    let resp = ureq::get(CBR_URL)
        .timeout(std::time::Duration::from_secs(30))
        .call()
        .map_err(|e| format!("Загрузка курсов не удалась: {}", e))?;
    let mut bytes: Vec<u8> = Vec::new();
    resp.into_reader()
        .read_to_end(&mut bytes)
        .map_err(|e| format!("Чтение ответа не удалось: {}", e))?;
    // ответ в windows-1251 -> utf-8
    let (xml, _, _) = encoding_rs::WINDOWS_1251.decode(&bytes);
    parse(&xml)
}

// ---------- parse ----------
/// Разбирает XML ЦБ: дата из корневого атрибута `Date` и по элементу
/// `Valute` на каждую валюту; пустой список считается ошибкой.
fn parse(xml: &str) -> Result<(String, Vec<CbrRate>), String> {
    let doc = roxmltree::Document::parse(xml).map_err(|e| format!("Ошибка разбора XML: {}", e))?;
    let root = doc.root_element();
    let date = root.attribute("Date").unwrap_or("").trim().to_string();
    let mut out: Vec<CbrRate> = Vec::new();
    for valute in root.children().filter(|n| n.is_element() && n.tag_name().name() == "Valute") {
        let field = |name: &str| -> Option<String> {
            valute
                .children()
                .find(|n| n.is_element() && n.tag_name().name() == name)
                .and_then(|n| n.text())
                .map(|s| s.trim().to_string())
        };
        let num_code: i64 = field("NumCode").and_then(|s| s.parse().ok()).unwrap_or(0);
        let nominal: i64 = field("Nominal").and_then(|s| s.parse().ok()).unwrap_or(1);
        // значение с десятичной запятой
        let value: f64 = field("Value")
            .and_then(|s| s.replace(',', ".").parse().ok())
            .unwrap_or(0.0);
        out.push(CbrRate {
            num_code,
            char_code: field("CharCode").unwrap_or_default(),
            name: field("Name").unwrap_or_default(),
            nominal,
            value,
        });
    }
    if out.is_empty() {
        return Err("В ответе ЦБ не найдено ни одной валюты".into());
    }
    Ok((date, out))
}