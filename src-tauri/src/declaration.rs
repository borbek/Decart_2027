//! Декарт 2026 — декларация 3-НДФЛ: профайл налогоплательщика, источники
//! дохода, агрегация доходов из операций и генерация печатной формы.
//!
//! Форма соответствует приказу ФНС России от 20.10.2025 № ЕД-7-11/913@
//! (приложения № 1–3 к приказу). Печатная форма генерируется как HTML на
//! листах A4, шрифтом Courier New (как требует п. 13.2 Порядка заполнения).

use rusqlite::{params, Connection};
use String;
use crate::{ MainWindow, DeclarationDraft };
use crate::db::{ open_db };
use crate::helpers::{ date_key_sql, f64_to_str, parse_f64 };

// ---------- коды дохода по приложению № 4 ----------
/// Краткая справка для удобства ввода; используется в UI подсказкой.
#[allow(dead_code)]
pub fn income_code_hint() -> String {
    "2000 - оплата труда; 1010 - дивиденды; 1520 - стипендия; 2400 - аренда; \
     2010 - гражданско-правовые договоры; 4800 - иные доходы"
        .to_string()
}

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

/// Источник дохода: разбор из строки буфера и сериализация обратно.
impl DeclSource {
    /// Строка источника из буфера диалога: Наименование;ИНН;Код дохода;
    /// Сумма;Удержано;КПП
    pub fn from_line(line: &str) -> DeclSource {
        let p: Vec<&str> = line.split(';').collect();
        DeclSource {
            id: 0,
            name: field_of(&p, 0, ""),
            inn: field_of(&p, 1, ""),
            kind: 1,
            code: parse_f64(&field_of(&p, 2, "4800")) as i64,
            sum: parse_f64(&field_of(&p, 3, "0")),
            withheld: parse_f64(&field_of(&p, 4, "0")),
            kpp: field_of(&p, 5, ""),
        }
    }

    /// Сериализует источник в строку буфера диалога (те же поля, через `;`).
    pub fn to_line(&self) -> String {
        format!(
            "{};{};{};{};{};{}\n",
            self.name, self.inn, self.code, f64_to_str(self.sum),
            f64_to_str(self.withheld), self.kpp
        )
    }
}

// ---------- field_of ----------
/// Значение поля по индексу; при отсутствии поля — значение по умолчанию.
fn field_of(parts: &[&str], i: usize, def: &str) -> String {
    match parts.get(i) {
        Some(v) => v.trim().to_string(),
        None => def.to_string(),
    }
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

// ---------- draft_to_taxpayer ----------
/// Преобразует черновик диалога в структуру профайла.
pub fn draft_to_taxpayer(d: &DeclarationDraft) -> Taxpayer {
    Taxpayer {
        lastname: d.lastname.to_string(),
        firstname: d.firstname.to_string(),
        middlename: d.middlename.to_string(),
        inn: d.inn.to_string(),
        birth_date: d.birth_date.to_string(),
        doc_code: d.doc_code.to_string(),
        doc_series: d.doc_series.to_string(),
        doc_number: d.doc_number.to_string(),
        doc_date: d.doc_date.to_string(),
        tax_code: d.tax_code.to_string(),
        oktmo: d.oktmo.to_string(),
        kbk: d.kbk.to_string(),
        country: d.country.to_string(),
        category: d.category.to_string(),
        status: d.status.to_string(),
        phone: d.phone.to_string(),
        period: d.period.to_string(),
        adjust: d.adjust as i64,
        income_sum: parse_f64(d.income_sum.as_ref()),
        non_taxable: parse_f64(d.non_taxable.as_ref()),
        deduction: parse_f64(d.deduction.as_ref()),
        return_bik: d.return_bik.to_string(),
        return_account: d.return_account.to_string(),
    }
}

// ---------- taxpayer_to_draft ----------
/// Заполняет черновик диалога из сохранённого профайла.
pub fn taxpayer_to_draft(tp: &Taxpayer) -> DeclarationDraft {
    DeclarationDraft {
        period: String::from(tp.period.clone()),
        adjust: tp.adjust as i32,
        tax_code: String::from(tp.tax_code.clone()),
        oktmo: String::from(tp.oktmo.clone()),
        kbk: String::from(tp.kbk.clone()),
        category: String::from(tp.category.clone()),
        status: String::from(tp.status.clone()),
        lastname: String::from(tp.lastname.clone()),
        firstname: String::from(tp.firstname.clone()),
        middlename: String::from(tp.middlename.clone()),
        inn: String::from(tp.inn.clone()),
        birth_date: String::from(tp.birth_date.clone()),
        doc_code: String::from(tp.doc_code.clone()),
        doc_series: String::from(tp.doc_series.clone()),
        doc_number: String::from(tp.doc_number.clone()),
        doc_date: String::from(tp.doc_date.clone()),
        country: String::from(tp.country.clone()),
        phone: String::from(tp.phone.clone()),
        income_sum: String::from(f64_to_str(tp.income_sum)),
        non_taxable: String::from(f64_to_str(tp.non_taxable)),
        deduction: String::from(f64_to_str(tp.deduction)),
        tax_refund: false,
        return_bik: String::from(tp.return_bik.clone()),
        return_account: String::from(tp.return_account.clone()),
    }
}

// ---------- load_sources ----------
/// Загружает все источники дохода из БД (Приложение 1).
pub fn load_sources(conn: &Connection) -> Vec<DeclSource> {
    let mut v = Vec::new();
    let mut st = conn.prepare(
        "SELECT id, name, inn, kind, code, sum, withheld, kpp FROM decl_sources ORDER BY id",
    ).unwrap();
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
    let tx = conn.unchecked_transaction();
    if tx.is_err() {
        return;
    }
    let tx = tx.unwrap();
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

// ---------- rub ----------
/// Сумма в целых рублях (отбрасываются копейки < 50, >= 50 округляются).
fn rub(v: f64) -> String {
    format!("{:.*}", 0, v.round())
}

// ---------- round_tax ----------
/// Суммы налога указываются в полных рублях: менее 50 копеек отбрасываются,
/// 50 копеек и более округляются до полного рубля (п. 6 Порядка).
fn round_tax(v: f64) -> f64 {
    (v.max(0.0) + 0.5).floor()
}

// ---------- ndfl_progressive ----------
/// Прогрессивная шкала по основной налоговой базе (п. 1 ст. 224 НК РФ),
/// применяется к кодам групп доходов «01» и «08».
pub fn ndfl_progressive(base: f64) -> f64 {
    const STEPS: [(f64, f64); 5] = [
        (2_400_000.0, 0.13),
        (5_000_000.0, 0.15),
        (20_000_000.0, 0.18),
        (50_000_000.0, 0.20),
        (f64::INFINITY, 0.22),
    ];
    let mut prev = 0.0;
    let mut acc = 0.0;
    // накапливаем налог по ступеням: от prev до min(base, limit) по ставке rate
    for (limit, rate) in STEPS {
        if base > prev {
            acc += (base.min(limit) - prev) * rate;
        }
        prev = limit;
        if base <= limit {
            break;
        }
    }
    acc
}

// ---------- ndfl_amount ----------
/// Нерезиденты платят 30 % с доходов от источников в РФ (п. 3 ст. 224 НК РФ).
pub fn ndfl_amount(base: f64, resident: bool) -> f64 {
    if resident { ndfl_progressive(base) } else { base * 0.30 }
}

// ---------- DeclCalc ----------
/// Показатели Раздела 2 и Раздела 1 (нумерация строк — по Порядку заполнения).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct DeclCalc {
    pub total_income: f64, // стр. 010 — сумма доходов
    pub non_taxable: f64,  // стр. 020 — доходы, не подлежащие налогообложению
    pub taxable: f64,      // стр. 030 — доходы, подлежащие налогообложению
    pub deduction: f64,    // стр. 040 — сумма налоговых вычетов
    pub base: f64,         // стр. 060 — налоговая база
    pub tax: f64,          // стр. 070 — сумма налога, исчисленная к уплате
    pub withheld: f64,     // стр. 080 — сумма налога, удержанная у источника
    pub to_pay: f64,       // стр. 150 — налог к уплате (доплате) в бюджет
    pub to_refund: f64,    // стр. 160 — налог к возврату из бюджета
}

// ---------- calc_decl ----------
/// Считает показатели разделов: ограничивает необлагаемый доход и вычеты,
/// применяет шкалу НДФЛ и определяет суммы к доплате/возврату.
pub fn calc_decl(income: f64, non_taxable: f64, deduction: f64, withheld: f64,
                 resident: bool) -> DeclCalc {
    let total_income = income.max(0.0);
    // стр. 030 = стр. 010 - стр. 020
    let non_taxable = non_taxable.max(0.0).min(total_income);
    let taxable = total_income - non_taxable;
    // вычеты в совокупности не могут превышать доход, подлежащий
    // налогообложению (п. 45 Порядка)
    let deduction = deduction.max(0.0).min(taxable);
    let base = taxable - deduction;
    let tax = round_tax(ndfl_amount(base, resident));
    let withheld = round_tax(withheld);
    let diff = tax - withheld;
    let (to_pay, to_refund) = if diff > 0.0 { (diff, 0.0) } else { (0.0, -diff) };
    DeclCalc { total_income, non_taxable, taxable, deduction, base, tax, withheld,
               to_pay, to_refund }
}

// ---------- income_total ----------
/// Доход за год: сумма по источникам Приложения 1, иначе — сумма дохода,
/// заполненная из учета операций.
pub fn income_total(sources: &[DeclSource], income_sum: f64) -> f64 {
    if sources.is_empty() {
        income_sum.max(0.0)
    } else {
        sources.iter().map(|s| s.sum).sum()
    }
}

// ---------- field_cell ----------
/// Ячейка печатной формы: подпись слева, значение справа (по правому краю).
fn field_cell(label: &str, value: &str) -> String {
    format!(
        "<tr><td class='lbl'>{}</td><td class='val'>{}</td></tr>",
        html_escape(label),
        html_escape(value),
    )
}

// ---------- val_or_dash ----------
/// Незаполненный показатель: прочерк вместо пустой ячейки (п. 12.2 Порядка).
fn val_or_dash(s: &str) -> String {
    let t = s.trim();
    if t.is_empty() { "—".to_string() } else { t.to_string() }
}

// ---------- html_escape ----------
/// Экранирует HTML-спецсимволы (`&`, `<`, `>`).
fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

// ---------- page_header ----------
/// Шапка страницы: ИНН, фамилия и инициалы по п. 10 Порядка.
fn page_header(tp: &Taxpayer, page_no: &str) -> String {
    let initials = format!(
        "{}.{}.",
        tp.firstname.chars().next().unwrap_or(' '),
        tp.middlename.chars().next().unwrap_or(' ')
    );
    let full = format!("{} {}", tp.lastname, initials.trim()).trim().to_uppercase();
    format!(
        "<header><span>ИНН <b>{}</b></span><span>{}</span><span>Стр. {}</span></header>",
        html_escape(&tp.inn),
        html_escape(&full),
        page_no,
    )
}

// ---------- build_decl_html ----------
/// Печатная форма: титульный лист, Раздел 1, Раздел 2, Приложение 1 и, если
/// заявлен возврат, приложение к Разделу 1 (заявление о распоряжении).
pub fn build_decl_html(tp: &Taxpayer, sources: &[DeclSource], c: &DeclCalc,
                       declare_refund: bool) -> String {
    // Приложение 1: строки по каждому источнику выплаты дохода
    let mut pril_rows = String::new();
    let mut pril_total = 0.0;
    let mut pril_withheld = 0.0;
    for s in sources {
        pril_total += s.sum;
        pril_withheld += s.withheld;
        pril_rows.push_str(&format!(
            "<tr><td class='num'>{}</td><td>{}</td><td>{}</td><td class='num'>{}</td><td class='num'>{}</td></tr>",
            s.code,
            val_or_dash(&s.inn),
            html_escape(&s.name),
            rub(s.sum),
            rub(s.withheld),
        ));
    }
    if sources.is_empty() {
        pril_rows.push_str(&format!(
            "<tr><td class='num'>2000</td><td>—</td><td>Доходы по учету программы</td><td class='num'>{}</td><td class='num'>0</td></tr>",
            rub(c.total_income),
        ));
    }

    let doc_title = if tp.doc_code.is_empty() || tp.doc_code == "21" {
        "Паспорт гражданина РФ".to_string()
    } else {
        format!("Документ (код {})", tp.doc_code)
    };
    let series_num = format!("{} {}", tp.doc_series, tp.doc_number).trim().to_string();

    // стр. 040 Раздела 1 и стр. 050 заполняются взаимоисключающе (п. 29-30)
    let r040 = if c.to_pay > 0.0 { rub(c.to_pay) } else { "0".to_string() };
    let r050 = if c.to_refund > 0.0 { rub(c.to_refund) } else { "0".to_string() };

    // приложение к Разделу 1 — только при заявленном возврате (п. 35)
    let refund_page = if declare_refund && c.to_refund > 0.0 {
        format!(
            r#"<div class="page">
{ph5}
<h2>Приложение к Разделу 1. Заявление о распоряжении путем возврата сумм денежных средств, формирующих положительное сальдо единого налогового счета</h2>
<table>
{r010}
{r020}
{r030}
</table>
<div class="note">Сумма налога к возврату указана в рублях и копейках (п. 6 Порядка).</div>
</div>"#,
            ph5 = page_header(tp, "005"),
            r010 = field_cell("Строка 010 — сумма налога, подлежащая возврату", &rub(c.to_refund)),
            r020 = field_cell("Строка 020 — БИК банка", &val_or_dash(&tp.return_bik)),
            r030 = field_cell("Строка 030 — номер счета для возврата", &val_or_dash(&tp.return_account)),
        )
    } else {
        String::new()
    };

    format!(
r#"<!DOCTYPE html>
<html lang="ru"><head><meta charset="utf-8">
<title>3-НДФЛ за {period} год</title>
<style>
@page {{ size: A4; margin: 14mm 12mm; }}
body {{ font-family: "Courier New", Courier, monospace; font-size: 12pt; color: #000; }}
.page {{ page-break-after: always; }}
.page:last-child {{ page-break-after: auto; }}
header {{ display: flex; justify-content: space-between; border-bottom: 1px solid #000; padding-bottom: 4px; font-size: 11pt; margin-bottom: 10px; }}
h1 {{ font-size: 13pt; text-align: center; margin: 4px 0 14px; }}
h2 {{ font-size: 12pt; text-align: center; margin: 6px 0 10px; }}
table {{ width: 100%; border-collapse: collapse; margin: 6px 0; }}
td {{ border: 1px solid #000; padding: 4px 6px; vertical-align: top; }}
td.lbl {{ width: 55%; font-weight: 600; }}
td.val {{ text-align: right; }}
td.num {{ text-align: right; white-space: nowrap; }}
.note {{ font-size: 9pt; color: #555; margin: 4px 0; }}
</style></head>
<body>
<div class="page">
{ph1}
<h1>Налоговая декларация по налогу на доходы физических лиц (форма 3-НДФЛ)</h1>
<h2>Титульный лист</h2>
<table>
{np}
{fl}
{rmf}
{oktmo}
{ctry}
{cat}
{status}
</table>
<table>
{lastname_row}
{firstname_row}
{midname_row}
{inn_row}
{bdate_row}
{pass_row}
{desc_row}
{phone_row}
</table>
<div class="note">Достоверность и полноту сведений подтверждаю (подпись, дата): _______________</div>
</div>

<div class="page">
{ph2}
<h2>Раздел 1. Сведения о суммах налога, подлежащих уплате (доплате) в бюджет / возврату из бюджета</h2>
<table>
{r020t}
{r030}
{r040}
{r050}
</table>
</div>

<div class="page">
{ph3}
<h2>Раздел 2. Расчет налоговой базы и суммы налога</h2>
<table>
{s001}
{s010}
{s020}
{s030}
{s040}
{s050}
{s060}
{s070}
{s080}
{s150}
{s160}
</table>
<div class="note">Код группы доходов — «01» (доходы от источников в Российской Федерации).</div>
</div>

<div class="page">
{ph4}
<h2>Приложение 1. Доходы от источников в Российской Федерации</h2>
<table>
<tr><td>Строка 010 — код вида дохода</td><td>Строка 030 — ИНН источника</td><td>Строка 060 — наименование источника</td><td>Строка 070 — сумма дохода</td><td>Строка 080 — удержано</td></tr>
{pril_rows}
<tr><td class="lbl" colspan="3">Итого по Приложению 1</td><td class="num">{pril_total}</td><td class="num">{pril_withheld}</td></tr>
</table>
</div>
{refund_page}
</body></html>"#,
        period = html_escape(&tp.period),
        pril_total = rub(pril_total),
        pril_withheld = rub(pril_withheld),
        ph1 = page_header(tp, "001"),
        ph2 = page_header(tp, "002"),
        ph3 = page_header(tp, "003"),
        ph4 = page_header(tp, "004"),
        np = field_cell("Налоговый период (код) — 34 (календарный год)", "34"),
        fl = field_cell("Отчетный год", &val_or_dash(&tp.period)),
        rmf = field_cell("Номер корректировки", &tp.adjust.to_string()),
        oktmo = field_cell("Код налогового органа", &val_or_dash(&tp.tax_code)),
        ctry = field_cell("Код страны (ОКСМ)", &val_or_dash(&tp.country)),
        cat = field_cell("Код категории налогоплательщика", &val_or_dash(&tp.category)),
        status = field_cell("Код статуса налогоплательщика (1 — резидент, 2 — нерезидент)", &val_or_dash(&tp.status)),
        lastname_row = field_cell("Фамилия", &tp.lastname),
        firstname_row = field_cell("Имя", &tp.firstname),
        midname_row = field_cell("Отчество", &tp.middlename),
        inn_row = field_cell("ИНН", &val_or_dash(&tp.inn)),
        bdate_row = field_cell("Дата рождения (ДД.ММ.ГГГГ)", &val_or_dash(&tp.birth_date)),
        pass_row = field_cell("Документ, удостоверяющий личность", &doc_title),
        desc_row = field_cell("Серия и номер документа", &val_or_dash(&series_num)),
        phone_row = field_cell("Номер контактного телефона", &val_or_dash(&tp.phone)),
        r020t = field_cell("Строка 020 — код бюджетной классификации", &val_or_dash(&tp.kbk)),
        r030 = field_cell("Строка 030 — код по ОКТМО", &val_or_dash(&tp.oktmo)),
        r040 = field_cell("Строка 040 — сумма налога, подлежащая уплате (доплате) в бюджет", &r040),
        r050 = field_cell("Строка 050 — сумма налога, подлежащая возврату из бюджета", &r050),
        s001 = field_cell("Показатель 001 — код группы доходов", "01"),
        s010 = field_cell("Строка 010 — сумма доходов", &rub(c.total_income)),
        s020 = field_cell("Строка 020 — сумма доходов, не подлежащих налогообложению", &rub(c.non_taxable)),
        s030 = field_cell("Строка 030 — сумма доходов, подлежащих налогообложению (010 - 020)", &rub(c.taxable)),
        s040 = field_cell("Строка 040 — сумма налоговых вычетов", &rub(c.deduction)),
        s050 = field_cell("Строка 050 — сумма расходов, принимаемая в уменьшение доходов", "0"),
        s060 = field_cell("Строка 060 — налоговая база (030 - 040 - 050)", &rub(c.base)),
        s070 = field_cell("Строка 070 — сумма налога, исчисленная к уплате", &rub(c.tax)),
        s080 = field_cell("Строка 080 — сумма налога, удержанная у источника выплаты", &rub(c.withheld)),
        s150 = field_cell("Строка 150 — сумма налога, подлежащая уплате (доплате) в бюджет", &r040),
        s160 = field_cell("Строка 160 — сумма налога, подлежащая возврату из бюджета", &r050),
        pril_rows = pril_rows,
        refund_page = refund_page,
    )
}

// ---------------------------------------------------------------------------
// Файл обмена в электронной форме (формат 5.20, часть XXXIII)
// ---------------------------------------------------------------------------
// ---------- xml_escape ----------
/// Экранирует XML-спецсимволы (в том числе кавычки и апостроф).
fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
        .replace('"', "&quot;").replace('\'', "&apos;")
}

// ---------- digits_only ----------
/// Оставляет в строке только десятичные цифры.
fn digits_only(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_digit()).collect()
}

// ---------- xml_money ----------
/// Денежный показатель: N(15.2)
fn xml_money(v: f64) -> String {
    format!("{:.2}", v.max(0.0))
}

// ---------- xml_rub ----------
/// Сумма налога: целое число рублей (N(13))
fn xml_rub(v: f64) -> String {
    format!("{}", round_tax(v) as i64)
}

// ---------- id_date ----------
/// ДД.ММ.ГГГГ -> ГГГГММДД (для имени файла обмена)
fn id_date(d: &str) -> String {
    let p: Vec<&str> = d.split('.').collect();
    if p.len() == 3 {
        format!("{}{}{}", p[2], p[1], p[0])
    } else {
        digits_only(d)
    }
}

// ---------- decl_file_id ----------
/// Имя файла обмена: NO_NDFL3_<A><K>_<О>_<ГГГГММДД>_N (разд. II формата).
pub fn decl_file_id(tax_code: &str, inn: &str, date: &str, n: u32) -> String {
    let no = digits_only(tax_code);
    let no = if no.is_empty() { "0000".to_string() } else { no };
    format!(
        "NO_NDFL3_{0}{0}_{1}_{2}_{3}",
        no,
        digits_only(inn),
        id_date(date),
        n
    )
}

// ---------- build_decl_xml ----------
/// Строит XML формата 5.20. Возвращает (ИдФайл, XML) либо перечень
/// незаполненных обязательных значений.
pub fn build_decl_xml(tp: &Taxpayer, sources: &[DeclSource], c: &DeclCalc,
                      declare_refund: bool, today: &str) -> Result<(String, String), String> {
    let mut missing: Vec<&str> = Vec::new();
    let inn = digits_only(&tp.inn);
    let no = digits_only(&tp.tax_code);
    let year = digits_only(&tp.period);
    let kbk = digits_only(&tp.kbk);
    let oktmo = digits_only(&tp.oktmo);
    let category = digits_only(&tp.category);
    if tp.lastname.trim().is_empty() { missing.push("Фамилия"); }
    if tp.firstname.trim().is_empty() { missing.push("Имя"); }
    if inn.len() != 12 { missing.push("ИНН (12 цифр)"); }
    if no.len() != 4 { missing.push("Код налогового органа (4 цифры)"); }
    if year.len() != 4 { missing.push("Отчетный год (4 цифры)"); }
    if category.len() != 3 { missing.push("Код категории налогоплательщика (3 цифры)"); }
    if kbk.len() != 20 { missing.push("КБК (20 цифр)"); }
    if oktmo.len() != 8 && oktmo.len() != 11 { missing.push("ОКТМО (8 или 11 цифр)"); }
    if sources.is_empty() { missing.push("Хотя бы один источник дохода"); }
    if !missing.is_empty() {
        return Err(format!("Для XML не заполнено: {}.", missing.join(", ")));
    }

    let status = if tp.status.trim() == "2" { "2" } else { "1" };
    let file_id = decl_file_id(&no, &inn, today, 1);
    let mut x = String::new();
    x.push_str("<?xml version=\"1.0\" encoding=\"windows-1251\"?>\n");
    x.push_str(&format!(
        "<Файл ИдФайл=\"{}\" ВерсПрог=\"Decart 2026 {}\" ВерсФорм=\"5.20\">\n",
        xml_escape(&file_id),
        env!("CARGO_PKG_VERSION"),
    ));
    x.push_str(&format!(
        "<Документ КНД=\"1151020\" ДатаДок=\"{}\" Период=\"34\" ОтчетГод=\"{}\" \
         КодНО=\"{}\" НомКорр=\"{}\">\n",
        xml_escape(today), year, no, tp.adjust.max(0),
    ));

    // Сведения о налогоплательщике
    x.push_str("<СвНП><НПФЛ3 ");
    x.push_str(&format!("ДокПредст=\"{}\" Статус=\"{}\"", category, status));
    if !tp.phone.trim().is_empty() {
        x.push_str(&format!(" Тлф=\"{}\"", xml_escape(tp.phone.trim())));
    }
    x.push('>');
    x.push_str(&format!(
        "<ФИОФЛ Фамилия=\"{}\" Имя=\"{}\"",
        xml_escape(tp.lastname.trim()),
        xml_escape(tp.firstname.trim()),
    ));
    if !tp.middlename.trim().is_empty() {
        x.push_str(&format!(" Отчество=\"{}\"", xml_escape(tp.middlename.trim())));
    }
    x.push_str("/>");
    x.push_str(&format!("<ИННФЛ>{}</ИННФЛ>", inn));
    x.push_str("</НПФЛ3></СвНП>\n");
    x.push_str("<Подписант ПрПодп=\"1\"/>\n");

    x.push_str("<НДФЛ3>\n");
    // Раздел 1
    x.push_str(&format!(
        "<СумНалПу><СумНалПуИскл227 КБК=\"{}\" ОКТМО=\"{}\" ПодлУпл=\"{}\" \
         ПодлВозв=\"{}\"/></СумНалПу>\n",
        kbk, oktmo, xml_rub(c.to_pay), xml_rub(c.to_refund),
    ));
    // Приложение к Разделу 1 — при заявленном возврате и корректных реквизитах
    let bik = digits_only(&tp.return_bik);
    let acc = digits_only(&tp.return_account);
    if declare_refund && c.to_refund > 0.0 && bik.len() == 9 && acc.len() == 20 {
        x.push_str(&format!(
            "<ЗаявРаспДС Сумма=\"{}\"><СвСчБанк БИК=\"{}\" НомСч=\"{}\"/></ЗаявРаспДС>\n",
            xml_money(c.to_refund), bik, acc,
        ));
    }
    // Раздел 2
    x.push_str("<НалБаза ГрупДоход=\"01\">");
    x.push_str(&format!(
        "<РасчНалБаза СумДох=\"{}\" СумДохНеНал=\"{}\" СумДохНал=\"{}\" \
         СумНалВыч=\"{}\" СумРасх=\"0.00\" НалБаза=\"{}\"/>",
        xml_money(c.total_income), xml_money(c.non_taxable), xml_money(c.taxable),
        xml_money(c.deduction), xml_money(c.base),
    ));
    x.push_str(&format!(
        "<РасчНалПУ Исчисл=\"{}\" Удерж=\"{}\" СумУдержМат=\"0\" ТСУплПерЗач=\"0\" \
         СумФиксАван=\"0\" УплИнПодлЗач=\"0\" УплПатентЗач=\"0\" ПодлУпл=\"{}\" \
         ПодлВозв=\"{}\" СумВозвУпр=\"0\"/>",
        xml_rub(c.tax), xml_rub(c.withheld), xml_rub(c.to_pay), xml_rub(c.to_refund),
    ));
    x.push_str("</НалБаза>\n");
    // Приложение 1
    for s in sources {
        let code = if s.code >= 100 { s.code } else { 2000 };
        x.push_str(&format!(
            "<ДоходИстРФ ВидДоход=\"{:03}\" Доход=\"{}\" НалУдерж=\"{}\">",
            code, xml_money(s.sum), xml_rub(s.withheld),
        ));
        let sinn = digits_only(&s.inn);
        let kpp = digits_only(&s.kpp);
        let name = if s.name.trim().is_empty() { "Иной источник" } else { s.name.trim() };
        if kpp.len() == 9 && sinn.len() == 10 {
            x.push_str(&format!(
                "<ИстЮЛ Наим=\"{}\" ИННЮЛ=\"{}\" КПП=\"{}\"/>",
                xml_escape(name), sinn, kpp,
            ));
        } else {
            x.push_str(&format!("<ИстФЛИн ФИОИн=\"{}\"", xml_escape(name)));
            if sinn.len() == 12 {
                x.push_str(&format!(" ИННФЛ=\"{}\"", sinn));
            }
            x.push_str("/>");
        }
        x.push_str("</ДоходИстРФ>\n");
    }
    x.push_str("</НДФЛ3>\n</Документ>\n</Файл>\n");
    Ok((file_id, x))
}

// ---------- parse_sources_text ----------
/// Разбирает многострочный буфер источников; пустые строки пропускаются.
fn parse_sources_text(raw: &str) -> Vec<DeclSource> {
    raw.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(DeclSource::from_line)
        .collect()
}

// ---------- load_saved_into_draft ----------
/// Подтягивает сохранённые профайл и источники в черновик, если диалог
/// закрыт (сохранение/печать из контекстного меню закладки декларации).
fn load_saved_into_draft(ui: &MainWindow, conn: &Connection) {
    if ui.get_declaration_dialog_visible() {
        return;
    }
    let tp = load_taxpayer(conn);
    ui.set_declaration_draft(taxpayer_to_draft(&tp));
    let sources = load_sources(conn);
    let mut buf = String::new();
    for s in &sources {
        buf.push_str(&s.to_line());
    }
    ui.set_declaration_sources_text(String::from(buf));
}

// ---------- declaration_save_xml ----------
/// Сохраняет файл обмена в кодировке windows-1251 (п. 3 формата).
pub fn declaration_save_xml(ui: &MainWindow) {
    let conn = open_db().unwrap();
    load_saved_into_draft(ui, &conn);
    let d = ui.get_declaration_draft();
    let tp = draft_to_taxpayer(&d);
    save_taxpayer(&conn, &tp);
    let sources = parse_sources_text(ui.get_declaration_sources_text().as_ref());
    save_sources(&conn, &sources);
    crate::tabs::activate_declaration_bookmark(ui, &conn);

    let income = income_total(&sources, tp.income_sum);
    let withheld = sources.iter().map(|s| s.withheld).sum::<f64>();
    let c = calc_decl(income, tp.non_taxable, tp.deduction, withheld,
                      tp.status.trim() != "2");
    let today = chrono::Local::now().format("%d.%m.%Y").to_string();
    let (file_id, xml) = match build_decl_xml(&tp, &sources, &c, d.tax_refund, &today) {
        Ok(v) => v,
        Err(e) => {
            crate::menus::info_dialog(ui, "Декларация", &e);
            return;
        }
    };

    let file = rfd::FileDialog::new()
        .set_title("Сохранение файла обмена 3-НДФЛ (XML)")
        .set_file_name(format!("{}.xml", file_id))
        .add_filter("XML", &["xml"])
        .save_file();
    if let Some(path) = file {
        let (bytes, _, _) = encoding_rs::WINDOWS_1251.encode(&xml);
        match std::fs::write(&path, bytes.as_ref()) {
            Ok(()) => crate::menus::info_dialog(ui, "Декларация", "Файл обмена сохранен."),
            Err(e) => crate::menus::info_dialog(ui, "Декларация", &format!("Ошибка записи: {}", e)),
        }
    }
}

// ---------- declaration_save ----------
/// Сохраняет профайл, строит печатную форму и экспортирует HTML.
pub fn declaration_save(ui: &MainWindow) {
    let conn = open_db().unwrap();
    load_saved_into_draft(ui, &conn);
    let d = ui.get_declaration_draft();
    let tp = draft_to_taxpayer(&d);
    save_taxpayer(&conn, &tp);

    // Источники дохода берём из текстового буфера диалога (по одной строке):
    // "Наименование;ИНН;код дохода;сумма;удержано;КПП"
    let sources = parse_sources_text(ui.get_declaration_sources_text().as_ref());
    save_sources(&conn, &sources);
    crate::tabs::activate_declaration_bookmark(ui, &conn);

    let income = income_total(&sources, tp.income_sum);
    let withheld = sources.iter().map(|s| s.withheld).sum::<f64>();
    let c = calc_decl(income, tp.non_taxable, tp.deduction, withheld,
                      tp.status.trim() != "2");
    let html = build_decl_html(&tp, &sources, &c, d.tax_refund);

    let default_name = format!(
        "3ndfl_{}_{}.html",
        if d.period.is_empty() { "2024".to_string() } else { d.period.to_string() },
        chrono::Local::now().format("%Y%m%d"),
    );
    let file = rfd::FileDialog::new()
        .set_title("Сохранение печатной формы 3-НДФЛ")
        .set_file_name(&default_name)
        .add_filter("HTML", &["html"])
        .save_file();
    if let Some(path) = file {
        match std::fs::write(&path, html) {
            Ok(()) => crate::menus::info_dialog(ui, "Декларация", "Печатная форма сохранена."),
            Err(e) => crate::menus::info_dialog(ui, "Декларация", &format!("Ошибка записи: {}", e)),
        }
    }
}

// ---------- declaration_fill_income ----------
/// Заполняет сумму дохода из учета операций за выбранный год.
pub fn declaration_fill_income(ui: &MainWindow) {
    let conn = open_db().unwrap();
    let d = ui.get_declaration_draft();
    let year = parse_f64(d.period.as_ref()) as i32;
    let income = income_for_year(&conn, year);
    let mut dd = d;
    dd.income_sum = String::from(f64_to_str(income));
    ui.set_declaration_draft(dd);
}

// ---------- declaration_open ----------
/// Открывает диалог, загружая сохранённый профайл и источники.
pub fn declaration_open(ui: &MainWindow) {
    let conn = open_db().unwrap();
    let tp = load_taxpayer(&conn);
    ui.set_declaration_draft(taxpayer_to_draft(&tp));
    let sources = load_sources(&conn);
    let mut buf = String::new();
    for s in &sources {
        buf.push_str(&s.to_line());
    }
    ui.set_declaration_sources_text(String::from(buf));
    ui.set_declaration_dialog_visible(true);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_taxpayer() -> Taxpayer {
        Taxpayer {
            lastname: "Иванов".into(),
            firstname: "Иван".into(),
            middlename: "Иванович".into(),
            inn: "123456789012".into(),
            birth_date: "01.01.1980".into(),
            doc_code: "21".into(),
            doc_series: "4500".into(),
            doc_number: "123456".into(),
            doc_date: "01.01.2000".into(),
            tax_code: "7701".into(),
            oktmo: "45382000".into(),
            kbk: "18201061201010000510".into(),
            country: "643".into(),
            category: "720".into(),
            status: "1".into(),
            phone: "+7 900 000 00 00".into(),
            period: "2025".into(),
            adjust: 0,
            income_sum: 1_200_000.0,
            non_taxable: 0.0,
            deduction: 0.0,
            return_bik: "044525225".into(),
            return_account: "40817810099910004312".into(),
        }
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 0.01
    }

    #[test]
    fn rub_rounds_by_half() {
        assert_eq!(rub(100.4), "100");
        assert_eq!(rub(100.5), "101");
        assert_eq!(rub(100.49), "100");
        assert_eq!(rub(100.51), "101");
    }

    #[test]
    fn progressive_scale_follows_article_224() {
        assert!(close(ndfl_progressive(1_000_000.0), 130_000.0));
        assert!(close(ndfl_progressive(2_400_000.0), 312_000.0));
        assert!(close(ndfl_progressive(5_000_000.0), 702_000.0));
        assert!(close(ndfl_progressive(20_000_000.0), 3_402_000.0));
        assert!(close(ndfl_progressive(50_000_000.0), 9_402_000.0));
        assert!(close(ndfl_progressive(51_000_000.0), 9_622_000.0));
    }

    #[test]
    fn nonresident_pays_thirty_percent() {
        let c = calc_decl(1_000_000.0, 0.0, 0.0, 0.0, false);
        assert!(close(c.tax, 300_000.0));
        assert!(close(c.to_pay, 300_000.0));
        assert!(close(c.to_refund, 0.0));
    }

    #[test]
    fn deductions_lower_base_and_overpayment_is_refundable() {
        let c = calc_decl(1_200_000.0, 0.0, 200_000.0, 250_000.0, true);
        assert!(close(c.taxable, 1_200_000.0));
        assert!(close(c.base, 1_000_000.0));
        assert!(close(c.tax, 130_000.0));
        assert!(close(c.withheld, 250_000.0));
        assert!(close(c.to_refund, 120_000.0));
        assert!(close(c.to_pay, 0.0));
    }

    #[test]
    fn withheld_less_than_tax_means_additional_payment() {
        let c = calc_decl(1_000_000.0, 0.0, 0.0, 50_000.0, true);
        assert!(close(c.to_pay, 80_000.0));
        assert!(close(c.to_refund, 0.0));
    }

    #[test]
    fn deductions_and_exempt_income_cannot_exceed_income() {
        let c = calc_decl(500_000.0, 800_000.0, 1_000_000.0, 0.0, true);
        assert!(close(c.non_taxable, 500_000.0));
        assert!(close(c.taxable, 0.0));
        assert!(close(c.deduction, 0.0));
        assert!(close(c.base, 0.0));
        assert!(close(c.tax, 0.0));
    }

    #[test]
    fn tax_rounds_to_full_rubles() {
        assert!(close(round_tax(100.49), 100.0));
        assert!(close(round_tax(100.50), 101.0));
        assert!(close(round_tax(0.0), 0.0));
    }

    #[test]
    fn income_total_prefers_sources() {
        let src = vec![DeclSource { sum: 900_000.0, ..Default::default() }];
        assert!(close(income_total(&src, 1_200_000.0), 900_000.0));
        assert!(close(income_total(&[], 1_200_000.0), 1_200_000.0));
    }

    #[test]
    fn html_contains_mandatory_sections_and_values() {
        let tp = sample_taxpayer();
        let c = calc_decl(1_200_000.0, 0.0, 0.0, 200_000.0, true);
        let html = build_decl_html(&tp, &[], &c, true);
        // титульный лист с данными
        assert!(html.contains("Титульный лист"));
        assert!(html.contains("ИВАНОВ"));
        assert!(html.contains("123456789012"));
        assert!(html.contains("45382000"));
        // разделы и приложения
        assert!(html.contains("Раздел 1"));
        assert!(html.contains("Раздел 2"));
        assert!(html.contains("Приложение 1"));
        // 13 % от 1 200 000 = 156 000, удержано 200 000 — к возврату 44 000
        assert!(html.contains("156000"));
        assert!(html.contains("44000"));
        // заявленный возврат даёт заявление с реквизитами счёта
        assert!(html.contains("Заявление о распоряжении"));
        assert!(html.contains("044525225"));
        // код вида дохода по умолчанию при пустых источниках
        assert!(html.contains("2000"));
    }

    #[test]
    fn html_omits_refund_page_when_not_declared() {
        let tp = sample_taxpayer();
        let c = calc_decl(1_200_000.0, 0.0, 0.0, 200_000.0, true);
        let html = build_decl_html(&tp, &[], &c, false);
        assert!(!html.contains("Заявление о распоряжении"));
        // строка 050 Раздела 1 всё равно содержит сумму к возврату
        assert!(html.contains("Строка 050"));
    }

    #[test]
    fn html_uses_sources_when_provided() {
        let tp = sample_taxpayer();
        let src = vec![DeclSource {
            id: 1,
            name: "ООО Ромашка".into(),
            inn: "7700000000".into(),
            kind: 1,
            code: 2000,
            sum: 900_000.0,
            withheld: 117_000.0,
            kpp: String::new(),
        }];
        let c = calc_decl(900_000.0, 0.0, 0.0, 117_000.0, true);
        let html = build_decl_html(&tp, &src, &c, false);
        assert!(html.contains("ООО Ромашка"));
        assert!(html.contains("900000"));
        assert!(html.contains("117000"));
        // агрегат не должен попадать как "доходы из учета программы"
        assert!(!html.contains("Доходы по учету программы"));
    }

    #[test]
    fn taxpayer_draft_roundtrip_keeps_period_and_inn() {
        let tp = sample_taxpayer();
        let d = taxpayer_to_draft(&tp);
        assert_eq!(d.period.as_str(), "2025");
        assert_eq!(d.inn.as_str(), "123456789012");
        assert_eq!(d.kbk.as_str(), "18201061201010000510");
        let back = draft_to_taxpayer(&d);
        assert_eq!(back.lastname, "Иванов");
        assert_eq!(back.inn, "123456789012");
        assert!(close(back.income_sum, 1_200_000.0));
    }

    #[test]
    fn source_line_roundtrip_keeps_kpp() {
        let s = DeclSource::from_line("ООО Ромашка;7700000000;2000;900000;117000;770001001");
        assert_eq!(s.name, "ООО Ромашка");
        assert_eq!(s.code, 2000);
        assert!(close(s.sum, 900_000.0));
        assert!(close(s.withheld, 117_000.0));
        assert_eq!(s.kpp, "770001001");
        let again = DeclSource::from_line(&s.to_line());
        assert_eq!(again.inn, "7700000000");
        assert_eq!(again.kpp, "770001001");
    }

    #[test]
    fn xml_file_id_matches_format_naming() {
        assert_eq!(
            decl_file_id("7701", "123456789012", "15.04.2026", 1),
            "NO_NDFL3_77017701_123456789012_20260415_1"
        );
    }

    #[test]
    fn xml_contains_mandatory_elements_and_sums() {
        let tp = sample_taxpayer();
        let src = vec![DeclSource {
            name: "ООО Ромашка & Ко".into(),
            inn: "7700000000".into(),
            code: 2000,
            sum: 900_000.0,
            withheld: 117_000.0,
            kpp: "770001001".into(),
            ..Default::default()
        }];
        let c = calc_decl(900_000.0, 0.0, 0.0, 117_000.0, true);
        let (id, xml) = build_decl_xml(&tp, &src, &c, false, "15.04.2026").unwrap();
        assert_eq!(id, "NO_NDFL3_77017701_123456789012_20260415_1");
        assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"windows-1251\"?>"));
        assert!(xml.contains("ИдФайл=\"NO_NDFL3_77017701_123456789012_20260415_1\""));
        assert!(xml.contains("ВерсФорм=\"5.20\""));
        assert!(xml.contains("КНД=\"1151020\""));
        assert!(xml.contains("ДатаДок=\"15.04.2026\""));
        assert!(xml.contains("Период=\"34\" ОтчетГод=\"2025\" КодНО=\"7701\" НомКорр=\"0\""));
        assert!(xml.contains("ДокПредст=\"720\" Статус=\"1\""));
        assert!(xml.contains("<ИННФЛ>123456789012</ИННФЛ>"));
        assert!(xml.contains("<Подписант ПрПодп=\"1\"/>"));
        assert!(xml.contains("СумНалПуИскл227 КБК=\"18201061201010000510\" ОКТМО=\"45382000\""));
        assert!(xml.contains("<НалБаза ГрупДоход=\"01\">"));
        assert!(xml.contains("СумДох=\"900000.00\""));
        assert!(xml.contains("ВидДоход=\"2000\" Доход=\"900000.00\" НалУдерж=\"117000\""));
        // наименование экранируется
        assert!(xml.contains("<ИстЮЛ Наим=\"ООО Ромашка &amp; Ко\" ИННЮЛ=\"7700000000\" КПП=\"770001001\"/>"));
    }

    #[test]
    fn xml_uses_physical_person_source_without_kpp() {
        let tp = sample_taxpayer();
        let src = vec![DeclSource {
            name: "Иванов И.И.".into(),
            inn: "770000000012".into(),
            code: 2400,
            sum: 120_000.0,
            ..Default::default()
        }];
        let c = calc_decl(120_000.0, 0.0, 0.0, 0.0, true);
        let (_, xml) = build_decl_xml(&tp, &src, &c, false, "15.04.2026").unwrap();
        assert!(xml.contains("<ИстФЛИн ФИОИн=\"Иванов И.И.\" ИННФЛ=\"770000000012\"/>"));
        assert!(!xml.contains("<ИстЮЛ"));
    }

    #[test]
    fn xml_reports_missing_required_values() {
        let mut tp = sample_taxpayer();
        tp.inn = "123".into();
        let src = vec![DeclSource { code: 2000, sum: 100.0, ..Default::default() }];
        let c = calc_decl(100.0, 0.0, 0.0, 0.0, true);
        let err = build_decl_xml(&tp, &src, &c, false, "15.04.2026").unwrap_err();
        assert!(err.contains("ИНН"));
    }

    #[test]
    fn xml_refund_application_only_when_declared() {
        let tp = sample_taxpayer();
        let src = vec![DeclSource {
            code: 2000,
            sum: 900_000.0,
            withheld: 200_000.0,
            ..Default::default()
        }];
        let c = calc_decl(900_000.0, 0.0, 0.0, 200_000.0, true);
        let (_, xml) = build_decl_xml(&tp, &src, &c, true, "15.04.2026").unwrap();
        assert!(xml.contains("<ЗаявРаспДС"));
        assert!(xml.contains("БИК=\"044525225\""));
        assert!(xml.contains("НомСч=\"40817810099910004312\""));
        let (_, xml_off) = build_decl_xml(&tp, &src, &c, false, "15.04.2026").unwrap();
        assert!(!xml_off.contains("<ЗаявРаспДС"));
    }
}