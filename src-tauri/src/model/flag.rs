//! Модель метки операции (таблица `flags`).

use rusqlite::Row;

/// Строка таблицы `flags`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Flag {
    pub id: i64,
    pub name: String,
    /// Индекс значка.
    pub icon: i64,
    /// Индекс цвета палитры (0 — без цвета).
    pub color: i64,
    pub notes: String,
}

impl Flag {
    /// Читает строку результата по порядку колонок
    /// [`crate::store::flags::COLS`].
    pub fn from_row(r: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: r.get(0)?,
            name: r.get(1)?,
            icon: r.get(2)?,
            color: r.get(3)?,
            notes: r.get(4)?,
        })
    }
}
