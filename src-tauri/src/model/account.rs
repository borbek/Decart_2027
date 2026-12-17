//! Модель счёта (таблица `accounts`).

use rusqlite::Row;

/// Строка таблицы `accounts`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Account {
    pub id: i64,
    pub name: String,
    pub currency_id: i64,
    /// Дата открытия в формате ДД.ММ.ГГГГ.
    pub open_date: String,
    /// Сумма при открытии.
    pub open_sum: f64,
    /// Родительский счёт (0 — корень).
    pub parent_id: i64,
    /// Расчётный счёт.
    pub number: String,
    pub bik: String,
    pub korr: String,
    pub bank: String,
    /// Признак банковской карты.
    pub is_card: bool,
    /// id счёта-владельца карты (текстом).
    pub belongs_to: String,
    pub notes: String,
    /// Начислять ли проценты.
    pub accrue_interest: bool,
    /// Ставка процентов.
    pub interest_rate: f64,
    /// Период ставки.
    pub rate_period: i64,
    /// Период начисления.
    pub accrue_period: i64,
    /// Номер начисления.
    pub accrue_num: String,
    /// Период начисления «с».
    pub accrue_from: String,
    /// Период начисления «по».
    pub accrue_to: String,
    /// Дата последнего начисления.
    pub accrue_last: String,
    /// Группа закладок (визуальная организация).
    pub group_id: i64,
}

impl Account {
    /// Читает строку результата по порядку колонок
    /// [`crate::store::accounts::COLS`].
    pub fn from_row(r: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: r.get(0)?,
            name: r.get(1)?,
            currency_id: r.get(2)?,
            open_date: r.get(3)?,
            open_sum: r.get(4)?,
            parent_id: r.get(5)?,
            number: r.get(6)?,
            bik: r.get(7)?,
            korr: r.get(8)?,
            bank: r.get(9)?,
            is_card: r.get::<_, i64>(10)? == 1,
            belongs_to: r.get(11)?,
            notes: r.get(12)?,
            accrue_interest: r.get::<_, i64>(13)? == 1,
            interest_rate: r.get(14)?,
            rate_period: r.get(15)?,
            accrue_period: r.get(16)?,
            accrue_num: r.get(17)?,
            accrue_from: r.get(18)?,
            accrue_to: r.get(19)?,
            accrue_last: r.get(20)?,
            group_id: r.get(21)?,
        })
    }
}
