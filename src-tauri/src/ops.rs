//! Адаптер таблицы операций: перевод данных из сервисного слоя
//! и хранилища в модель окна, диалоги, сохранение.
//!
//! Сборка строк таблицы (фильтр, бегущий баланс, группировка детализации)
//! живёт в [`crate::services::ops`], SQL — в [`crate::store::ops`]; здесь
//! только склейка с интерфейсом и CRUD-обработчики.

use crate::ui_model::ListModel;
use rusqlite::{params, Connection};
use std::collections::HashSet;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{LazyLock, Mutex};
use crate::{ MainWindow, OpDraft, OpPropsDraft, OperationRow, StatusInfo, FlagItem, ComboItem, TabInfo, FilterSettings };
use crate::db::{ open_db, ExecLogger };
use crate::combos::{ load_combos };
use crate::helpers::{ filter_label, format_amount, index_of, national_currency_id, parse_f64, period_from_index, period_index, props_period_from_index, props_period_index, to_ss, today_rus };
use crate::menus::{ info_dialog };
use crate::refs::{ refresh_refs };
use crate::store::ops as ops_store;
use crate::store::ops::OpFilter;
use crate::store::{ BookmarkRepo, Repository };
use crate::tabs::{ refresh_tabs };

/// Репозиторий закладок (для сохранённого фильтра активной закладки).
const BOOKMARK_REPO: BookmarkRepo = BookmarkRepo;

// Раскрытые группы детализации (group_id), сохраняются между перезагрузками таблицы.
static EXPANDED: LazyLock<Mutex<HashSet<i64>>> = LazyLock::new(|| Mutex::new(HashSet::new()));

// Операция, созданная через «Операции → Добавить»: показывается на краю
// таблицы (в начале при сортировке по убыванию, в конце — по возрастанию),
// пока не будет добавлена следующая.
static PIN_BOTTOM_ID: AtomicI64 = AtomicI64::new(0);

/// Снимок множества раскрытых групп детализации (копия под мьютексом).
fn expanded_snapshot() -> HashSet<i64> {
    EXPANDED.lock().unwrap().clone()
}

// ---------- toggle_group_expanded ----------
/// Переключает раскрытие группы детализации по её group_id.
pub fn toggle_group_expanded(g: i64) {
    let mut set = EXPANDED.lock().unwrap();
    if !set.remove(&g) {
        set.insert(g);
    }
}

// ---------- set_group_expanded ----------
/// Помечает группу детализации раскрытой.
pub fn set_group_expanded(g: i64) {
    EXPANDED.lock().unwrap().insert(g);
}

// ---------- remove_group_expanded ----------
/// Убирает группу из списка раскрытых.
pub fn remove_group_expanded(g: i64) {
    EXPANDED.lock().unwrap().remove(&g);
}

// ---------- active_bookmark_filter ----------
/// Сохранённый фильтр активной вкладки-закладки, если для неё включён
/// переключатель «применить фильтр». Иначе `None` — таблица фильтруется
/// только общим черновиком (счёт, закладки «Долги»/«Ссуды»).
fn active_bookmark_filter(ui: &MainWindow, conn: &Connection) -> Option<FilterSettings> {
    let tabs: Vec<TabInfo> = ui.get_tabs().iter().collect();
    let t = tabs.iter().find(|t| t.is_selected)?;
    if !t.is_bookmark || t.id <= 0 {
        return None;
    }
    let b = BOOKMARK_REPO.get(conn, t.id as i64).ok().flatten()?;
    if !b.apply_filter {
        return None;
    }
    crate::filter_settings::fs_deserialize(&b.filter)
}

/// Разбирает сумму из поля фильтра; пустая или некорректная строка — `None`.
fn parse_sum(s: &str) -> Option<f64> {
    let t = s.trim().replace(' ', "").replace(',', ".");
    if t.is_empty() {
        None
    } else {
        t.parse::<f64>().ok()
    }
}

// ---------- load_ops ----------
/// Загружает операции с учётом фильтра: строки собирает сервисный слой
/// (бегущий баланс, «Рубли», детализация, метки), здесь — перевод в модель
/// окна и обновление таблицы со строкой статуса.
pub fn load_ops(ui: &MainWindow, conn: &Connection) {
    let mut filter = {
        let d = ui.get_filter_draft();
        OpFilter {
            from: d.from.to_string().trim().to_string(),
            to: d.to.to_string().trim().to_string(),
            account_id: d.account_id as i64,
            category_id: d.category_id as i64,
            category_ids: ui.get_filter_category_ids().iter().map(|v| v as i64).collect(),
            destination_id: d.destination_id as i64,
            address_id: d.address_id as i64,
            flag_id: d.flag_id as i64,
            direction: d.direction,
            contents: d.contents.to_string().trim().to_string(),
            sort_asc: ui.get_gen_sort_asc(),
            ..OpFilter::default()
        }
    };
    // Сохранённый фильтр закладки накладывается поверх общего фильтра.
    if let Some(fs) = active_bookmark_filter(ui, conn) {
        if !fs.from.trim().is_empty() {
            filter.from = fs.from.trim().to_string();
        }
        if !fs.to.trim().is_empty() {
            filter.to = fs.to.trim().to_string();
        }
        // В диалоге фильтра: 0 — всё, 1 — расходы, 2 — доходы.
        // В OpFilter: 0 — всё, 1 — доходы, 2 — расходы.
        match fs.direction {
            1 => filter.direction = 2,
            2 => filter.direction = 1,
            _ => {}
        }
        filter.currency_id = fs.currency_id as i64;
        filter.sum_enabled = fs.sum_enabled;
        if fs.sum_enabled {
            filter.sum_from = parse_sum(&fs.sum_from);
            filter.sum_to = parse_sum(&fs.sum_to);
        }
        filter.list_type = fs.list_type;
        filter.sel_ids = crate::filter_settings::fs_parse_sel(&fs.sel);
        filter.exclude_all = fs.exclude_all;
    }

    // ошибка чтения (например, «база занята») не должна стирать таблицу:
    // оставляем на экране прежние строки и пишем причину в журнал
    let mut rows = match crate::services::ops::build_rows_result(conn, &filter, &expanded_snapshot()) {
        Ok(v) => v,
        Err(e) => {
            crate::db::log_ui_error(&format!("таблица операций не загружена: {e}"));
            return;
        }
    };

    // только что добавленная операция переносится на край таблицы, к которому
    // она будет «прибита» после заполнения: в начало при сортировке по
    // убыванию (новые сверху) и в конец при сортировке по возрастанию.
    // Привязка действует ровно на одну загрузку.
    let pin = PIN_BOTTOM_ID.swap(0, Ordering::Relaxed);
    let mut pinned_row: i32 = -1;
    if pin > 0
        && let Some(pos) = rows.iter().position(|r| r.id == pin && r.detail_role == 0) {
            let row = rows.remove(pos);
            if ui.get_gen_sort_asc() {
                rows.push(row);
                pinned_row = rows.len() as i32 - 1;
            } else {
                rows.insert(0, row);
                pinned_row = 0;
            }
        }

    // Одна общая пустая модель меток: строки без меток ссылаются на неё,
    // а не создают по модели на каждую строку при перезагрузке таблицы.
    let no_flags: ListModel<FlagItem> = ListModel::from(Vec::new());

    let ops: Vec<OperationRow> = rows
        .into_iter()
        .map(|r| OperationRow {
            id: r.id as i32,
            date: to_ss(&r.date),
            contents: to_ss(&r.contents),
            notes: to_ss(&r.notes),
            amount: to_ss(&r.amount),
            expense: to_ss(&r.expense),
            income: to_ss(&r.income),
            balance: to_ss(&r.balance),
            remain: to_ss(&r.remain),
            remain_pct: to_ss(&r.remain_pct),
            is_income: r.is_income,
            is_unconfirmed: r.is_unconfirmed,
            is_expanded: r.is_expanded,
            is_selected: r.is_selected,
            is_checked: false,
            category: to_ss(&r.category),
            destination: to_ss(&r.destination),
            address: to_ss(&r.address),
            account: to_ss(&r.account),
            currency: to_ss(&r.currency),
            rub: to_ss(&r.rub),
            detail_role: r.detail_role,
            group_id: r.group_id as i32,
            child_count: r.child_count,
            is_periodic: r.is_periodic,
            flags: String::default(),
            is_auto: r.is_auto,
            flags_list: if r.flags.is_empty() {
                no_flags.clone()
            } else {
                ListModel::from(
                    r.flags
                        .iter()
                        .map(|f| FlagItem {
                            id: -1,
                            name: String::default(),
                            icon: f.icon,
                            color: f.color,
                        })
                        .collect::<Vec<FlagItem>>(),
                )
            },
        })
        .collect();

    // число операций считаем по уже собранному списку, не обходя модель заново
    let count = ops.iter().filter(|r| r.detail_role != 1).count() as i64;

    ui.set_ops(ListModel::from(ops));
    // Новая операция встала на край таблицы — прокручиваем список к ней.
    if pinned_row >= 0 {
        ui.set_op_ensure_row(pinned_row);
    }
    // Стрелок столько же, сколько колонок таблицы (см. `helpers::COL_COUNT`).
    ui.set_sort_arrows(ListModel::from(vec![String::default(); crate::helpers::COL_COUNT]));

    // статус
    set_status(ui, conn, count);
}

// ---------- refresh_status ----------
/// Обновляет статус: валюту, баланс по фильтру, число операций, подпись фильтра.
pub fn refresh_status(ui: &MainWindow, conn: &Connection) {
    let count: i64 = ui.get_ops().iter().filter(|r| r.detail_role != 1).count() as i64;
    set_status(ui, conn, count);
}

// ---------- set_status ----------
/// Заполняет строку статуса; число операций передаётся готовым.
fn set_status(ui: &MainWindow, conn: &Connection, count: i64) {
    let d = ui.get_filter_draft();
    let acc_id = d.account_id as i64;
    let (currency_name, balance) = if acc_id > 0 {
        (
            ops_store::account_currency_name(conn, acc_id).unwrap_or_default(),
            ops_store::account_balance(conn, acc_id).unwrap_or(0.0),
        )
    } else {
        (
            ops_store::national_currency_name(conn).unwrap_or_default(),
            ops_store::all_ops_balance(conn).unwrap_or(0.0),
        )
    };
    let filter_text = if let Some(fs) = active_bookmark_filter(ui, conn) {
        crate::filter_settings::fs_label(conn, &fs)
    } else {
        filter_label(conn, &d)
    };
    ui.set_status(StatusInfo {
        currency: to_ss(&currency_name),
        balance: to_ss(&format_amount(conn, balance, national_currency_id(conn))),
        op_count: to_ss(&count.to_string()),
        filter: to_ss(&filter_text),
    });
}

// ---------------------------------------------------------------------------
// Буфер обмена операций: «Вырезать», «Скопировать», «Вставить» в меню «Правка»
// ---------------------------------------------------------------------------

// ---------- OpClip ----------
/// Снимок операции вместе с её метками.
#[derive(Clone)]
struct OpClip {
    date: String,
    account_id: i64,
    category_id: i64,
    destination_id: i64,
    address_id: i64,
    contents: String,
    notes: String,
    sum: f64,
    currency_id: i64,
    is_income: i64,
    flags: Vec<i64>,
}

static OP_CLIP: LazyLock<Mutex<Option<OpClip>>> = LazyLock::new(|| Mutex::new(None));

// ---------- clip_current ----------
/// Кладёт текущую операцию в буфер обмена. Возвращает false, если
/// операция не выбрана.
fn clip_current(ui: &MainWindow) -> bool {
    let Some(id) = selected_op_id(ui) else {
        info_dialog(ui, "Операция", "Сначала выберите операцию в таблице.");
        return false;
    };
    let conn = open_db().unwrap();
    let row = conn.query_row(
        "SELECT date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income \
         FROM operations WHERE id = ?1",
        params![id],
        |r| {
            Ok(OpClip {
                date: r.get(0)?,
                account_id: r.get(1)?,
                category_id: r.get(2)?,
                destination_id: r.get(3)?,
                address_id: r.get(4)?,
                contents: r.get(5)?,
                notes: r.get(6)?,
                sum: r.get(7)?,
                currency_id: r.get(8)?,
                is_income: r.get(9)?,
                flags: Vec::new(),
            })
        },
    );
    let Ok(mut clip) = row else {
        return false;
    };
    if let Ok(mut st) = conn.prepare("SELECT flag_id FROM operation_flags WHERE operation_id = ?1")
        && let Ok(rows) = st.query_map(params![id], |r| r.get::<_, i64>(0))
    {
        clip.flags = rows.flatten().collect();
    }
    if let Ok(mut guard) = OP_CLIP.lock() {
        *guard = Some(clip);
    }
    true
}

// ---------- op_copy ----------
/// «Скопировать»: операция остаётся, снимок уходит в буфер.
pub fn op_copy(ui: &MainWindow) {
    clip_current(ui);
}

// ---------- op_cut ----------
/// «Вырезать»: снимок в буфер, сама операция удаляется.
pub fn op_cut(ui: &MainWindow) {
    if clip_current(ui) {
        delete_op(ui);
    }
}

// ---------- op_paste ----------
/// «Вставить»: копия операции добавляется в конец текущей таблицы.
pub fn op_paste(ui: &MainWindow) {
    let clip = OP_CLIP.lock().ok().and_then(|g| g.clone());
    let Some(c) = clip else {
        info_dialog(ui, "Операция", "Буфер обмена пуст.");
        return;
    };
    let conn = open_db().unwrap();
    let Ok(tx) = conn.unchecked_transaction() else { return };
    let res = tx.execute_logged(
        "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income, is_confirmed, periodicity, interval, group_id, op_type) \
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,1,'',0,0,0)",
        params![
            c.date, c.account_id, c.category_id, c.destination_id, c.address_id,
            c.contents, c.notes, c.sum, c.currency_id, c.is_income
        ],
    );
    if res.is_err() {
        let _ = tx.rollback();
        info_dialog(
            ui,
            "Вставка",
            "Не удалось вставить операцию: счёт, категория или валюта из буфера больше не существуют.",
        );
        return;
    }
    let id = tx.last_insert_rowid();
    for f in &c.flags {
        let _ = tx.execute_logged(
            "INSERT OR IGNORE INTO operation_flags (operation_id, flag_id) VALUES (?1, ?2)",
            params![id, f],
        );
    }
    let _ = tx.commit();
    PIN_BOTTOM_ID.store(id, Ordering::Relaxed);
    refresh_ops(ui);
}

// ---------- delete_op ----------
/// Удаляет выбранную операцию; для заголовка детализации — всю группу.
pub fn delete_op(ui: &MainWindow) {
    let idx = ui.get_op_selected_row();
    let Some(row) = (idx >= 0).then(|| ui.get_ops().row_data(idx as usize)).flatten() else {
        return;
    };
    let conn = open_db().unwrap();
    // в журнал — что именно удалено: по нему видно, чей клик унёс строку
    crate::db::log_ui_note(&format!(
        "удаление: id={}, группа={}, роль={}, строка={}",
        row.id, row.group_id, row.detail_role, idx
    ));
    if row.detail_role == 1 {
        // удаление заголовка детализации удаляет всю группу
        let _ = conn.execute_logged("DELETE FROM operations WHERE group_id = ?1", params![row.group_id as i64]);
    } else {
        // перевод удаляется вместе с парной операцией
        let pair: i64 = conn
            .query_row("SELECT pair_id FROM operations WHERE id = ?1", params![row.id as i64], |r| r.get(0))
            .unwrap_or(0);
        if pair > 0 {
            let _ = conn.execute_logged(
                "DELETE FROM operations WHERE id IN (?1, ?2)",
                params![row.id as i64, pair],
            );
        } else {
            let _ = conn.execute_logged("DELETE FROM operations WHERE id = ?1", params![row.id as i64]);
        }
    }
    refresh_ops(ui);
}

// ---------- open_op_dialog ----------
/// Открывает диалог операции. kind: "new" | "edit" | "transfer".
pub fn open_op_dialog(ui: &MainWindow, kind: &str) {
    let conn = open_db().unwrap();
    let mut transfer_mode = kind == "transfer";

    match kind {
        "transfer" => {
            // новая операция-перевод: счет-источник из фильтра, второй счет — первый доступный
            let d = ui.get_filter_draft();
            let from = if d.account_id > 0 {
                d.account_id as i64
            } else {
                conn.query_row("SELECT id FROM accounts ORDER BY id LIMIT 1", [], |r| r.get(0)).unwrap_or(0)
            };
            let to = conn
                .query_row("SELECT id FROM accounts WHERE id <> ?1 ORDER BY id LIMIT 1", params![from], |r| r.get(0))
                .unwrap_or(0);
            let cur = account_currency(&conn, from);
            ui.set_op_draft(OpDraft {
                account_id: from as i32,
                to_account_id: to as i32,
                date: to_ss(&today_rus()),
                currency_id: cur as i32,
                rate: to_ss("1"),
                is_income: false,
                ..OpDraft::default()
            });
        }
        "edit" => {
            // загрузить выбранную (для заголовка детализации — первую операцию группы)
            let idx = ui.get_op_selected_row();
            let mut id = 0i64;
            if idx >= 0
                && let Some(row) = ui.get_ops().row_data(idx as usize) {
                    id = if row.detail_role == 1 {
                        head_first_member(&conn, row.group_id as i64).unwrap_or(0)
                    } else {
                        row.id as i64
                    };
                }
            if id > 0 {
                let mut d = load_op_draft(&conn, id);
                // если открыт приход перевода — правим его расходную половину
                if d.to_account_id > 0 && d.is_income {
                    let pair: i64 = conn
                        .query_row("SELECT pair_id FROM operations WHERE id = ?1", params![id], |r| r.get(0))
                        .unwrap_or(0);
                    if pair > 0 {
                        d = load_op_draft(&conn, pair);
                    }
                }
                transfer_mode = d.to_account_id > 0;
                ui.set_op_draft(d);
            } else {
                ui.set_op_draft(OpDraft::default());
            }
        }
        _ => {
            // новая операция: счёт и валюта — из текущей вкладки, дата — сегодня
            let d = ui.get_filter_draft();
            let mut account_id = d.account_id as i64;
            if account_id <= 0 {
                account_id = conn
                    .query_row("SELECT id FROM accounts ORDER BY id LIMIT 1", [], |r| r.get(0))
                    .unwrap_or(0);
            }
            let cur = if account_id > 0 {
                account_currency(&conn, account_id)
            } else {
                national_currency_id(&conn)
            };
            ui.set_op_draft(OpDraft {
                account_id: account_id as i32,
                currency_id: cur as i32,
                date: to_ss(&today_rus()),
                rate: to_ss("1"),
                ..OpDraft::default()
            });
        }
    }
    ui.set_op_transfer_mode(transfer_mode);
    ui.set_op_dialog_visible(true);
    sync_op_indices(ui, &conn);
    op_flag_sync(ui, &conn);
    ui.set_calc_expr(ui.get_op_draft().sum.clone());
}

// ---------- account_currency ----------
/// Валюта счёта (национальная, если счёт не найден).
fn account_currency(conn: &Connection, account_id: i64) -> i64 {
    conn.query_row("SELECT currency_id FROM accounts WHERE id = ?1", params![account_id], |r| r.get(0))
        .unwrap_or_else(|_| national_currency_id(conn))
}

// ---------- load_op_draft ----------
/// Читает операцию по id и возвращает её драфт для диалога.
pub fn load_op_draft(conn: &Connection, id: i64) -> OpDraft {
    let mut d = conn.query_row(
        "SELECT id, account_id, date, contents, notes, sum, currency_id, category_id, destination_id, address_id, is_income, is_confirmed, periodicity, interval, to_account_id FROM operations WHERE id = ?1",
        params![id],
        |r| {
            Ok(OpDraft {
                id: r.get(0)?,
                account_id: r.get(1)?,
                date: to_ss(&r.get::<_, String>(2)?),
                contents: to_ss(&r.get::<_, String>(3)?),
                notes: to_ss(&r.get::<_, String>(4)?),
                sum: format_amount(conn, r.get::<_, f64>(5)?, r.get::<_, i64>(6)?).into(),
                currency_id: r.get(6)?,
                category_id: r.get(7)?,
                destination_id: r.get(8)?,
                address_id: r.get(9)?,
                is_income: r.get::<_, i64>(10)? == 1,
                periodicity: to_ss(&r.get::<_, String>(12)?),
                interval: r.get(13)?,
                to_account_id: r.get(14)?,
                rate: to_ss("1"),
            })
        },
    )
    .unwrap_or_default();
    // курс перевода восстанавливаем из парной операции
    if d.to_account_id > 0
        && let Ok(pair_sum) = conn.query_row(
            "SELECT sum FROM operations WHERE pair_id = ?1 LIMIT 1",
            params![id],
            |r| r.get::<_, f64>(0),
        ) {
            let base = parse_f64(d.sum.as_ref());
            if pair_sum > 0.0 && base > 0.0 {
                d.rate = to_ss(&crate::helpers::f64_to_str(pair_sum / base));
            }
        }
    d
}

// ---------- sync_op_indices ----------
/// Синхронизирует индексы комбобоксов диалога с текущим драфтом операции.
pub fn sync_op_indices(ui: &MainWindow, conn: &Connection) {
    let d = ui.get_op_draft();
    ui.set_op_idx_account(index_of(&ui.get_accounts(), d.account_id));
    ui.set_op_idx_category(index_of(&ui.get_categories(), d.category_id));
    ui.set_op_idx_destination(index_of(&ui.get_destinations(), d.destination_id));
    ui.set_op_idx_address(index_of(&ui.get_addresses(), d.address_id));
    ui.set_op_idx_currency(index_of(&ui.get_currencies(), d.currency_id));
    ui.set_op_idx_period(period_index(d.periodicity.as_ref(), d.interval));
    ui.set_op_idx_to_account(index_of(&ui.get_accounts(), d.to_account_id));
    let _ = conn;
}

// ---------- round2 ----------
/// Округление суммы до двух знаков.
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

// ---------- save_rate ----------
/// Записывает курс перевода в таблицу rates, если одна из валют национальная.
fn save_rate(conn: &Connection, date: &str, cur_from: i64, cur_to: i64, sum: f64, target_sum: f64) {
    let national = national_currency_id(conn);
    let (cur, amount) = if cur_from == national && cur_to != national {
        (cur_to, sum / target_sum)
    } else if cur_to == national && cur_from != national {
        (cur_from, target_sum / sum)
    } else {
        return;
    };
    if amount <= 0.0 {
        return;
    }
    let existing: Option<i64> = conn
        .query_row(
            "SELECT id FROM rates WHERE currency_id = ?1 AND date = ?2 LIMIT 1",
            params![cur, date],
            |r| r.get(0),
        )
        .ok();
    match existing {
        Some(id) => {
            let _ = conn.execute_logged("UPDATE rates SET amount = ?1, nominal = 1 WHERE id = ?2", params![amount, id]);
        }
        None => {
            let _ = conn.execute_logged(
                "INSERT INTO rates (date, currency_id, amount, nominal) VALUES (?1, ?2, ?3, 1)",
                params![date, cur, amount],
            );
        }
    }
}

// ---------- create_transfer_pair ----------
/// Создаёт две связанные операции перевода: расход на счёте-источнике и
/// приход на счёте-получателе. replace_id — операция, которую заменяем
/// (правка перевода): её пара тоже удаляется.
#[allow(clippy::too_many_arguments)]
pub fn create_transfer_pair(
    conn: &Connection,
    date: &str,
    from: i64,
    to: i64,
    sum: f64,
    rate: f64,
    category_id: i64,
    destination_id: i64,
    address_id: i64,
    contents: &str,
    notes: &str,
    flags: &[i64],
    replace_id: i64,
) -> Result<(i64, i64), String> {
    if from <= 0 || to <= 0 {
        return Err("Выберите счёт-источник и счёт-получатель.".into());
    }
    if from == to {
        return Err("Счёт-источник и счёт-получатель совпадают.".into());
    }
    if sum <= 0.0 {
        return Err("Сумма перевода должна быть больше нуля.".into());
    }
    let cur_from = account_currency(conn, from);
    let cur_to = account_currency(conn, to);
    let rate = if rate > 0.0 { rate } else { 1.0 };
    let target_sum = if cur_from == cur_to { sum } else { round2(sum * rate) };

    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    if replace_id > 0 {
        let pair: i64 = tx
            .query_row("SELECT pair_id FROM operations WHERE id = ?1", params![replace_id], |r| r.get(0))
            .unwrap_or(0);
        let _ = tx.execute_logged("DELETE FROM operations WHERE id = ?1", params![replace_id]);
        if pair > 0 {
            let _ = tx.execute_logged("DELETE FROM operations WHERE id = ?1", params![pair]);
        }
    }
    let src_cat = if category_id > 0 { category_id } else { blank_category_id(&tx) };
    // Для перевода со счета приходная сторона получает категорию "Приход со счета".
    let src_cat_name: String = tx
        .query_row("SELECT name FROM categories WHERE id = ?1", params![src_cat], |r| r.get(0))
        .unwrap_or_default();
    let dst_cat = if src_cat_name == "Перевод со счета" {
        tx.query_row("SELECT id FROM categories WHERE name = 'Приход со счета' LIMIT 1", [], |r| r.get(0))
            .unwrap_or(src_cat)
    } else {
        src_cat
    };
    let text = if contents.trim().is_empty() { "Перевод" } else { contents };

    let _ = tx.execute_logged(
        "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, \
            is_income, is_confirmed, periodicity, interval, group_id, to_account_id, op_type) \
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,0,1,'',0,0,?10,0)",
        params![date, from, src_cat, destination_id, address_id, text, notes, sum, cur_from, to],
    );
    let src_id = tx.last_insert_rowid();
    let _ = tx.execute_logged(
        "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, \
            is_income, is_confirmed, periodicity, interval, group_id, to_account_id, pair_id, op_type) \
         VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,1,1,'',0,0,?10,?11,0)",
        params![date, to, dst_cat, destination_id, address_id, text, notes, target_sum, cur_to, from, src_id],
    );
    let dst_id = tx.last_insert_rowid();
    let _ = tx.execute_logged("UPDATE operations SET pair_id = ?1 WHERE id = ?2", params![dst_id, src_id]);
    for k in flags {
        for op in [src_id, dst_id] {
            let _ = tx.execute_logged(
                "INSERT OR IGNORE INTO operation_flags (operation_id, flag_id) VALUES (?1, ?2)",
                params![op, k],
            );
        }
    }
    save_rate(&tx, date, cur_from, cur_to, sum, target_sum);
    tx.commit().map_err(|e| e.to_string())?;
    Ok((src_id, dst_id))
}


/// Сохраняет операцию из диалога (insert при id=0, иначе update) вместе с метками.
pub fn save_op(ui: &MainWindow) {
    if ui.get_op_transfer_mode() {
        save_transfer(ui);
        return;
    }
    let conn = open_db().unwrap();
    let d = ui.get_op_draft();
    let id = d.id as i64;
    let sum = parse_f64(d.sum.as_ref());
    let (periodicity, interval) = period_from_index(ui.get_op_idx_period());
    let date = if d.date.to_string().is_empty() { today_rus() } else { d.date.to_string() };
    let keys: Vec<i64> = ui.get_op_flags_checked().iter().enumerate()
        .filter_map(|(i, v)| if v { ui.get_flags().row_data(i).map(|x| x.id as i64) } else { None })
        .collect();
    let mut account_id = d.account_id as i64;
    if account_id <= 0 {
        account_id = conn.query_row("SELECT id FROM accounts ORDER BY id LIMIT 1", [], |r| r.get(0)).unwrap_or(0);
    }
    let mut category_id = d.category_id as i64;
    if category_id <= 0 {
        category_id = conn.query_row("SELECT id FROM categories ORDER BY id LIMIT 1", [], |r| r.get(0)).unwrap_or(0);
    }
    let mut currency_id = d.currency_id as i64;
    if currency_id <= 0 {
        currency_id = national_currency_id(&conn);
    }

    let mut created_id = 0i64;
    if id == 0 {
        let tx = match conn.unchecked_transaction() {
            Ok(t) => t,
            Err(_) => return,
        };
        tx.execute(
            "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income, is_confirmed, periodicity, interval, op_type) \
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
            params![date, account_id, category_id, d.destination_id as i64, d.address_id as i64,
                d.contents.to_string(), d.notes.to_string(), sum, currency_id, d.is_income as i64, 1, periodicity, interval, 0],
        ).unwrap();
        created_id = tx.last_insert_rowid();
        for k in keys {
            let _ = tx.execute_logged("INSERT INTO operation_flags (operation_id, flag_id) VALUES (?1,?2)", params![created_id, k]);
        }
        let _ = tx.commit();
    } else {
        let tx = match conn.unchecked_transaction() {
            Ok(t) => t,
            Err(_) => return,
        };
        tx.execute(
            "UPDATE operations SET date=?1, account_id=?2, category_id=?3, destination_id=?4, address_id=?5, contents=?6, notes=?7, sum=?8, currency_id=?9, is_income=?10, periodicity=?11, interval=?12 WHERE id=?13",
            params![date, account_id, category_id, d.destination_id as i64, d.address_id as i64,
                d.contents.to_string(), d.notes.to_string(), sum, currency_id, d.is_income as i64, periodicity, interval, id],
        ).unwrap();
        let _ = tx.execute_logged("DELETE FROM operation_flags WHERE operation_id = ?1", params![id]);
        for k in keys {
            let _ = tx.execute_logged("INSERT INTO operation_flags (operation_id, flag_id) VALUES (?1,?2)", params![id, k]);
        }
        let _ = tx.commit();
    }
    ui.set_op_dialog_visible(false);
    // новая операция показывается на краю текущей таблицы (по направлению
    // сортировки) и выделяется
    if created_id > 0 {
        PIN_BOTTOM_ID.store(created_id, Ordering::Relaxed);
        refresh_ops(ui);
        select_op_by_id(ui, created_id);
    } else {
        refresh_ops(ui);
    }
}

// ---------- save_transfer ----------
/// Сохраняет перевод из диалога: парная операция и курс.
fn save_transfer(ui: &MainWindow) {
    let conn = open_db().unwrap();
    let d = ui.get_op_draft();
    let date = if d.date.to_string().is_empty() { today_rus() } else { d.date.to_string() };
    let keys: Vec<i64> = ui.get_op_flags_checked().iter().enumerate()
        .filter_map(|(i, v)| if v { ui.get_flags().row_data(i).map(|x| x.id as i64) } else { None })
        .collect();
    let res = create_transfer_pair(
        &conn,
        &date,
        d.account_id as i64,
        d.to_account_id as i64,
        parse_f64(d.sum.as_ref()),
        parse_f64(d.rate.as_ref()),
        d.category_id as i64,
        d.destination_id as i64,
        d.address_id as i64,
        d.contents.as_ref(),
        d.notes.as_ref(),
        &keys,
        d.id as i64,
    );
    match res {
        Ok(_) => {
            ui.set_op_dialog_visible(false);
            refresh_ops(ui);
        }
        Err(msg) => info_dialog(ui, "Перевод", &msg),
    }
}

// ---------- refresh_after_change ----------
/// Полная перезагрузка таблицы операций, вкладок, справочников и комбобоксов.
/// Нужна только когда меняются счета, вкладки или справочники.
pub fn refresh_after_change(ui: &MainWindow) {
    let conn = open_db().unwrap();
    refresh_tabs(ui, &conn);
    refresh_refs(ui, &conn);
    load_combos(ui, &conn);
}

// ---------- refresh_ops ----------
/// Перезагрузка только таблицы операций и статуса. Используется, когда
/// справочники, вкладки и комбобоксы не менялись.
pub fn refresh_ops(ui: &MainWindow) {
    let conn = open_db().unwrap();
    load_ops(ui, &conn);
}

// ---------------------------------------------------------------------------
// Флажки и калькулятор
// ---------------------------------------------------------------------------
// ---------- op_flag_sync ----------
/// Проставляет отметки меток диалога операции по данным БД.
pub fn op_flag_sync(ui: &MainWindow, conn: &Connection) {
    let d = ui.get_op_draft();
    let id = d.id as i64;
    let count = ui.get_flags().row_count();
    let mut selected = HashSet::new();
    if id > 0
        && let Ok(mut stmt) = conn.prepare("SELECT flag_id FROM operation_flags WHERE operation_id = ?1")
            && let Ok(iter) = stmt.query_map(params![id], |r| r.get::<_, i64>(0)) {
                for x in iter.flatten() {
                    selected.insert(x);
                }
            }
    let mut checked = vec![false; count];
    for (i, item) in checked.iter_mut().enumerate() {
        if let Some(f) = ui.get_flags().row_data(i) {
            *item = selected.contains(&(f.id as i64));
        }
    }
    ui.set_op_flags_checked(ListModel::from(checked));
}

// ---------- op_flag_toggled ----------
/// Обновляет отметку одной метки в диалоге операции.
pub fn op_flag_toggled(ui: &MainWindow, idx: i32, val: bool) {
    let mut v: Vec<bool> = ui.get_op_flags_checked().iter().collect();
    if idx >= 0 && (idx as usize) < v.len() {
        v[idx as usize] = val;
        ui.set_op_flags_checked(ListModel::from(v));
    }
}

// ---------- open_table_flags ----------
/// Открывает всплывающий список меток для строки таблицы.
pub fn open_table_flags(ui: &MainWindow, conn: &Connection, row: i32) {
    let count = ui.get_flag_items().row_count();
    let mut checked = vec![false; count];
    let mut selected = HashSet::new();
    if row >= 0
        && let Some(r) = ui.get_ops().row_data(row as usize)
            && r.id > 0
                && let Ok(mut stmt) = conn.prepare("SELECT flag_id FROM operation_flags WHERE operation_id = ?1")
                    && let Ok(iter) = stmt.query_map(params![r.id as i64], |x| x.get::<_, i64>(0)) {
                        for x in iter.flatten() {
                            selected.insert(x);
                        }
                    }
    for (i, slot) in checked.iter_mut().enumerate() {
        if let Some(item) = ui.get_flag_items().row_data(i) {
            *slot = selected.contains(&(item.id as i64));
        }
    }
    ui.set_op_table_flags_checked(ListModel::from(checked));
}

// ---------- op_table_flag_toggled ----------
/// Обновляет отметку метки во всплывающем списке таблицы.
pub fn op_table_flag_toggled(ui: &MainWindow, idx: i32, val: bool) {
    let mut v: Vec<bool> = ui.get_op_table_flags_checked().iter().collect();
    if idx >= 0 && (idx as usize) < v.len() {
        v[idx as usize] = val;
        ui.set_op_table_flags_checked(ListModel::from(v));
    }
}

// ---------- op_table_flag_save ----------
/// Сохраняет набор меток строки таблицы в БД.
pub fn op_table_flag_save(ui: &MainWindow, conn: &Connection) {
    let row = ui.get_op_edit_row();
    let mut keys: Vec<i64> = Vec::new();
    let count = ui.get_op_table_flags_checked().row_count();
    for i in 0..count {
        if let Some(v) = ui.get_op_table_flags_checked().row_data(i)
            && v
                && let Some(item) = ui.get_flag_items().row_data(i) {
                    keys.push(item.id as i64);
                }
    }
    if row >= 0
        && let Some(r) = ui.get_ops().row_data(row as usize)
            && r.id > 0 {
                let id = r.id as i64;
                if let Ok(tx) = conn.unchecked_transaction() {
                    let _ = tx.execute_logged("DELETE FROM operation_flags WHERE operation_id = ?1", params![id]);
                    for k in keys {
                        let _ = tx.execute_logged("INSERT INTO operation_flags (operation_id, flag_id) VALUES (?1,?2)", params![id, k]);
                    }
                    let _ = tx.commit();
                }
                refresh_ops(ui);
            }
}

// ---------------------------------------------------------------------------
// Свойства операции (вкладки «Общие» и «Периодичность»), детализация, периодичность
// ---------------------------------------------------------------------------
// ---------- selected_op_id ----------
// Реальный id операции под курсором. Для синтетического заголовка детализации
// возвращается первая операция группы.
/// Возвращает id первой операции группы (для синтетического заголовка).
fn head_first_member(conn: &Connection, g: i64) -> Option<i64> {
    conn.query_row(
        "SELECT id FROM operations WHERE group_id = ?1 ORDER BY id LIMIT 1",
        params![g],
        |r| r.get::<_, i64>(0),
    )
    .ok()
}

fn selected_op_id(ui: &MainWindow) -> Option<i64> {
    let idx = ui.get_op_selected_row();
    if idx < 0 {
        return None;
    }
    let row = ui.get_ops().row_data(idx as usize)?;
    if row.id > 0 {
        return Some(row.id as i64);
    }
    if row.detail_role == 1 {
        let conn = open_db().ok()?;
        return head_first_member(&conn, row.group_id as i64);
    }
    None
}

// ---------- op_props_flags_sync ----------
/// Заполняет отметки меток окна «Свойства операции» по данным БД.
fn op_props_flags_sync(ui: &MainWindow, conn: &Connection, id: i64) {
    let count = ui.get_flag_items().row_count();
    let mut selected = HashSet::new();
    if id > 0
        && let Ok(mut stmt) = conn.prepare("SELECT flag_id FROM operation_flags WHERE operation_id = ?1")
            && let Ok(iter) = stmt.query_map(params![id], |r| r.get::<_, i64>(0)) {
                for x in iter.flatten() {
                    selected.insert(x);
                }
            }
    let mut checked = vec![false; count];
    for (i, slot) in checked.iter_mut().enumerate() {
        if let Some(item) = ui.get_flag_items().row_data(i) {
            *slot = selected.contains(&(item.id as i64));
        }
    }
    ui.set_op_props_flags_checked(ListModel::from(checked));
}

// ---------- open_op_props ----------
/// Открывает свойства выбранной операции; only_period — сразу вкладка «Периодичность».
pub fn open_op_props(ui: &MainWindow, only_period: bool) {
    let Some(id) = selected_op_id(ui) else {
        info_dialog(ui, "Операция", "Сначала выберите операцию в таблице.");
        return;
    };
    let conn = open_db().unwrap();
    let info = conn
        .query_row(
            "SELECT o.date, COALESCE(c.name,''), COALESCE(ad.name,''), COALESCE(d.name,'') \
             FROM operations o \
             LEFT JOIN categories c ON c.id = o.category_id \
             LEFT JOIN addresses ad ON ad.id = o.address_id \
             LEFT JOIN destinations d ON d.id = o.destination_id WHERE o.id = ?1",
            params![id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?)),
        )
        .unwrap_or_default();
    ui.set_op_props_info_date(to_ss(&info.0));
    ui.set_op_props_info_category(to_ss(&info.1));
    ui.set_op_props_info_address(to_ss(&info.2));
    ui.set_op_props_info_destination(to_ss(&info.3));

    let (per, inter, seqf, seqe) = conn
        .query_row(
            "SELECT periodicity, interval, seq_flag_id, seq_end FROM operations WHERE id = ?1",
            params![id],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?, r.get::<_, i64>(3)?)),
        )
        .unwrap_or_default();

    let flag_items: Vec<ComboItem> = ui.get_flags().iter().collect();
    let seq_idx = flag_items
        .iter()
        .position(|f| f.id as i64 == seqf)
        .map(|i| i as i32)
        .unwrap_or(-1);

    ui.set_op_props_period_index(props_period_index(&per));
    ui.set_op_props_seq_index(seq_idx);
    ui.set_op_props_draft(OpPropsDraft {
        id: id as i32,
        periodic: !per.is_empty(),
        period_index: props_period_index(&per),
        interval: to_ss(&inter.to_string()),
        mark_seq: seqf > 0,
        seq_flag_id: seqf as i32,
        seq_end: seqe != 0,
    });
    op_props_flags_sync(ui, &conn, id);
    ui.set_op_props_only_tab(if only_period { 1 } else { -1 });
    ui.set_op_props_active_tab(if only_period { 1 } else { 0 });
    ui.set_op_props_visible(true);
}

// ---------- op_props_tab_selected ----------
/// Переключает активную вкладку окна свойств.
pub fn op_props_tab_selected(ui: &MainWindow, idx: i32) {
    ui.set_op_props_active_tab(idx);
}

// ---------- op_props_flag_toggled ----------
/// Обновляет отметку метки в окне свойств.
pub fn op_props_flag_toggled(ui: &MainWindow, idx: i32, val: bool) {
    let mut v: Vec<bool> = ui.get_op_props_flags_checked().iter().collect();
    if idx >= 0 && (idx as usize) < v.len() {
        v[idx as usize] = val;
        ui.set_op_props_flags_checked(ListModel::from(v));
    }
}

// ---------- op_props_select_all ----------
/// Отмечает все метки в окне свойств.
pub fn op_props_select_all(ui: &MainWindow) {
    let count = ui.get_flag_items().row_count();
    ui.set_op_props_flags_checked(ListModel::from(vec![true; count]));
}

// ---------- op_props_clear_all ----------
/// Снимает все отметки меток в окне свойств.
pub fn op_props_clear_all(ui: &MainWindow) {
    let count = ui.get_flag_items().row_count();
    ui.set_op_props_flags_checked(ListModel::from(vec![false; count]));
}

// ---------- op_props_settings ----------
/// Открывает настройки (вкладка «Метки») из окна свойств.
pub fn op_props_settings(ui: &MainWindow) {
    crate::menus::open_settings_only(ui, 7);
}

// ---------- op_props_cancel ----------
/// Закрывает окно свойств без сохранения.
pub fn op_props_cancel(ui: &MainWindow) {
    ui.set_op_props_visible(false);
}

// ---------- op_props_save ----------
/// Сохраняет свойства операции: периодичность, метки, признак последовательности.
pub fn op_props_save(ui: &MainWindow) {
    let d = ui.get_op_props_draft();
    if d.id <= 0 {
        return;
    }
    let id = d.id as i64;
    let conn = open_db().unwrap();
    let keys: Vec<i64> = ui
        .get_op_props_flags_checked()
        .iter()
        .enumerate()
        .filter_map(|(i, v)| {
            if v {
                ui.get_flag_items().row_data(i).map(|x| x.id as i64)
            } else {
                None
            }
        })
        .collect();
    let (periodicity, interval) = if d.periodic {
        (
            props_period_from_index(ui.get_op_props_period_index()).to_string(),
            d.interval.trim().parse::<i64>().unwrap_or(1),
        )
    } else {
        (String::new(), 0)
    };
    let seq_flag: i64 = if d.periodic && d.mark_seq { d.seq_flag_id as i64 } else { 0 };
    let seq_end: i64 = if d.periodic && d.seq_end { 1 } else { 0 };
    if let Ok(tx) = conn.unchecked_transaction() {
        let _ = tx.execute_logged("DELETE FROM operation_flags WHERE operation_id = ?1", params![id]);
        for k in keys {
            let _ = tx.execute_logged(
                "INSERT INTO operation_flags (operation_id, flag_id) VALUES (?1,?2)",
                params![id, k],
            );
        }
        let _ = tx.execute_logged(
            "UPDATE operations SET periodicity = ?1, interval = ?2, seq_flag_id = ?3, seq_end = ?4 WHERE id = ?5",
            params![periodicity, interval, seq_flag, seq_end, id],
        );
        let _ = tx.commit();
    }
    ui.set_op_props_visible(false);
    refresh_ops(ui);
}

// ---------- is_debt_category ----------
/// Системная категория долга/ссуды (детализация таких операций запрещена).
fn is_debt_category(name: &str) -> bool {
    matches!(
        name,
        "Долг" | "Ссуда" | "Возврат долга" | "Возврат ссуды"
            | "Начисление % (расход)" | "Начисление % (доход)"
    )
}

// ---------- detail_op ----------
/// Детализирует операцию: делит сумму пополам и создаёт вторую операцию группы.
pub fn detail_op(ui: &MainWindow) {
    let Some(id) = selected_op_id(ui) else {
        info_dialog(ui, "Операция", "Сначала выберите операцию в таблице.");
        return;
    };
    let conn = open_db().unwrap();
    let cat_name: String = conn
        .query_row(
            "SELECT COALESCE(c.name, '') FROM operations o LEFT JOIN categories c ON c.id = o.category_id WHERE o.id = ?1",
            params![id],
            |r| r.get(0),
        )
        .unwrap_or_default();
    if is_debt_category(&cat_name) {
        info_dialog(ui, "Операция", "Детализация долгов и ссуд недоступна.");
        return;
    }
    let g: i64 = conn
        .query_row("SELECT group_id FROM operations WHERE id = ?1", params![id], |r| r.get(0))
        .unwrap_or(0);
    if g != 0 {
        info_dialog(ui, "Операция", "Операция уже детализирована.");
        return;
    }
    let new_g: i64 = conn
        .query_row("SELECT COALESCE(MAX(group_id),0)+1 FROM operations", [], |r| r.get(0))
        .unwrap_or(1);
    let row = conn.query_row(
        "SELECT date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income, is_confirmed, periodicity, interval \
         FROM operations WHERE id = ?1",
        params![id],
        |r| Ok((
            r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?, r.get::<_, i64>(3)?,
            r.get::<_, i64>(4)?, r.get::<_, String>(5)?, r.get::<_, String>(6)?, r.get::<_, f64>(7)?,
            r.get::<_, i64>(8)?, r.get::<_, i64>(9)?, r.get::<_, i64>(10)?, r.get::<_, String>(11)?,
            r.get::<_, i64>(12)?,
        )),
    );
    let Ok((date, acc, cat, dest, addr, contents, notes, sum, cur, inc, conf, per, inter)) = row else {
        return;
    };
    let half = sum / 2.0;
    let rest = sum - half;
    if let Ok(tx) = conn.unchecked_transaction() {
        let _ = tx.execute_logged("UPDATE operations SET group_id = ?1, sum = ?2 WHERE id = ?3", params![new_g, half, id]);
        let _ = tx.execute(
            "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income, is_confirmed, periodicity, interval, group_id, op_type) \
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,0)",
            params![date, acc, cat, dest, addr, contents, notes, rest, cur, inc, conf, per, inter, new_g],
        );
        let new_id = tx.last_insert_rowid();
        let _ = tx.execute_logged(
            "INSERT INTO operation_flags (operation_id, flag_id) SELECT ?1, flag_id FROM operation_flags WHERE operation_id = ?2",
            params![new_id, id],
        );
        let _ = tx.commit();
    }
    set_group_expanded(new_g);
    refresh_ops(ui);
}

// ---------- undetail_op ----------
/// Отменяет детализацию: сворачивает сумму группы в первую операцию, лишние удаляет.
pub fn undetail_op(ui: &MainWindow) {
    let Some(id) = selected_op_id(ui) else {
        info_dialog(ui, "Операция", "Сначала выберите операцию в таблице.");
        return;
    };
    let conn = open_db().unwrap();
    let g: i64 = conn
        .query_row("SELECT group_id FROM operations WHERE id = ?1", params![id], |r| r.get(0))
        .unwrap_or(0);
    if g == 0 {
        info_dialog(ui, "Операция", "Операция не детализирована.");
        return;
    }
    let debt_rows: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM operations o LEFT JOIN categories c ON c.id = o.category_id \
             WHERE o.group_id = ?1 AND c.name IN ('Долг', 'Ссуда', 'Возврат долга', 'Возврат ссуды', \
             'Начисление % (расход)', 'Начисление % (доход)')",
            params![g],
            |r| r.get(0),
        )
        .unwrap_or(0);
    if debt_rows > 0 {
        info_dialog(ui, "Операция", "Удаление детализации долгов и ссуд недоступно.");
        return;
    }
    let rows: Vec<(i64, f64)> = conn
        .prepare("SELECT id, sum FROM operations WHERE group_id = ?1 ORDER BY id")
        .unwrap()
        .query_map(params![g], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap_or_default();
    let Some((head, _)) = rows.first().copied() else {
        return;
    };
    let total: f64 = rows.iter().map(|(_, s)| *s).sum();
    if let Ok(tx) = conn.unchecked_transaction() {
        let _ = tx.execute_logged(
            "UPDATE operations SET sum = ?1, group_id = 0 WHERE id = ?2",
            params![total, head],
        );
        let _ = tx.execute_logged(
            "DELETE FROM operations WHERE group_id = ?1 AND id != ?2",
            params![g, head],
        );
        let _ = tx.commit();
    }
    remove_group_expanded(g);
    refresh_ops(ui);
}

// ---------- focus_edit_new ----------
// Делает только что созданную операцию активной и переводит строку в режим
// инлайн-редактирования указанной колонки.
fn focus_edit_new(ui: &MainWindow, new_id: i64, col: i32) {
    if let Some(target) = select_op_by_id(ui, new_id) {
        ui.set_op_edit_row(target);
        ui.set_op_edit_col(col);
    }
}

// ---------- select_op_by_id ----------
/// Делает строку с указанным id активной. Возвращает её индекс или None.
fn select_op_by_id(ui: &MainWindow, id: i64) -> Option<i32> {
    if id <= 0 {
        return None;
    }
    let target = ui.get_ops().iter().position(|r| r.id as i64 == id)?;
    ui.set_op_selected_row(target as i32);
    crate::tabs::select_row(ui, target as i32);
    Some(target as i32)
}

// ---------- OpDetailRow ----------
/// Данные головной операции, нужные для добавления детали/возврата.
type OpDetailRow = (i64, i64, String, i64, i64, i64, i64, i64);

// ---------- find_detail_row ----------
/// Ищет строку по `group_id = key`, а при отсутствии — по `id = key`.
fn find_detail_row(conn: &Connection, key: i64) -> rusqlite::Result<OpDetailRow> {
    const SELECT: &str = "SELECT id, group_id, date, account_id, currency_id, is_confirmed, category_id, debt_id FROM operations";
    let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<OpDetailRow> {
        Ok((
            r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?,
            r.get(5)?, r.get(6)?, r.get(7)?,
        ))
    };
    conn.query_row(&format!("{SELECT} WHERE group_id = ?1 ORDER BY id LIMIT 1"), params![key], map_row)
        .or_else(|_| conn.query_row(&format!("{SELECT} WHERE id = ?1"), params![key], map_row))
}

// ---------- insert_detail_child ----------
/// Создаёт операцию-деталь (сумма 0) в группе головной строки.
/// Для «Долга»/«Ссуды» категория меняется на «Возврат долга»/«Возврат
/// ссуды», знак — на противоположный; возврат привязывается к `debt_id`.
/// Если `force_today`, дата — сегодня (для возвратов), иначе — дата головы.
/// Возвращает ключ группы, id новой операции и имя возврата (если было), либо None.
fn insert_detail_child(conn: &Connection, row: OpDetailRow, force_today: bool) -> Option<(i64, i64, Option<String>)> {
    let (op_id, op_group, date, acc, cur, conf, cat, debt_id) = row;
    let cat_name: String = conn
        .query_row("SELECT name FROM categories WHERE id = ?1", params![cat], |r| r.get(0))
        .unwrap_or_default();
    let ret_name = match cat_name.as_str() {
        "Долг" => Some("Возврат долга"),
        "Ссуда" => Some("Возврат ссуды"),
        _ => None,
    };
    let date = if force_today { today_rus() } else { date };
    let find_return = |conn: &Connection, name: &str| -> Option<(i64, bool)> {
        conn.query_row("SELECT id, direction FROM categories WHERE name = ?1 LIMIT 1", params![name], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)? == 0))
        }).ok()
    };
    let (child_cat, child_income) = match ret_name {
        Some(name) => match find_return(conn, name) {
            Some(v) => v,
            None => {
                crate::debts::ensure_categories(conn);
                find_return(conn, name).unwrap_or((cat, false))
            }
        },
        None => (cat, false),
    };
    // Долг/ссуда без группы: заводим группу с ключом = id головной строки и
    // переносим в неё все операции этого долга, чтобы возвраты были видны под ним.
    let g = if op_group > 0 {
        op_group
    } else if ret_name.is_some() {
        let _ = conn.execute_logged("UPDATE operations SET group_id = ?1 WHERE id = ?1", params![op_id]);
        if debt_id > 0 {
            let _ = conn.execute_logged(
                "UPDATE operations SET group_id = ?1 WHERE debt_id = ?2",
                params![op_id, debt_id],
            );
        }
        op_id
    } else {
        0
    };
    if g <= 0 {
        return None;
    }
    let debt_role = if debt_id > 0 && ret_name.is_some() { 1 } else { 0 };
    let mut new_id = 0;
    if let Ok(tx) = conn.unchecked_transaction() {
        let _ = tx.execute_logged(
            "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income, is_confirmed, periodicity, interval, group_id, debt_id, debt_role, op_type) \
             VALUES (?1,?2,?3,0,0,'','',0,?4,?7,?5,'',0,?6,?8,?9,0)",
            params![date, acc, child_cat, cur, conf, g, child_income, debt_id, debt_role],
        );
        new_id = tx.last_insert_rowid();
        let _ = tx.commit();
    }
    if new_id <= 0 {
        return None;
    }
    Some((g, new_id, ret_name.map(|s| s.to_string())))
}

// ---------- detail_add_op ----------
// Кнопка «+» в строке детализации: создаёт новую операцию-деталь (сумма 0) в группе.
/// Создаёт операцию-деталь в группе и открывает её для инлайн-редактирования.
pub fn detail_add_op(ui: &MainWindow, group_id: i32) {
    if group_id <= 0 {
        return;
    }
    let conn = open_db().unwrap();
    let Ok(row) = find_detail_row(&conn, group_id as i64) else {
        info_dialog(ui, "Детализация", "Не удалось найти операции детализации.");
        return;
    };
    let Some((g, _new_id, _ret_name)) = insert_detail_child(&conn, row, false) else {
        return;
    };
    // раскрываем группу, чтобы добавленный возврат был виден
    set_group_expanded(g);
    refresh_ops(ui);
}

// ---------- debt_return_add ----------
// Кнопка «+» в ячейке категории «Долг»/«Ссуда»: создаёт возврат под долгом.
/// Добавляет операцию «Возврат долга»/«Возврат ссуды» к строке долга op_id.
pub fn debt_return_add(ui: &MainWindow, op_id: i32) {
    if op_id <= 0 {
        return;
    }
    let conn = open_db().unwrap();
    let Ok(row) = conn.query_row(
        "SELECT id, group_id, date, account_id, currency_id, is_confirmed, category_id, debt_id FROM operations WHERE id = ?1",
        params![op_id as i64],
        |r| Ok((
            r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?,
            r.get(5)?, r.get(6)?, r.get(7)?,
        )),
    ) else {
        return;
    };
    let Some((g, new_id, ret_name)) = insert_detail_child(&conn, row, true) else {
        return;
    };
    set_group_expanded(g);
    refresh_ops(ui);
    // Возврат долга — расход, возврат ссуды — приход;
    // сразу переводим фокус на соответствующую ячейку
    let col = match ret_name.as_deref() {
        Some("Возврат долга") => 5,
        Some("Возврат ссуды") => 6,
        _ => 5,
    };
    focus_edit_new(ui, new_id, col);
}

// ---------- add_op_inline ----------
// Пункт «Операции → Добавить»: создаёт операцию в таблице и открывает её для
// инлайн-редактирования (без диалога).
/// Создаёт операцию в текущем счёте, ставит на край таблицы по направлению
/// сортировки и открывает на правку.
pub fn add_op_inline(ui: &MainWindow) {
    let conn = open_db().unwrap();
    let d = ui.get_filter_draft();
    let mut account_id = d.account_id as i64;
    if account_id <= 0 {
        account_id = conn
            .query_row("SELECT id FROM accounts ORDER BY id LIMIT 1", [], |r| r.get::<_, i64>(0))
            .unwrap_or(0);
    }
    if account_id <= 0 {
        info_dialog(ui, "Операция", "Для добавления операции нужен хотя бы один счёт.");
        return;
    }
    let new_id = create_blank_op(&conn, account_id);
    if new_id > 0 {
        // на закладках «Долги»/«Ссуды» новая операция сразу получает
        // системную категорию и нужный знак: долг — приход, ссуда — расход
        if let Some(kind) = crate::tabs::active_debt_kind(ui) {
            let name = if kind == 1 { "Ссуда" } else { "Долг" };
            if let Ok(cat) = conn.query_row(
                "SELECT id FROM categories WHERE name = ?1 LIMIT 1",
                params![name],
                |r| r.get::<_, i64>(0),
            ) {
                let _ = conn.execute_logged(
                    "UPDATE operations SET category_id = ?1, is_income = ?2 WHERE id = ?3",
                    params![cat, kind == 0, new_id],
                );
            }
        }
        PIN_BOTTOM_ID.store(new_id, Ordering::Relaxed);
    }
    refresh_ops(ui);
    focus_edit_new(ui, new_id, 2);
}

// ---------- blank_category_id ----------
/// Служебная пустая категория: у операции обязателен внешний ключ на
/// категорию, а в таблице новая строка должна выглядеть пустой.
fn blank_category_id(conn: &Connection) -> i64 {
    if let Ok(id) = conn.query_row("SELECT id FROM categories WHERE name = '' LIMIT 1", [], |r| r.get::<_, i64>(0)) {
        return id;
    }
    let _ = conn.execute_logged(
        "INSERT INTO categories (name, parent_id, direction) VALUES ('', 0, 0)",
        [],
    );
    conn.last_insert_rowid()
}

// ---------- create_blank_op ----------
/// Добавляет пустую операцию на счёт (дата — сегодня, остальное пусто).
/// Возвращает id новой строки или 0, если вставить не удалось.
pub fn create_blank_op(conn: &Connection, account_id: i64) -> i64 {
    let category_id = blank_category_id(conn);
    if category_id <= 0 {
        return 0;
    }
    let currency_id = conn
        .query_row("SELECT currency_id FROM accounts WHERE id = ?1", params![account_id], |r| r.get::<_, i64>(0))
        .unwrap_or_else(|_| national_currency_id(conn));
    let Ok(tx) = conn.unchecked_transaction() else { return 0 };
    let _ = tx.execute_logged(
        "INSERT INTO operations (date, account_id, category_id, destination_id, address_id, contents, notes, sum, currency_id, is_income, is_confirmed, periodicity, interval, group_id, op_type) \
         VALUES (?1,?2,?3,0,0,'','',0,?4,0,1,'',0,0,0)",
        params![today_rus(), account_id, category_id, currency_id],
    );
    let id = tx.last_insert_rowid();
    let _ = tx.commit();
    id
}

// ---------- cancel_op_periodicity ----------
/// Снимает у выбранной операции периодичность и признак последовательности.
pub fn cancel_op_periodicity(ui: &MainWindow) {
    let Some(id) = selected_op_id(ui) else {
        info_dialog(ui, "Операция", "Сначала выберите операцию в таблице.");
        return;
    };
    let conn = open_db().unwrap();
    let per: String = conn
        .query_row("SELECT periodicity FROM operations WHERE id = ?1", params![id], |r| r.get(0))
        .unwrap_or_default();
    if per.is_empty() {
        info_dialog(ui, "Операция", "Операция не является периодической.");
        return;
    }
    let _ = conn.execute_logged(
        "UPDATE operations SET periodicity = '', interval = 0, seq_flag_id = 0, seq_end = 0 WHERE id = ?1",
        params![id],
    );
    refresh_ops(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;
    use crate::db::init_db;

    fn transfer_db() -> (Connection, i64, i64) {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        init_db(&conn).unwrap();
        let a: i64 = conn.query_row("SELECT id FROM accounts LIMIT 1", [], |r| r.get(0)).unwrap();
        let cur2: i64 = conn
            .query_row("SELECT id FROM currencies WHERE is_national = 0 ORDER BY id LIMIT 1", [], |r| r.get(0))
            .unwrap();
        conn.execute(
            "INSERT INTO accounts (name, currency_id, open_date, open_sum) VALUES ('Доллары', ?1, '01.01.2026', 0)",
            params![cur2],
        )
        .unwrap();
        let b = conn.last_insert_rowid();
        (conn, a, b)
    }

    #[test]
    fn transfer_creates_pair_and_rate() {
        let (conn, a, b) = transfer_db();
        let (src, dst) = create_transfer_pair(
            &conn, "01.03.2026", a, b, 1000.0, 0.01, 0, 0, 0, "Перевод", "", &[], 0,
        )
        .unwrap();
        let src_row: (f64, i64, i64, i64) = conn
            .query_row("SELECT sum, is_income, pair_id, to_account_id FROM operations WHERE id = ?1", params![src], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
            })
            .unwrap();
        assert_eq!(src_row, (1000.0, 0, dst, b));
        let dst_row: (f64, i64, i64, i64) = conn
            .query_row("SELECT sum, is_income, pair_id, to_account_id FROM operations WHERE id = ?1", params![dst], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
            })
            .unwrap();
        assert_eq!(dst_row, (10.0, 1, src, a));
        // курс записан как рублей за доллар
        let (amount, nominal): (f64, i64) = conn
            .query_row("SELECT amount, nominal FROM rates WHERE currency_id = 2 AND date = '01.03.2026'", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();
        assert_eq!(nominal, 1);
        assert!((amount - 100.0).abs() < 0.001);
    }

    #[test]
    fn account_transfer_marks_pair_with_income_category() {
        let (conn, a, b) = transfer_db();
        let cat: i64 = conn
            .query_row("SELECT id FROM categories WHERE name = 'Перевод со счета'", [], |r| r.get(0))
            .unwrap();
        let (src, dst) = create_transfer_pair(
            &conn, "01.03.2026", a, b, 100.0, 1.0, cat, 0, 0, "", "", &[], 0,
        )
        .unwrap();
        let name_for = |id: i64| -> String {
            conn.query_row(
                "SELECT c.name FROM operations o JOIN categories c ON c.id = o.category_id WHERE o.id = ?1",
                params![id],
                |r| r.get(0),
            )
            .unwrap()
        };
        assert_eq!(name_for(src), "Перевод со счета");
        assert_eq!(name_for(dst), "Приход со счета");
        let to_src: i64 = conn.query_row("SELECT to_account_id FROM operations WHERE id = ?1", params![src], |r| r.get(0)).unwrap();
        let to_dst: i64 = conn.query_row("SELECT to_account_id FROM operations WHERE id = ?1", params![dst], |r| r.get(0)).unwrap();
        assert_eq!((to_src, to_dst), (b, a));
    }

    #[test]
    fn same_currency_transfer_keeps_sum_and_writes_no_rate() {
        let (conn, a, b) = transfer_db();
        let cur: i64 = conn.query_row("SELECT currency_id FROM accounts WHERE id = ?1", params![a], |r| r.get(0)).unwrap();
        conn.execute("UPDATE accounts SET currency_id = ?1 WHERE id = ?2", params![cur, b]).unwrap();
        let (_src, dst) = create_transfer_pair(
            &conn, "01.03.2026", a, b, 500.0, 1.0, 0, 0, 0, "", "", &[], 0,
        )
        .unwrap();
        let sum: f64 = conn.query_row("SELECT sum FROM operations WHERE id = ?1", params![dst], |r| r.get(0)).unwrap();
        assert_eq!(sum, 500.0);
        let rates: i64 = conn.query_row("SELECT COUNT(*) FROM rates WHERE date = '01.03.2026'", [], |r| r.get(0)).unwrap();
        assert_eq!(rates, 0);
    }

    #[test]
    fn transfer_rejects_same_account() {
        let (conn, a, _b) = transfer_db();
        let err = create_transfer_pair(
            &conn, "01.03.2026", a, a, 100.0, 1.0, 0, 0, 0, "", "", &[], 0,
        )
        .unwrap_err();
        assert!(err.contains("совпадают"));
    }

    #[test]
    fn transfer_edit_replaces_old_pair() {
        let (conn, a, b) = transfer_db();
        let (src, dst) = create_transfer_pair(
            &conn, "01.03.2026", a, b, 100.0, 0.01, 0, 0, 0, "", "", &[], 0,
        )
        .unwrap();
        let (new_src, new_dst) = create_transfer_pair(
            &conn, "02.03.2026", a, b, 200.0, 0.02, 0, 0, 0, "", "", &[], src,
        )
        .unwrap();
        let old: i64 = conn
            .query_row("SELECT COUNT(*) FROM operations WHERE id IN (?1, ?2)", params![src, dst], |r| r.get(0))
            .unwrap();
        assert_eq!(old, 0);
        let count: i64 = conn.query_row("SELECT COUNT(*) FROM operations", [], |r| r.get(0)).unwrap();
        assert_eq!(count, 2);
        assert_ne!(new_src, new_dst);
    }

}

