//! Модель закладки (таблица `bookmarks`).
//!
//! Закладка — сохранённый вид главного окна: тип (счёт или закладка),
//! видимость, режим сортировки, фильтр и набор видимых колонок.

use rusqlite::Row;

/// Строка таблицы `bookmarks`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bookmark {
    pub id: i64,
    pub name: String,
    pub visible: bool,
    pub sort_mode: i32,
    pub apply_filter: bool,
    /// Набор видимых колонок таблицы: строка «0/1».
    pub cols: String,
    /// Сохранённый фильтр (сериализуется `filter_settings`).
    pub filter: String,
    /// Тип: 0 — обычная, 2 — «Долги», 3 — «Ссуды», 4 — «Налоговая декларация».
    pub btype: i64,
    /// Группа закладок (визуальная организация).
    pub group_id: i64,
}

impl Bookmark {
    /// Читает строку результата по порядку колонок
    /// [`crate::store::bookmarks::COLS`].
    pub fn from_row(r: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: r.get(0)?,
            name: r.get(1)?,
            visible: r.get::<_, i64>(2)? == 1,
            sort_mode: r.get::<_, i64>(3)? as i32,
            apply_filter: r.get::<_, i64>(4)? == 1,
            cols: r.get(5)?,
            filter: r.get(6)?,
            btype: r.get(7)?,
            group_id: r.get(8)?,
        })
    }
}
