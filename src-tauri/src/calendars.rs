//! Декарт 2026 — календари и калькуляторы диалогов/таблиц.
//!
//! Календарей в интерфейсе шесть (операция, инлайн-таблица, счёт, фильтр,
//! отчёт, фильтр настроек), и все они устроены одинаково: хранят год и
//! месяц, строят сетку и листают месяцы. Общая часть вынесена в макрос
//! calendar!, а ниже остаётся только то, что у календарей разное —
//! имена свойств UI и куда писать выбранную дату.

use std::sync::atomic::{ AtomicBool, AtomicI32, Ordering };

use slint::{ ModelRc, Model };
use crate::{ MainWindow, OperationRow };
use crate::calc::{ eval_expr };
use crate::cells::{ cell_commit };
use crate::helpers::{ build_calendar, cal_date, cal_shift, f64_to_str, parse_date_rus, period_from_index, to_ss, today_ym };

/// Правда, пока выражение табличного калькулятора хранит исходную сумму
/// ячейки и первый ввод цифры/точки должен начать новое число, а не
/// дописывать к ней.
static TCALC_FRESH: AtomicBool = AtomicBool::new(false);

/// Ячейка, для которой открыт табличный калькулятор. Фиксируется при открытии,
/// потому что к моменту «Применить» инлайн-правка могла закрыться по blur и
/// сбросить op-edit-row/col — тогда результат уходил бы «в никуда».
static TCALC_ROW: AtomicI32 = AtomicI32::new(-1);
static TCALC_COL: AtomicI32 = AtomicI32::new(-1);

fn tcalc_fresh_key(k: &str) -> bool {
    // цифра или десятичная точка — начало нового числа
    let b = k.as_bytes();
    b.len() == 1 && (b[0].is_ascii_digit() || b[0] == b'.')
}

// ---------- period_changed ----------
/// Применяет выбранный индекс периодичности к черновику операции.
pub fn period_changed(ui: &MainWindow, id: i32) {
    let _ = id;
    let idx = ui.get_op_idx_period();
    let mut d = ui.get_op_draft();
    let (pe, int) = period_from_index(idx);
    d.periodicity = to_ss(&pe);
    d.interval = int;
    ui.set_op_draft(d);
}

// ---------------------------------------------------------------------------
// Календари
// ---------------------------------------------------------------------------
/// Генерирует построение сетки и пару листания месяца для календаря.
/// Имена геттеров и сеттеров свойств MainWindow передаются явно, потому
/// что Slint не даёт обратиться к свойству по строковому имени.
macro_rules! calendar {
    ($update:ident, $prev:ident, $next:ident, $period:ident,
     $get_year:ident, $get_month:ident, $set_year:ident, $set_month:ident,
     $set_cells:ident, $set_today:ident) => {
        pub fn $update(ui: &MainWindow) {
            let y = ui.$get_year();
            let m = ui.$get_month();
            let (cells, today) = build_calendar(y, m as u32);
            ui.$set_cells(ModelRc::new(slint::VecModel::from(cells)));
            ui.$set_today(today);
        }

        pub fn $prev(ui: &MainWindow) {
            let (y, m) = cal_shift(ui.$get_year(), ui.$get_month(), -1);
            ui.$set_month(m);
            ui.$set_year(y);
            $update(ui);
        }

        pub fn $next(ui: &MainWindow) {
            let (y, m) = cal_shift(ui.$get_year(), ui.$get_month(), 1);
            ui.$set_month(m);
            ui.$set_year(y);
            $update(ui);
        }

        /// Прямой выбор месяца и года из виджета календаря.
        pub fn $period(ui: &MainWindow, year: i32, month: i32) {
            ui.$set_year(year);
            ui.$set_month(month.clamp(1, 12));
            $update(ui);
        }
    };
}

// Календарь операции
calendar!(update_op_cal, cal_prev_op, cal_next_op, cal_period_op,
    get_op_cal_year, get_op_cal_month, set_op_cal_year, set_op_cal_month,
    set_op_cal_cells, set_op_cal_today);
// Календарь инлайн-таблицы
calendar!(update_table_cal, tcal_prev, tcal_next, tcal_period,
    get_tcal_year, get_tcal_month, set_tcal_year, set_tcal_month,
    set_tcal_cells, set_tcal_today);
// Календарь счёта
calendar!(update_acc_cal, cal_prev_acc, cal_next_acc, cal_period_acc,
    get_acc_cal_year, get_acc_cal_month, set_acc_cal_year, set_acc_cal_month,
    set_acc_cal_cells, set_acc_cal_today);
// Календарь фильтра
calendar!(update_filter_cal, cal_prev_filter, cal_next_filter, cal_period_filter,
    get_filter_cal_year, get_filter_cal_month, set_filter_cal_year, set_filter_cal_month,
    set_filter_cal_cells, set_filter_cal_today);
// Календарь отчёта
calendar!(update_report_cal, cal_prev_report, cal_next_report, cal_period_report,
    get_report_cal_year, get_report_cal_month, set_report_cal_year, set_report_cal_month,
    set_report_cal_cells, set_report_cal_today);

// ---------- cal_day_op ----------
/// Записывает выбранный день в дату черновика операции.
pub fn cal_day_op(ui: &MainWindow, idx: i32) {
    let y = ui.get_op_cal_year();
    let m = ui.get_op_cal_month() as u32;
    if let Some(s) = cal_date(y, m, idx) {
        let mut draft = ui.get_op_draft();
        draft.date = to_ss(&s);
        ui.set_op_draft(draft);
    }
}

// ---------------------------------------------------------------------------
// Календарь и калькулятор для инлайн-редактирования таблицы
// ---------------------------------------------------------------------------
// ---------- open_table_calendar ----------
/// Открывает календарь инлайн-таблицы, начиная с месяца даты строки.
pub fn open_table_calendar(ui: &MainWindow, row: i32) {
    // инициализируем месяц/год по дате операции
    let ops: Vec<OperationRow> = ui.get_ops().iter().collect();
    let (y, m) = if row >= 0 && (row as usize) < ops.len() {
        match parse_date_rus(&ops[row as usize].date) {
            Some((y, m, _)) => (y, m as i32),
            None => today_ym(),
        }
    } else {
        today_ym()
    };
    ui.set_tcal_year(y);
    ui.set_tcal_month(m);
    update_table_cal(ui);
    ui.set_tcal_visible(true);
}

// ---------- tcal_day ----------
/// Записывает выбранную дату в ячейку даты редактируемой строки.
pub fn tcal_day(ui: &MainWindow, idx: i32) {
    let y = ui.get_tcal_year();
    let m = ui.get_tcal_month() as u32;
    if let Some(s) = cal_date(y, m, idx) {
        let row = ui.get_op_edit_row();
        cell_commit(ui, row, 0, s);
        ui.set_op_edit_row(-1);
        ui.set_op_edit_col(-1);
        ui.set_tcal_visible(false);
    }
}

// ---------- open_table_calc ----------
/// Открывает калькулятор по ячейке: расход — колонка 5, иначе доход.
pub fn open_table_calc(ui: &MainWindow, row: i32, col: i32) {
    let ops: Vec<OperationRow> = ui.get_ops().iter().collect();
    let cur = if row >= 0 && (row as usize) < ops.len() {
        if col == 5 { ops[row as usize].expense.to_string() } else { ops[row as usize].income.to_string() }
    } else {
        String::new()
    };
    ui.set_tcalc_expr(to_ss(&cur));
    // ячейку фиксируем при открытии: tcalc_accept пишет именно по этим координатам
    ui.set_op_edit_row(row);
    ui.set_op_edit_col(col);
    TCALC_ROW.store(row, Ordering::Relaxed);
    TCALC_COL.store(col, Ordering::Relaxed);
    // первый ввод цифры начнёт новое число, а не дополнит текущую сумму
    TCALC_FRESH.store(true, Ordering::Relaxed);
}

// ---------- tcalc_key ----------
/// Обрабатывает клавиши калькулятора таблицы: `C`/`CE`, `+/-`, `%`, `=`,
/// `←` и ввод символов.
pub fn tcalc_key(ui: &MainWindow, k: String) {
    let mut expr = ui.get_tcalc_expr().to_string();
    // первый ввод цифры/точки после открытия заменяет исходную сумму,
    // а не дописывает к ней
    if TCALC_FRESH.swap(false, Ordering::Relaxed) && tcalc_fresh_key(&k) {
        expr.clear();
    }
    if k == "C" || k == "CE" {
        expr.clear();
    } else if k == "+/-" {
        if expr.starts_with('-') { expr.remove(0); } else { expr.insert(0, '-'); }
    } else if k == "=" {
        tcalc_accept(ui);
        return;
    } else if k == "%" {
        if let Some(v) = eval_expr(&expr) {
            expr = f64_to_str(v / 100.0);
        }
    } else if k == "←" {
        expr.pop();
    } else {
        expr.push_str(&k);
    }
    ui.set_tcalc_expr(to_ss(&expr));
}

// ---------- tcalc_accept ----------
/// Вычисляет выражение и записывает результат в редактируемую ячейку.
pub fn tcalc_accept(ui: &MainWindow) {
    let expr = ui.get_tcalc_expr().to_string();
    if let Some(v) = eval_expr(&expr) {
        // Ячейку берём из координат, зафиксированных при открытии: к моменту
        // «Применить» правка могла уже закрыться (blur поля сбросил op-edit-row/col).
        let mut row = TCALC_ROW.load(Ordering::Relaxed);
        let mut col = TCALC_COL.load(Ordering::Relaxed);
        if row < 0 || col < 0 {
            row = ui.get_op_edit_row();
            col = ui.get_op_edit_col();
        }
        if row >= 0 && col >= 0 {
            cell_commit(ui, row, col, f64_to_str(v));
        }
        ui.set_op_edit_row(-1);
        ui.set_op_edit_col(-1);
        TCALC_ROW.store(-1, Ordering::Relaxed);
        TCALC_COL.store(-1, Ordering::Relaxed);
    }
}

// ---------- change_close_table_popup ----------
/// Сбрасывает координаты редактируемой ячейки (закрытие всплывающего окна).
pub fn change_close_table_popup(ui: &MainWindow) {
    ui.set_op_edit_row(-1);
    ui.set_op_edit_col(-1);
    TCALC_ROW.store(-1, Ordering::Relaxed);
    TCALC_COL.store(-1, Ordering::Relaxed);
    ui.set_tcal_visible(false);
}

// ---------- cal_day_acc ----------
/// Записывает выбранный день в дату открытия счёта.
pub fn cal_day_acc(ui: &MainWindow, idx: i32) {
    let y = ui.get_acc_cal_year();
    let m = ui.get_acc_cal_month() as u32;
    if let Some(s) = cal_date(y, m, idx) {
        let mut draft = ui.get_account_draft();
        draft.open_date = to_ss(&s);
        ui.set_account_draft(draft);
    }
}

// ---------- cal_day_filter ----------
/// Записывает выбранный день в «с» (target=0) или «по» черновика фильтра.
pub fn cal_day_filter(ui: &MainWindow, target: i32, idx: i32) {
    let y = ui.get_filter_cal_year();
    let m = ui.get_filter_cal_month() as u32;
    if let Some(s) = cal_date(y, m, idx) {
        let mut f = ui.get_filter_draft();
        if target == 0 { f.from = to_ss(&s); } else { f.to = to_ss(&s); }
        ui.set_filter_draft(f);
    }
}

// ---------- cal_day_report ----------
/// Записывает выбранный день в «с» (target=0) или «по» черновика отчёта.
pub fn cal_day_report(ui: &MainWindow, target: i32, idx: i32) {
    let y = ui.get_report_cal_year();
    let m = ui.get_report_cal_month() as u32;
    if let Some(s) = cal_date(y, m, idx) {
        let mut f = ui.get_report_draft();
        if target == 0 { f.from = to_ss(&s); } else { f.to = to_ss(&s); }
        ui.set_report_draft(f);
    }
}

// ---------- date_to_rus для ячейки ----------
