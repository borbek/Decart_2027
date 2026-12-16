//! Универсальные модели базы Decart 2.0, независимые от СУБД.
//!
//! Спроектированы так, чтобы основная программа (Decart_2026) могла
//! брать эти структуры напрямую и записывать в любую БД; формат хранения
//! не зафиксирован — здесь только логическая модель.
//!
//! Дополнительно к логическим полям каждая сущность несёт `off` (смещение
//! в расшифрованном файле) и `raw` (исходные байты записи) — они нужны для
//! сверки с эталоном и для экспорта в sqlite-копию, повторяющую Go-версию.

/// Валюта.
#[derive(Debug, Clone, Default)]
pub struct Currency {
    pub id: u32,
    pub name: String,
    pub iso: u32,
    pub digits: u32,
    pub national: u32,
    pub off: usize,
    pub raw: Vec<u8>,
}

/// Курс валюты на дату.
#[derive(Debug, Clone, Default)]
pub struct CurrencyRate {
    pub currency_id: u32,
    pub date_raw: u32,
    pub national: f64,
    pub foreign_in: f64,
    pub off: usize,
    pub raw: Vec<u8>,
}

/// Настройка «Начисление процентов» счёта (класс CDataPercentRates).
#[derive(Debug, Clone, Default)]
pub struct PercentRate {
    pub id: u32,
    pub account_id: u32,
    /// Код размерности (поле на +14): 0=год, 1=квартал, 2=месяц, 3=неделя, 4=день.
    /// (обратный индекс — подтверждено эталонами).
    pub unit: u32,
    /// Числовое значение (период в единицах размерности, либо ставка % в год).
    pub value: f64,
    /// Роль записи: "period" (период начисления) или "rate" (процентная ставка).
    /// Для v2 определяется по фиксированному id записи
    /// (0x7F437E90=period, 0x63CA75A2=rate); для v1 — период это первый
    /// tagless объект, ставка — запись тег 0B 80.
    pub kind: String,
    pub off: usize,
    pub raw: Vec<u8>,
}

/// Счёт / вкладка из objects (тег 1 = вкладка, тег 2 = реальный счёт).
#[derive(Debug, Clone, Default)]
pub struct Account {
    pub id: u32,
    pub name: String,
    pub tag: u32,
    /// Тип вкладки (tag 1): 0=простая, 1=счётовая, 2=Долги, 3=Ссуды.
    pub tab_type: u32,
    /// Родительский счёт (parent_id), если счёт вложен в другой (например,
    /// «ВТБ карта» привязан к «ВТБ»). В строке счёта это поле следующее за
    /// `[id][tag 80][id]`.
    pub parent_id: u32,
    /// Банковские реквизиты счёта (расчётный счёт, корсчёт, БИК) — извлекаются
    /// из tagless-объекта банка, связанного со счётом.
    pub reqs: AccountReqs,
    pub off: usize,
    pub raw: Vec<u8>,
}

/// Банковские реквизиты счёта.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AccountReqs {
    /// Название банка (например «ВТБ»).
    pub bank: String,
    /// Расчётный счёт (ACCOUNT_BANK_NUM).
    pub num: String,
    /// Корреспондентский счёт (ACCOUNT_BANK_CORR).
    pub corr: String,
    /// БИК (ACCOUNT_BANK_BIK).
    pub bik: String,
}

/// Адресат операции.
#[derive(Debug, Clone, Default)]
pub struct Address {
    pub id: u32,
    pub parent_id: u32,
    pub name: String,
    pub off: usize,
    pub raw: Vec<u8>,
}

/// Назначение операции.
#[derive(Debug, Clone, Default)]
pub struct Destination {
    pub id: u32,
    pub name: String,
    pub off: usize,
    pub raw: Vec<u8>,
}

/// Категория операции (с иерархией).
#[derive(Debug, Clone, Default)]
pub struct Category {
    pub id: u32,
    pub parent_id: u32,
    pub name: String,
    pub tag: u32,
    pub off: usize,
    pub raw: Vec<u8>,
}

/// Флаг операции.
#[derive(Debug, Clone, Default)]
pub struct Flag {
    pub id: u32,
    pub name: String,
    pub color: u32,
    pub sign: u32,
    /// Класс флага (в бинарнике не сохраняется — 0).
    pub class: u32,
    pub off: usize,
    pub raw: Vec<u8>,
}

/// Раздел базы (тег 10 80).
#[derive(Debug, Clone, Default)]
pub struct Section {
    pub id: u32,
    pub name: String,
    pub off: usize,
    pub raw: Vec<u8>,
}

/// Операция.
#[derive(Debug, Clone, Default)]
pub struct Operation {
    pub id: u32,
    pub parent_id: u32,
    pub section_id: u32,
    pub account_id: u32,
    pub card_id: u32,
    pub address_id: u32,
    pub category_id: u32,
    pub destination_id: u32,
    pub money: f64,
    pub date_raw: u32,
    pub contents: String,
    pub notes: String,
    pub sdate_raw: u32,
    pub tag_key: u32,
    pub off: usize,
    pub raw: Vec<u8>,
}

/// Связь «операция → флаг».
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OperationFlagLink {
    pub key_val: u32,
    pub op_id: u32,
    pub flag_id: u32,
    pub off: usize,
}

/// Имя класса с id (inline-класс `[id][FF FF 00 00][len][имя]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Class {
    pub id: u32,
    pub name: String,
    pub off: usize,
}

/// Сырой объект словаря для таблицы objects (как в Go):
/// `[id][tag 80][id][0000][len][name]`.
#[derive(Debug, Clone)]
pub struct RawObject {
    pub off: usize,
    pub id: u32,
    pub name: String,
    pub tag: u32,
    pub raw: Vec<u8>,
}

/// v1: запись-маркер (records).
#[derive(Debug, Clone)]
pub struct V1Record {
    pub off: usize,
    pub typ: u32,
    pub data: Vec<u8>,
}

/// v1: страница данных (pages).
#[derive(Debug, Clone)]
pub struct V1Page {
    pub off: usize,
    pub typ: u32,
    pub size: usize,
    pub data: Vec<u8>,
}

/// v1: слот страницы (slots).
#[derive(Debug, Clone)]
pub struct V1Slot {
    pub page: usize,
    pub kind: u32,
    pub idx: usize,
    pub id_a: u32,
    pub id_b: u32,
    pub v1: u32,
    pub v2: u32,
    pub raw: Vec<u8>,
}

/// v1: ссылка страницы (refs).
#[derive(Debug, Clone)]
pub struct V1Ref {
    pub page: usize,
    pub idx: usize,
    pub id_a: u32,
    pub id_b: u32,
    pub raw: Vec<u8>,
}

/// v1: companion-список страницы (page_comp).
#[derive(Debug, Clone)]
pub struct V1Comp {
    pub page: usize,
    pub kind: u32,
    pub idx: usize,
    pub id: u32,
}

/// v1: привязка страницы к полю (page_field).
#[derive(Debug, Clone)]
pub struct V1PageField {
    pub page: usize,
    pub field_id: u32,
    pub nops: usize,
}

/// v1: флаги страницы (page_flags).
#[derive(Debug, Clone)]
pub struct V1PageFlag {
    pub page: usize,
    pub idx: usize,
    pub op_id: u32,
}

/// Полная модель базы, полученная разбором .DX.
#[derive(Debug, Clone, Default)]
pub struct DecartDb {
    pub currencies: Vec<Currency>,
    pub rates: Vec<CurrencyRate>,
    pub percent_rates: Vec<PercentRate>,
    pub accounts: Vec<Account>,
    pub addresses: Vec<Address>,
    pub destinations: Vec<Destination>,
    pub categories: Vec<Category>,
    pub flags: Vec<Flag>,
    pub sections: Vec<Section>,
    pub op_flags: Vec<OperationFlagLink>,
    /// Все inline-классы (id + имя + off).
    pub classes: Vec<Class>,
    /// Сырые объекты словаря (дискретизация тегов 1..8) для таблицы objects.
    pub objects: Vec<RawObject>,
    /// Формула из заголовка БД.
    pub formula: Option<String>,
    /// Версия из заголовка БД.
    pub version: Option<u32>,
    /// Операции.
    pub operations: Vec<Operation>,
    /// v1: маркерные записи (records).
    pub v1_records: Vec<V1Record>,
    /// v1: страницы (pages).
    pub v1_pages: Vec<V1Page>,
    /// v1: слоты (slots).
    pub v1_slots: Vec<V1Slot>,
    /// v1: ссылки (refs).
    pub v1_refs: Vec<V1Ref>,
    /// v1: companion-списки (page_comp).
    pub v1_comps: Vec<V1Comp>,
    /// v1: глобальный список записей @0x4B2 (global_records).
    pub v1_global_records: Vec<u32>,
    /// v1: каталог полей @0x307F3 (catalog).
    pub v1_catalog: Vec<u32>,
    /// v1: operation flags (operations) — id + имя.
    pub v1_operations: Vec<(u32, String, usize)>,
    /// v1: привязки страниц к полям (page_field).
    pub v1_page_fields: Vec<V1PageField>,
    /// v1: флаги страниц (page_flags).
    pub v1_page_flags: Vec<V1PageFlag>,
}

impl DecartDb {
    /// Вернуть имя счёта по id (из accounts), если есть.
    pub fn account_name(&self, id: u32) -> Option<&str> {
        self.accounts.iter().find(|a| a.id == id).map(|a| a.name.as_str())
    }
    /// Вернуть имя адресата по id.
    pub fn address_name(&self, id: u32) -> Option<&str> {
        self.addresses.iter().find(|a| a.id == id).map(|a| a.name.as_str())
    }
    /// Вернуть имя категории по id.
    pub fn category_name(&self, id: u32) -> Option<&str> {
        self.categories.iter().find(|a| a.id == id).map(|a| a.name.as_str())
    }
    /// Вернуть имя назначения по id.
    pub fn destination_name(&self, id: u32) -> Option<&str> {
        self.destinations.iter().find(|a| a.id == id).map(|a| a.name.as_str())
    }
    /// Вернуть имя флага по id.
    pub fn flag_name(&self, id: u32) -> Option<&str> {
        self.flags.iter().find(|a| a.id == id).map(|a| a.name.as_str())
    }
    /// Вернуть имя раздела по id.
    pub fn section_name(&self, id: u32) -> Option<&str> {
        self.sections.iter().find(|a| a.id == id).map(|a| a.name.as_str())
    }
}