//! Модель категории операций (таблица `categories`).

use rusqlite::Row;

/// Строка таблицы `categories`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Category {
    pub id: i64,
    pub name: String,
    /// Родительская категория (0 — корень).
    pub parent_id: i64,
    /// Направление: 0 — доход, 1 — расход, 2 — перевод.
    pub direction: i64,
    /// Признак подуровня (есть родитель).
    pub is_sub: bool,
    pub notes: String,
}

impl Category {
    /// Читает строку результата по порядку колонок
    /// [`crate::store::categories::COLS`].
    pub fn from_row(r: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: r.get(0)?,
            name: r.get(1)?,
            parent_id: r.get(2)?,
            direction: r.get(3)?,
            is_sub: r.get::<_, i64>(4)? == 1,
            notes: r.get(5)?,
        })
    }
}
