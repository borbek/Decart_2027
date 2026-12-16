//! Модель курса валюты (таблица `rates`).

use rusqlite::Row;

/// Строка таблицы `rates`: курс валюты на дату.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rate {
    pub id: i64,
    /// Дата курса в формате ДД.ММ.ГГГГ.
    pub date: String,
    pub currency_id: i64,
    /// Номинал: сколько единиц валюты входит в курс.
    pub nominal: i64,
    /// Курс в национальной валюте за номинал.
    pub amount: f64,
}

impl Rate {
    /// Читает строку результата по порядку колонок
    /// [`crate::store::rates::COLS`].
    pub fn from_row(r: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: r.get(0)?,
            date: r.get(1)?,
            currency_id: r.get(2)?,
            nominal: r.get(3)?,
            amount: r.get(4)?,
        })
    }
}
