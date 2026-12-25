//! Изолированный прототип: таблица операций Decart 2027 на GPUI Kit 1.1.0.
//! Запуск: `cargo run --release -- [путь к decart_2027.db]`
//! База открывается только на чтение; файлы основного проекта не затрагиваются.

mod data;

use data::{OpRow, load_default};
use gpui_kit::component::{
    ActiveTheme as _, StyledExt as _, TitleBar,
    combobox::{Combobox, ComboboxState},
    date_picker::{DatePicker, DatePickerState},
    h_flex,
    label::Label,
    table::{Column, ColumnSort, DataTable, TableDelegate, TableState},
};
use gpui_kit::*;

/// Источник строк таблицы: операции из реальной базы, отсортированные по дате.
struct OpsDelegate {
    original: Vec<OpRow>,
    rows: Vec<OpRow>,
    columns: Vec<Column>,
}

impl OpsDelegate {
    fn new(rows: Vec<OpRow>) -> Self {
        let columns = vec![
            Column::new("date", "Дата").width(px(105.)).sortable().fixed_left(),
            Column::new("account", "Счёт").width(px(160.)).sortable(),
            Column::new("category", "Категория").width(px(150.)).sortable(),
            Column::new("destination", "Адресат").width(px(140.)).sortable(),
            Column::new("contents", "Содержание").width(px(260.)).sortable(),
            Column::new("sum", "Сумма").width(px(115.)).text_right().sortable(),
            Column::new("currency", "Валюта").width(px(85.)),
            Column::new("rub", "Рубли").width(px(120.)).text_right().sortable(),
            Column::new("balance", "Баланс").width(px(125.)).text_right(),
        ];
        Self {
            rows: rows.clone(),
            original: rows,
            columns,
        }
    }

    /// Текст ячейки; используется и для отрисовки, и для доступности (cell_label).
    fn text(&self, row_ix: usize, col_ix: usize) -> SharedString {
        let Some(row) = self.rows.get(row_ix) else {
            return SharedString::from("");
        };
        let text = match col_ix {
            0 => row.date.clone(),
            1 => row.account.clone(),
            2 => row.category.clone(),
            3 => row.destination.clone(),
            4 => row.contents.clone(),
            5 => format_sum(row.sum),
            6 => row.currency.clone(),
            7 => row.rub.map(format_sum).unwrap_or_default(),
            8 => row.balance.map(format_sum).unwrap_or_default(),
            _ => String::new(),
        };
        text.into()
    }
}

/// Формат суммы: пробел как разделитель тысяч, запятая как десятичный.
fn format_sum(v: f64) -> String {
    let s = format!("{v:.2}").replace('.', ",");
    let (sign, digits) = match s.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", s.as_str()),
    };
    let (int_part, frac_part) = digits.split_once(',').unwrap_or((digits, ""));
    let mut grouped = String::new();
    for (i, ch) in int_part.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            grouped.push(' ');
        }
        grouped.push(ch);
    }
    let grouped: String = grouped.chars().rev().collect();
    let body = format!("{grouped},{frac_part}");
    if v > 0.0 { format!("+{body}") } else { format!("{sign}{body}") }
}

impl TableDelegate for OpsDelegate {
    fn columns_count(&self, _: &App) -> usize {
        self.columns.len()
    }

    fn rows_count(&self, _: &App) -> usize {
        self.rows.len()
    }

    fn column(&self, col_ix: usize, _: &App) -> Column {
        self.columns[col_ix].clone()
    }

    fn perform_sort(
        &mut self,
        col_ix: usize,
        sort: ColumnSort,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) {
        let key = self.columns[col_ix].key.clone();
        let cmp = |a: &OpRow, b: &OpRow| -> std::cmp::Ordering {
            match key.as_ref() {
                "date" => a.date.cmp(&b.date).then(a.id.cmp(&b.id)),
                "account" => a.account.cmp(&b.account),
                "category" => a.category.cmp(&b.category),
                "destination" => a.destination.cmp(&b.destination),
                "contents" => a.contents.cmp(&b.contents),
                "sum" => a.sum.total_cmp(&b.sum),
                "rub" => a.rub.partial_cmp(&b.rub).unwrap_or(std::cmp::Ordering::Equal),
                _ => a.id.cmp(&b.id),
            }
        };
        match sort {
            ColumnSort::Ascending => self.rows.sort_by(cmp),
            ColumnSort::Descending => self.rows.sort_by(|a, b| cmp(b, a)),
            ColumnSort::Default => self.rows.clone_from(&self.original),
        }
        cx.notify();
    }

    fn render_td(
        &mut self,
        row_ix: usize,
        col_ix: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let color = if col_ix == 5 || col_ix == 7 || col_ix == 8 {
            self.rows
                .get(row_ix)
                .map(|r| if r.is_income { cx.theme().green } else { cx.theme().foreground })
                .unwrap_or(cx.theme().foreground)
        } else {
            cx.theme().foreground
        };
        div()
            .w_full()
            .text_color(color)
            .child(self.text(row_ix, col_ix))
    }

    fn cell_label(&self, row_ix: usize, col_ix: usize, _: &App) -> Option<SharedString> {
        (row_ix < self.rows.len() && col_ix < self.columns.len())
            .then(|| self.text(row_ix, col_ix))
    }
}

struct Proto {
    table: Entity<TableState<OpsDelegate>>,
    /// Календарь и выпадающий список добавлены для проверки поповеров и русского текста.
    date_picker: Entity<DatePickerState>,
    accounts: Entity<ComboboxState<Vec<String>>>,
    info: String,
}

impl Proto {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (rows, status) = match load_default() {
            Ok((rows, info)) => {
                let mut names: Vec<String> = rows.iter().map(|r| r.account.clone()).collect();
                names.sort();
                names.dedup();
                let text = format!(
                    "{} · строк: {} · без курса: {} · счетов: {}",
                    info.path.display(),
                    info.rows,
                    info.without_rate,
                    names.len()
                );
                (rows, (text, names))
            }
            Err(err) => (Vec::new(), (err, vec!["Все счета".into()])),
        };
        let (status, accounts_list) = status;
        let table = cx.new(|cx| {
            TableState::new(OpsDelegate::new(rows), window, cx)
                .cell_selectable(true)
                .row_selectable(true)
                .col_resizable(true)
                .col_movable(true)
                .sortable(true)
        });
        let date_picker = cx.new(|cx| DatePickerState::new(window, cx));
        let accounts = cx.new(|cx| ComboboxState::new(accounts_list, vec![], window, cx));
        Self {
            table,
            date_picker,
            accounts,
            info: status,
        }
    }
}

impl Render for Proto {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .v_flex()
            .size_full()
            .child(
                TitleBar::new().child(
                    h_flex()
                        .items_center()
                        .gap_2()
                        .child(Label::new("Decart 2027 — прототип на GPUI Kit")),
                ),
            )
            .child(
                h_flex()
                    .items_center()
                    .gap_3()
                    .px_3()
                    .py_2()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(Label::new(self.info.clone()))
                    .child(div().flex_1())
                    .child(
                        div().w(px(190.)).child(
                            Combobox::new(&self.accounts)
                                .placeholder("Проверка списка: счёт"),
                        ),
                    )
                    .child(
                        div().w(px(190.)).child(
                            DatePicker::new(&self.date_picker)
                                .placeholder("Проверка календаря: ДД.ММ.ГГГГ"),
                        ),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(DataTable::new(&self.table).stripe(true)),
            )
    }
}

fn main() {
    application()
        .with_assets(assets::Assets)
        .run(|cx| {
            init(cx);
            open_window(TitleBar::window_options(), cx, |window, cx| {
                window.set_window_title("Decart 2027 — прототип GPUI Kit");
                cx.new(|cx| Proto::new(window, cx))
            })
            .detach_and_log_err(cx);
        });
}
