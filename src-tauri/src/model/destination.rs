//! Модель назначения платежа (таблица `destinations`).

use rusqlite::Row;

/// Строка таблицы `destinations`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Destination {
    pub id: i64,
    pub name: String,
    /// Родительское назначение (0 — корень).
    pub parent_id: i64,
    /// Признак подуровня (есть родитель).
    pub is_sub: bool,
    pub notes: String,
}

impl Destination {
    /// Читает строку результата по порядку колонок
    /// [`crate::store::destinations::COLS`].
    pub fn from_row(r: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: r.get(0)?,
            name: r.get(1)?,
            parent_id: r.get(2)?,
            is_sub: r.get::<_, i64>(3)? == 1,
            notes: r.get(4)?,
        })
    }
}
