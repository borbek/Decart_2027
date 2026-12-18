//! Репозиторий закладок: весь SQL по таблице `bookmarks`.

use rusqlite::{ params, Connection };
use crate::db::{ exec_stmt, ExecLogger };
use crate::model::Bookmark;
use super::{ Repository, SnapshotTable, StoreResult };

/// Строка списка вкладок: (id, name, visible, btype, group_id).
pub type BookmarkTabRow = (i64, String, bool, i64, i64);

/// Порядок колонок для чтения через [`Bookmark::from_row`].
/// `COALESCE(filter,'')`: в старых базах `filter` может быть NULL.
pub const COLS: &str = "id, name, visible, sort_mode, apply_filter, cols, COALESCE(filter,''), btype, group_id";

/// Репозиторий таблицы `bookmarks`.
pub struct BookmarkRepo;

impl Repository for BookmarkRepo {
    type Item = Bookmark;

    fn list(&self, conn: &Connection) -> StoreResult<Vec<Bookmark>> {
        let sql = format!("SELECT {COLS} FROM bookmarks ORDER BY name");
        let mut st = conn.prepare(&sql)?;
        st.query_map([], Bookmark::from_row)?.collect::<Result<Vec<_>, _>>()
    }

    fn get(&self, conn: &Connection, id: i64) -> StoreResult<Option<Bookmark>> {
        let sql = format!("SELECT {COLS} FROM bookmarks WHERE id = ?1");
        Ok(conn.query_row(&sql, params![id], Bookmark::from_row).ok())
    }

    fn insert(&self, conn: &Connection, b: &Bookmark) -> StoreResult<i64> {
        conn.execute_logged(
            "INSERT INTO bookmarks (name, visible, sort_mode, apply_filter, cols, filter, btype, group_id) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            params![b.name, b.visible as i64, b.sort_mode as i64, b.apply_filter as i64, b.cols, b.filter, b.btype, b.group_id],
        )?;
        Ok(conn.last_insert_rowid())
    }

    fn update(&self, conn: &Connection, b: &Bookmark) -> StoreResult<usize> {
        conn.execute_logged(
            "UPDATE bookmarks SET name = ?1, visible = ?2, sort_mode = ?3, apply_filter = ?4, \
             cols = ?5, filter = ?6, btype = ?7, group_id = ?8 WHERE id = ?9",
            params![b.name, b.visible as i64, b.sort_mode as i64, b.apply_filter as i64, b.cols, b.filter, b.btype, b.group_id, b.id],
        )
    }

    fn delete(&self, conn: &Connection, id: i64) -> StoreResult<usize> {
        conn.execute_logged("DELETE FROM bookmarks WHERE id = ?1", params![id])
    }
}

impl BookmarkRepo {
    /// Краткий список (id, name) по алфавиту — для комбобоксов.
    pub fn list_summaries(&self, conn: &Connection) -> StoreResult<Vec<(i64, String)>> {
        let mut st = conn.prepare("SELECT id, name FROM bookmarks ORDER BY name")?;
        st.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<Vec<_>, _>>()
    }

    /// Создаёт системные закладки «Долги» (2) и «Ссуды» (3), если их нет.
    /// Это обычные закладки: их можно скрыть или удалить.
    pub fn ensure_debt(&self, conn: &Connection) {
        for (name, btype) in [("Долги", 2), ("Ссуды", 3)] {
            let exists: i64 = conn
                .query_row("SELECT COUNT(*) FROM bookmarks WHERE btype = ?1", params![btype], |r| r.get(0))
                .unwrap_or(0);
            if exists == 0 {
                let _ = conn.execute_logged(
                    "INSERT INTO bookmarks (name, visible, sort_mode, apply_filter, cols, filter, btype) \
                     VALUES (?1, 1, 0, 1, ?2, '', ?3)",
                    params![name, crate::helpers::COLS_DEBT, btype],
                );
            }
        }
    }

    /// Создаёт эксклюзивную закладку «Налоговая декларация» (btype = 4),
    /// если её ещё нет, и возвращает её id.
    pub fn ensure_declaration(&self, conn: &Connection) -> i64 {
        if let Ok(id) = conn.query_row(
            "SELECT id FROM bookmarks WHERE btype = 4 ORDER BY id LIMIT 1",
            [],
            |r| r.get::<_, i64>(0),
        ) {
            return id;
        }
        let _ = conn.execute_logged(
            "INSERT INTO bookmarks (name, visible, sort_mode, apply_filter, cols, filter, btype) \
             VALUES (?1, 1, 0, 0, ?2, '', 4)",
            params![crate::helpers::DECL_BOOKMARK_NAME, crate::helpers::DEFAULT_COLS],
        );
        conn.last_insert_rowid()
    }

    /// Тип закладки по id: 0 — обычная, 2 — «Долги», 3 — «Ссуды», 4 — декларация; при ошибке — 0.
    pub fn btype_of(&self, conn: &Connection, id: i64) -> i64 {
        conn.query_row("SELECT btype FROM bookmarks WHERE id = ?1", params![id], |r| r.get(0))
            .unwrap_or(0)
    }

    /// Признак «применять фильтр» у закладки; при ошибке — false.
    pub fn apply_filter_of(&self, conn: &Connection, id: i64) -> bool {
        conn.query_row("SELECT apply_filter FROM bookmarks WHERE id = ?1", params![id], |r| r.get::<_, i64>(0))
            .map(|v| v == 1)
            .unwrap_or(false)
    }

    /// Сохраняет признак «применять фильтр».
    pub fn set_apply_filter(&self, conn: &Connection, id: i64, on: bool) -> StoreResult<usize> {
        conn.execute_logged("UPDATE bookmarks SET apply_filter = ?1 WHERE id = ?2", params![on as i64, id])
    }

    /// Переключает признак «применять фильтр»; возвращает новое значение.
    pub fn toggle_apply_filter(&self, conn: &Connection, id: i64) -> bool {
        let new_value = !self.apply_filter_of(conn, id);
        let _ = self.set_apply_filter(conn, id, new_value);
        new_value
    }

    /// Набор видимых колонок; при ошибке — по умолчанию.
    pub fn cols_of(&self, conn: &Connection, id: i64) -> String {
        conn.query_row("SELECT cols FROM bookmarks WHERE id = ?1", params![id], |r| r.get(0))
            .unwrap_or_else(|_| crate::helpers::DEFAULT_COLS.into())
    }

    /// Сохраняет набор видимых колонок.
    pub fn set_cols(&self, conn: &Connection, id: i64, cols: &str) -> StoreResult<usize> {
        conn.execute_logged("UPDATE bookmarks SET cols = ?1 WHERE id = ?2", params![cols, id])
    }

    /// Задаёт режим сортировки списков (0 — алфавит, 1 — частота).
    pub fn set_sort_mode(&self, conn: &Connection, id: i64, mode: i64) -> StoreResult<usize> {
        conn.execute_logged("UPDATE bookmarks SET sort_mode = ?1 WHERE id = ?2", params![mode, id])
    }

    /// Переключает видимость системных закладок «Долги»/«Ссуды».
    pub fn toggle_debts_visible(&self, conn: &Connection) -> StoreResult<usize> {
        conn.execute_logged("UPDATE bookmarks SET visible = 1 - visible WHERE btype IN (2, 3)", [])
    }

    /// Прячет закладку.
    pub fn hide(&self, conn: &Connection, id: i64) -> StoreResult<usize> {
        conn.execute_logged("UPDATE bookmarks SET visible = 0 WHERE id = ?1", params![id])
    }

    /// Переносит закладку в группу закладок.
    pub fn set_group(&self, conn: &Connection, id: i64, group_id: i64) -> StoreResult<usize> {
        conn.execute_logged("UPDATE bookmarks SET group_id = ?1 WHERE id = ?2", params![group_id, id])
    }

    /// Список группы по алфавиту — для вкладок.
    pub fn list_for_group(&self, conn: &Connection, group_id: i64) -> StoreResult<Vec<BookmarkTabRow>> {
        let mut st = conn.prepare(
            "SELECT id, name, visible, btype, group_id FROM bookmarks WHERE group_id = ?1 ORDER BY name",
        )?;
        st.query_map(params![group_id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)? == 1, r.get(3)?, r.get(4)?))
        })?.collect::<Result<Vec<_>, _>>()
    }

    /// Копия закладки с новым именем (копия всегда обычная, btype = 0); id копии.
    pub fn copy(&self, conn: &Connection, id: i64, new_name: &str) -> StoreResult<i64> {
        conn.execute_logged(
            "INSERT INTO bookmarks (name, visible, sort_mode, apply_filter, cols, filter, btype) \
             SELECT ?1, visible, sort_mode, apply_filter, cols, filter, 0 FROM bookmarks WHERE id = ?2",
            params![new_name, id],
        )?;
        Ok(conn.last_insert_rowid())
    }

    /// Простое добавление закладки (имя, видимость) — диалог закладок.
    pub fn insert_simple(&self, conn: &Connection, name: &str, visible: bool) -> StoreResult<i64> {
        conn.execute_logged("INSERT INTO bookmarks (name, visible) VALUES (?1, ?2)", params![name, visible as i64])?;
        Ok(conn.last_insert_rowid())
    }
}

/// Снимок/восстановление таблицы `bookmarks` (механизм «Отменить»).
impl SnapshotTable for BookmarkRepo {
    type Row = Bookmark;

    fn capture(&self, conn: &Connection) -> StoreResult<Vec<Bookmark>> {
        let sql = format!("SELECT {COLS} FROM bookmarks ORDER BY id");
        let mut st = conn.prepare(&sql)?;
        st.query_map([], Bookmark::from_row)?.collect::<Result<Vec<_>, _>>()
    }

    fn clear(&self, conn: &Connection) -> StoreResult<usize> {
        conn.execute_logged("DELETE FROM bookmarks", [])
    }

    fn restore(&self, conn: &mut Connection, rows: &[Bookmark]) -> StoreResult<()> {
        let _ = self.clear(conn);
        if rows.is_empty() {
            return Ok(());
        }
        let tx = conn.transaction()?;
        {
            let mut st = tx.prepare(
                "INSERT INTO bookmarks (id, name, visible, sort_mode, apply_filter, cols, filter, btype, group_id) \
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            )?;
            for r in rows {
                exec_stmt(&mut st, params![r.id, r.name, r.visible as i64, r.sort_mode as i64, r.apply_filter as i64, r.cols, r.filter, r.btype, r.group_id])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    fn restore_soft(&self, conn: &mut Connection, rows: &[Bookmark]) -> StoreResult<()> {
        self.restore(conn, rows)
    }
}
