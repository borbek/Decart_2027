//! Модель адресата/контрагента (таблица `addresses`).

use rusqlite::Row;

/// Строка таблицы `addresses`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Address {
    pub id: i64,
    pub name: String,
    /// Родительский адресат (0 — корень).
    pub parent_id: i64,
    /// Признак подуровня (есть родитель).
    pub is_sub: bool,
    pub notes: String,
    /// Полное наименование.
    pub full_name: String,
    /// Расчётный счёт.
    pub number: String,
    pub inn: String,
    pub korr: String,
    pub bik: String,
    pub bank: String,
    pub okonh: String,
    pub okpo: String,
    pub legal_address: String,
    pub phone: String,
    pub fax: String,
}

impl Address {
    /// Читает строку результата по порядку колонок
    /// [`crate::store::addresses::COLS`].
    pub fn from_row(r: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: r.get(0)?,
            name: r.get(1)?,
            parent_id: r.get(2)?,
            is_sub: r.get::<_, i64>(3)? == 1,
            notes: r.get(4)?,
            full_name: r.get(5)?,
            number: r.get(6)?,
            inn: r.get(7)?,
            korr: r.get(8)?,
            bik: r.get(9)?,
            bank: r.get(10)?,
            okonh: r.get(11)?,
            okpo: r.get(12)?,
            legal_address: r.get(13)?,
            phone: r.get(14)?,
            fax: r.get(15)?,
        })
    }
}
