//! Слой хранения — декларация 3-НДФЛ: профайл налогоплательщика,
//! источники дохода и сумма дохода за год. Форма и расчёты — в
//! [`crate::declaration`].

use rusqlite::{ params, Connection };
use crate::helpers::date_key_sql;

// ---------- Taxpayer ----------
/// Профайл налогоплательщика: персональные данные, документ, удостоверяющий
/// личность, реквизиты налогового органа и суммы для расчёта.
#[derive(Debug, Clone, Default)]
pub struct Taxpayer {
    pub lastname: String,
    pub firstname: String,
    pub middlename: String,
    pub inn: String,
    pub birth_date: String,
    pub doc_code: String,
    pub doc_series: String,
    pub doc_number: String,
    pub doc_date: String,
    pub tax_code: String,
    pub oktmo: String,
    pub kbk: String,
    pub country: String,
    pub category: String,
    pub status: String,
    pub phone: String,
    pub period: String,
    pub adjust: i64,
    pub income_sum: f64,
    pub non_taxable: f64,
    pub deduction: f64,
    pub return_bik: String,
    pub return_account: String,
}

// ---------- DeclSource ----------
/// Источник дохода (Приложение 1): наименование, ИНН, код вида дохода,
/// суммы дохода и удержанного налога, КПП организации-источника.
#[derive(Debug, Clone, Default)]
pub struct DeclSource {
    pub id: i64,
    pub name: String,
    pub inn: String,
    pub kind: i64,
    pub code: i64,
    pub sum: f64,
    pub withheld: f64,
    pub kpp: String,
}

// ---------- load_taxpayer ----------
/// Читает профайл (единственная строка id=1); при отсутствии — пустой профиль.
pub fn load_taxpayer(conn: &Connection) -> Taxpayer {
    conn.query_row(
        "SELECT lastname, firstname, middlename, inn, birth_date, doc_code, \
                doc_series, doc_number, doc_date, tax_code, oktmo, kbk, country, \
                category, status, phone, period, adjust, income_sum, non_taxable, \
                deduction, return_bik, return_account \
         FROM taxpayer WHERE id = 1",
        [],
        |r| {
            Ok(Taxpayer {
                lastname: r.get(0)?,
                firstname: r.get(1)?,
                middlename: r.get(2)?,
                inn: r.get(3)?,
                birth_date: r.get(4)?,
                doc_code: r.get(5)?,
                doc_series: r.get(6)?,
                doc_number: r.get(7)?,
                doc_date: r.get(8)?,
                tax_code: r.get(9)?,
                oktmo: r.get(10)?,
                kbk: r.get(11)?,
                country: r.get(12)?,
                category: r.get(13)?,
                status: r.get(14)?,
                phone: r.get(15)?,
                period: r.get(16)?,
                adjust: r.get(17)?,
                income_sum: r.get(18)?,
                non_taxable: r.get(19)?,
                deduction: r.get(20)?,
                return_bik: r.get(21)?,
                return_account: r.get(22)?,
            })
        },
    ).unwrap_or_default()
}

// ---------- save_taxpayer ----------
/// Сохраняет профайл: UPDATE строки id=1, а при её отсутствии — INSERT.
pub fn save_taxpayer(conn: &Connection, tp: &Taxpayer) {
    let r = conn.execute(
        "UPDATE taxpayer SET lastname=?1, firstname=?2, middlename=?3, inn=?4, \
                birth_date=?5, doc_code=?6, doc_series=?7, doc_number=?8, \
                doc_date=?9, tax_code=?10, oktmo=?11, kbk=?12, country=?13, \
                category=?14, status=?15, phone=?16, period=?17, adjust=?18, \
                income_sum=?19, non_taxable=?20, deduction=?21, return_bik=?22, \
                return_account=?23 WHERE id=1",
        params![tp.lastname, tp.firstname, tp.middlename, tp.inn, tp.birth_date,
                tp.doc_code, tp.doc_series, tp.doc_number, tp.doc_date, tp.tax_code,
                tp.oktmo, tp.kbk, tp.country, tp.category, tp.status, tp.phone,
                tp.period, tp.adjust, tp.income_sum, tp.non_taxable, tp.deduction,
                tp.return_bik, tp.return_account],
    );
    if r.is_ok() && r.unwrap() == 0 {
        let _ = conn.execute(
            "INSERT INTO taxpayer (id, lastname, firstname, middlename, inn, \
                birth_date, doc_code, doc_series, doc_number, doc_date, tax_code, \
                oktmo, kbk, country, category, status, phone, period, adjust, \
                income_sum, non_taxable, deduction, return_bik, return_account) \
             VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, \
                ?14, ?15, ?16, ?17, ?18, ?19, ?20, ?21, ?22, ?23)",
            params![tp.lastname, tp.firstname, tp.middlename, tp.inn, tp.birth_date,
                    tp.doc_code, tp.doc_series, tp.doc_number, tp.doc_date, tp.tax_code,
                    tp.oktmo, tp.kbk, tp.country, tp.category, tp.status, tp.phone,
                    tp.period, tp.adjust, tp.income_sum, tp.non_taxable, tp.deduction,
                    tp.return_bik, tp.return_account],
        );
    }
}

// ---------- load_sources ----------
/// Загружает все источники дохода из БД (Приложение 1).
pub fn load_sources(conn: &Connection) -> Vec<DeclSource> {
    let mut v = Vec::new();
    let Ok(mut st) = conn.prepare(
        "SELECT id, name, inn, kind, code, sum, withheld, kpp FROM decl_sources ORDER BY id",
    ) else {
        return v;
    };
    let rows = st.query_map([], |r| {
        Ok(DeclSource {
            id: r.get(0)?,
            name: r.get(1)?,
            inn: r.get(2)?,
            kind: r.get(3)?,
            code: r.get(4)?,
            sum: r.get(5)?,
            withheld: r.get(6)?,
            kpp: r.get(7)?,
        })
    });
    if let Ok(rows) = rows {
        for row in rows.flatten() {
            v.push(row);
        }
    }
    v
}

// ---------- save_sources ----------
/// Полностью перезаписывает список источников в одной транзакции.
pub fn save_sources(conn: &Connection, sources: &[DeclSource]) {
    let Ok(tx) = conn.unchecked_transaction() else { return };
    let _ = tx.execute("DELETE FROM decl_sources", []);
    for s in sources {
        let _ = tx.execute(
            "INSERT INTO decl_sources (name, inn, kind, code, sum, withheld, kpp) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![s.name, s.inn, s.kind, s.code, s.sum, s.withheld, s.kpp],
        );
    }
    let _ = tx.commit();
}

// ---------- income_for_year ----------
/// Сумма доходных операций за календарный год (в рублях, как в учёте).
pub fn income_for_year(conn: &Connection, year: i32) -> f64 {
    let from = format!("{:04}0101", year);
    let to = format!("{:04}1231", year);
    conn.query_row(
        &format!(
            "SELECT COALESCE(SUM(o.sum), 0) FROM operations o \
             WHERE o.is_income = 1 AND o.is_confirmed = 1 \
               AND {} >= ?1 AND {} <= ?2",
            date_key_sql("o.date"),
            date_key_sql("o.date"),
        ),
        params![from, to],
        |r| r.get::<_, f64>(0),
    ).unwrap_or(0.0)
}
