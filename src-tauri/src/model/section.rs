//! Модель раздела (таблица `sections`).
//!
//! Раздел — пользовательский фильтр главного окна с именем.

use rusqlite::Row;

/// Строка таблицы `sections`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Section {
    pub id: i64,
    pub name: String,
    /// Сериализованный фильтр раздела (см. `filter_settings`).
    pub filter: String,
}

impl Section {
    /// Читает строку результата по порядку колонок
    /// [`crate::store::sections::COLS`].
    pub fn from_row(r: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: r.get(0)?,
            name: r.get(1)?,
            filter: r.get(2)?,
        })
    }
}
