//! Чистые модели домена: структуры строк таблиц БД.
//!
//! Каждая структура — строка таблицы (см. `db::init_db`). Никаких
//! зависимостей от интерфейса: конвертация в/из драфтов
//! выполняется в адаптерах (`settings/*`, `refs`, `tabs`).

pub mod account;
pub mod address;
pub mod bookmark;
pub mod category;
pub mod currency;
pub mod destination;
pub mod flag;
pub mod rate;
pub mod section;

pub use account::*;
pub use address::*;
pub use bookmark::*;
pub use category::*;
pub use currency::*;
pub use destination::*;
pub use flag::*;
pub use rate::*;
pub use section::*;
