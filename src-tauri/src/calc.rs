//! Декарт 2026 — минимальный калькулятор выражений.
//!
//! Рекурсивный спуск по трём уровням приоритета (выражение → член → множитель);
//! поддерживает числа, `+ - * /`, скобки, унарный минус и запятую как
//! десятичный разделитель. Результат подставляется в поле суммы операции.

use std::fmt;

use crate::MainWindow;
use crate::helpers::{ f64_to_str, to_ss };

// ---------- CalcError ----------
/// Ошибки разбора выражения в калькуляторе.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalcError {
    /// Выражение оборвалось там, где ожидалось число или скобка.
    UnexpectedEnd,
    /// Открывающая скобка осталась без закрывающей.
    UnclosedParen,
    /// Токен не удалось разобрать как число.
    BadNumber,
}

/// Человекочитаемые сообщения об ошибках разбора.
impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalcError::UnexpectedEnd => write!(f, "выражение не закончено"),
            CalcError::UnclosedParen => write!(f, "не закрыта скобка"),
            CalcError::BadNumber => write!(f, "не число"),
        }
    }
}

// ---------- calc_key ----------
/// Обрабатывает нажатие клавиши: `C` — очистка, `←` — удаление символа,
/// иначе символ дописывается в выражение.
pub fn calc_key(ui: &MainWindow, k: String) {
    let mut expr = ui.get_calc_expr().to_string();
    if k == "C" {
        expr.clear();
    } else if k == "←" {
        expr.pop();
    } else {
        expr.push_str(&k);
    }
    ui.set_calc_expr(expr.into());
}

// ---------- calc_accept ----------
/// Вычисляет выражение и переносит результат в поле суммы операции.
pub fn calc_accept(ui: &MainWindow) {
    let expr = ui.get_calc_expr().to_string();
    if let Some(v) = eval_expr(&expr) {
        let mut d = ui.get_op_draft();
        d.sum = to_ss(&f64_to_str(v));
        ui.set_op_draft(d);
    }
}

// ---------- eval_expr ----------
/// Вычисляет арифметическое выражение; `None` при ошибке разбора.
pub fn eval_expr(expr: &str) -> Option<f64> {
    // безопасный простой калькулятор: числа, + - * / и скобки
    let e = expr.trim();
    if e.is_empty() {
        return None;
    }
    parse_expression(e).ok().map(|(v, _)| v)
}

// ---------- parse_expression ----------
/// Разбор суммы и разности с учётом унарного минуса (низший приоритет).
fn parse_expression(s: &str) -> Result<(f64, &str), CalcError> {
    let (mut acc, mut tail) = match s.trim_start().strip_prefix('-') {
        Some(rem) => {
            let (v, r) = parse_term(rem.trim_start())?;
            (-v, r)
        }
        None => parse_term(s.trim_start())?,
    };
    tail = tail.trim_start();
    loop {
        if let Some(rem) = tail.strip_prefix('+') {
            let (t, r) = parse_term(rem.trim_start())?;
            acc += t;
            tail = r.trim_start();
        } else if let Some(rem) = tail.strip_prefix('-') {
            let (t, r) = parse_term(rem.trim_start())?;
            acc -= t;
            tail = r.trim_start();
        } else {
            return Ok((acc, tail));
        }
    }
}

// ---------- parse_term ----------
/// Разбор произведения и частного (средний приоритет), слева направо.
fn parse_term(s: &str) -> Result<(f64, &str), CalcError> {
    let mut rest = s.trim_start();
    let (mut v, r) = parse_factor(rest)?;
    rest = r.trim_start();
    while let Some(op @ ('*' | '/')) = rest.chars().next() {
        rest = &rest[op.len_utf8()..];
        let (t, rr) = parse_factor(rest.trim_start())?;
        if op == '*' { v *= t; } else { v /= t; }
        rest = rr.trim_start();
    }
    Ok((v, rest))
}

// ---------- parse_factor ----------
/// Разбор числа или выражения в скобках (высший приоритет).
fn parse_factor(s: &str) -> Result<(f64, &str), CalcError> {
    let rest = s.trim_start();
    if rest.is_empty() {
        return Err(CalcError::UnexpectedEnd);
    }
    if let Some(inner) = rest.strip_prefix('(') {
        let (v, r) = parse_expression(inner)?;
        let r = r.trim_start();
        if let Some(after) = r.strip_prefix(')') {
            return Ok((v, after));
        }
        return Err(CalcError::UnclosedParen);
    }
    // число тянется до ближайшего оператора или скобки
    let end = rest.find(|c: char| "+-*/()".contains(c)).unwrap_or(rest.len());
    let num: f64 = rest[..end]
        .trim()
        .replace(',', ".")
        .parse()
        .map_err(|_| CalcError::BadNumber)?;
    Ok((num, &rest[end..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eval_arithmetic() {
        assert_eq!(eval_expr("2+3*4"), Some(14.0));
        assert_eq!(eval_expr("(2+3)*4"), Some(20.0));
        assert_eq!(eval_expr("10/4"), Some(2.5));
        assert_eq!(eval_expr("-5+2"), Some(-3.0));
        assert_eq!(eval_expr("2,5+0,5"), Some(3.0));
    }

    #[test]
    fn eval_errors() {
        assert_eq!(eval_expr(""), None);
        assert_eq!(eval_expr("(2+3"), None);
        assert_eq!(eval_expr("2+"), None);
        assert_eq!(eval_expr("abc"), None);
    }

    #[test]
    fn error_kinds() {
        assert_eq!(parse_expression("2+"), Err(CalcError::UnexpectedEnd));
        assert_eq!(parse_expression("(2+3"), Err(CalcError::UnclosedParen));
        assert_eq!(parse_expression("abc"), Err(CalcError::BadNumber));
    }
}