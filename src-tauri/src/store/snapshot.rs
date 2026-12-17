//! Обобщённый механизм снимков таблиц для «Отменить».
//!
//! Каждый репозиторий, поддерживающий откат, реализует [`SnapshotTable`]:
//! снятие строк в порядке id, очистку таблицы и восстановление с сохранением
//! идентификаторов (чтобы не рвать внешние ключи). [`Snapshot`] хранит
//! последнюю копию строк и умеет откатывать таблицу.
//!
//! Две стратегии восстановления:
//! - полное (`restore`): очистка + вставка с id — для справочников,
//!   на которые не ссылаются внешние ключи либо ссылки восстанавливаются теми же id;
//! - мягкое (`restore_soft`): правка существующих строк + удаление лишних,
//!   без пересоздания id — для валют, на которые ссылаются счета и операции.

use std::sync::Mutex;
use rusqlite::Connection;
use super::StoreResult;

/// Контракт таблицы, поддерживающей снятие/восстановление снимка.
pub trait SnapshotTable {
    /// Тип строки таблицы.
    type Row: Clone;

    /// Снимок всех строк в порядке возрастания id.
    fn capture(&self, conn: &Connection) -> StoreResult<Vec<Self::Row>>;

    /// Очищает таблицу (и связанные, если нужно).
    fn clear(&self, conn: &Connection) -> StoreResult<usize>;

    /// Восстанавливает строки с сохранением id: очистка + вставка в транзакции.
    fn restore(&self, conn: &mut Connection, rows: &[Self::Row]) -> StoreResult<()>;

    /// Мягкое восстановление: правка существующих строк, удаление лишних,
    /// без пересоздания id (для таблиц, на которые ссылаются внешние ключи).
    fn restore_soft(&self, conn: &mut Connection, rows: &[Self::Row]) -> StoreResult<()>;
}

/// Снимок одной таблицы под мьютексом.
pub struct Snapshot<T: SnapshotTable> {
    table: T,
    rows: Mutex<Option<Vec<T::Row>>>,
}

impl<T: SnapshotTable> Snapshot<T> {
    /// Создаёт пустой снимок для таблицы.
    pub const fn new(table: T) -> Self {
        Self { table, rows: Mutex::new(None) }
    }

    /// Снимает текущее состояние таблицы.
    pub fn take(&self, conn: &Connection) {
        let rows = self.table.capture(conn).unwrap_or_default();
        *self.rows.lock().unwrap() = Some(rows);
    }

    /// Копия снятых строк.
    pub fn rows(&self) -> Option<Vec<T::Row>> {
        self.rows.lock().unwrap().clone()
    }

    /// Откатывает таблицу к снимку (полная стратегия); `false`, если снимка нет.
    pub fn undo(&self, conn: &mut Connection) -> bool {
        let Some(rows) = self.rows() else { return false };
        without_cascade(conn, |c| self.table.restore(c, &rows)).is_ok()
    }

    /// Мягкий откат: правка существующих строк без пересоздания id.
    pub fn undo_soft(&self, conn: &mut Connection) -> bool {
        let Some(rows) = self.rows() else { return false };
        without_cascade(conn, |c| self.table.restore_soft(c, &rows)).is_ok()
    }
}

// ---------- without_cascade ----------
/// Выполнить восстановление при выключенном каскаде внешних ключей.
///
/// Восстановление идёт как `DELETE` + `INSERT` (см. [`SnapshotTable::restore`]),
/// поэтому промежуточное удаление счетов, категорий или валют каскадом уносит
/// операции (`operations.account_id` объявлен `ON DELETE CASCADE`). Итоговое
/// состояние совпадает со снимком, так что целостность восстанавливается сама;
/// каскад нужен только на время отката и его выключаем. `PRAGMA foreign_keys`
/// нельзя менять внутри транзакции, поэтому переключаем до и после `f`.
fn without_cascade<F>(conn: &mut Connection, f: F) -> StoreResult<()>
where
    F: FnOnce(&mut Connection) -> StoreResult<()>,
{
    conn.execute_batch("PRAGMA foreign_keys = OFF;")?;
    let result = f(conn);
    let restored = conn.execute_batch("PRAGMA foreign_keys = ON;");
    result?;
    restored?;
    Ok(())
}
