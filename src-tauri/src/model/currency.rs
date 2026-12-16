//! Модель валюты (таблица `currencies`).

use rusqlite::Row;

/// Строка таблицы `currencies`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Currency {
    pub id: i64,
    pub name: String,
    /// Числовой код ISO 4217 (840 — доллар США, 978 — евро и т.д.).
    pub iso: i64,
    /// Число разрядов после запятой.
    pub digits: i64,
    /// Национальная валюта (единственная в базе).
    pub is_national: bool,
    /// Признак «не использовать».
    pub disabled: bool,
    /// Признак деноминации.
    pub denominate: bool,
    /// Обозначение (символ/код, например USD).
    pub symbol: String,
    pub notes: String,
}

impl Currency {
    /// Читает строку результата по порядку колонок
    /// [`crate::store::currencies::COLS`].
    pub fn from_row(r: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: r.get(0)?,
            name: r.get(1)?,
            iso: r.get(2)?,
            digits: r.get(3)?,
            is_national: r.get::<_, i64>(4)? == 1,
            disabled: r.get::<_, i64>(5)? == 1,
            denominate: r.get::<_, i64>(6)? == 1,
            symbol: r.get(7)?,
            notes: r.get(8)?,
        })
    }
}
