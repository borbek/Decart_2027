//! Слой хранения: репозитории справочников, весь SQL проекта.
//!
//! Каждый репозиторий — stateless-структура с методами, принимающими
//! соединение (обычно из [`crate::db::open_db`]). Ошибки возвращаются
//! как `Result` — ни один репозиторий не паникует и не пишет в UI.

pub mod accounts;
pub mod addresses;
pub mod bookmarks;
pub mod categories;
pub mod currencies;
pub mod debts;
pub mod declaration;
pub mod destinations;
pub mod flags;
pub mod import;
pub mod interest;
pub mod ops;
pub mod periodic;
pub mod rates;
pub mod refs;
pub mod reports;
pub mod sections;
pub mod settings;
pub mod snapshot;
pub mod tabs;
#[cfg(test)]
mod tests;

pub use accounts::AccountRepo;
pub use addresses::AddressRepo;
pub use bookmarks::BookmarkRepo;
pub use categories::CategoryRepo;
pub use currencies::CurrencyRepo;
pub use destinations::DestinationRepo;
pub use flags::FlagRepo;
pub use rates::RateRepo;
pub use sections::SectionRepo;
pub use snapshot::{ Snapshot, SnapshotTable };

use rusqlite::Connection;

/// Тип результата операций хранения.
pub type StoreResult<T> = Result<T, rusqlite::Error>;

/// Базовый контракт репозитория справочника: CRUD над своей таблицей.
pub trait Repository {
    /// Тип сущности, с которой работает репозиторий.
    type Item;

    /// Все записи в порядке сортировки репозитория.
    fn list(&self, conn: &Connection) -> StoreResult<Vec<Self::Item>>;

    /// Запись по идентификатору; `None`, если записи нет.
    fn get(&self, conn: &Connection, id: i64) -> StoreResult<Option<Self::Item>>;

    /// Вставляет новую запись, возвращает её идентификатор.
    fn insert(&self, conn: &Connection, item: &Self::Item) -> StoreResult<i64>;

    /// Обновляет существующую запись по её идентификатору.
    fn update(&self, conn: &Connection, item: &Self::Item) -> StoreResult<usize>;

    /// Удаляет запись по идентификатору.
    fn delete(&self, conn: &Connection, id: i64) -> StoreResult<usize>;
}
