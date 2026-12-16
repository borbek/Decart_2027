//! Команды интерфейса. Файл создан генератором tools/gen-state.mjs
//! из обработчиков src/ui_bindings/*.rs (203 сигналов).
//!
//! Каждая команда повторяет прежний обработчик Slint один к одному и
//! возвращает только изменившиеся свойства окна — фронтенд накладывает их на
//! своё состояние. Модули повторяют разбиение прежнего слоя привязок.

#![allow(unused_variables, unused_imports)]

use serde_json::Value;

use crate::compat::*;
use crate::state_types::*;

/// Команды модуля `common.rs`.
pub mod cmd_common {
    #![allow(unused_variables, unused_imports)]
    use super::*;
    use slint::ComponentHandle;
    use crate::MainWindow;
    use crate::menus::{ handle_menu_action, handle_toolbar_action, info_dialog };
    use crate::tips;

        /// Сигнал интерфейса `tips next`.
        #[tauri::command]
        pub fn on_tips_next(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    tips::tips_next(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `tips prev`.
        #[tauri::command]
        pub fn on_tips_prev(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    tips::tips_prev(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `tips close`.
        #[tauri::command]
        pub fn on_tips_close(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    tips::tips_close(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings help`.
        #[tauri::command]
        pub fn on_settings_help(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    info_dialog(
                                &ui_,
                                "Справка",
                                "Встроенная справка «Декарта 98» ещё не перенесена.\nМатериал для неё — файл DecartRU.hlp и советы дня (decart.tip).",
                            );
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `toolbar action`.
        #[tauri::command]
        pub fn on_toolbar_action(state: tauri::State<'_, crate::AppState>, id: SharedString) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    handle_toolbar_action(&ui_, id.to_string());
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `menu action`.
        #[tauri::command]
        pub fn on_menu_action(state: tauri::State<'_, crate::AppState>, menu: SharedString, action: SharedString) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    handle_menu_action(&ui_, menu.to_string(), action.to_string());
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `message close`.
        #[tauri::command]
        pub fn on_message_close(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_message_visible(false);
                })();
            }
            Ok(ui_.take_patches())
        }
}

/// Команды модуля `declaration.rs`.
pub mod cmd_declaration {
    #![allow(unused_variables, unused_imports)]
    use super::*;
    use slint::ComponentHandle;
    use crate::MainWindow;
    use crate::declaration::{ declaration_fill_income, declaration_save, declaration_save_xml };

        /// Сигнал интерфейса `declaration save`.
        #[tauri::command]
        pub fn on_declaration_save(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    declaration_save(&ui_);
                            ui_.set_declaration_dialog_visible(false);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `declaration fill income`.
        #[tauri::command]
        pub fn on_declaration_fill_income(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    declaration_fill_income(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `declaration save xml`.
        #[tauri::command]
        pub fn on_declaration_save_xml(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    declaration_save_xml(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `declaration cancel`.
        #[tauri::command]
        pub fn on_declaration_cancel(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_declaration_dialog_visible(false);
                })();
            }
            Ok(ui_.take_patches())
        }
}

/// Команды модуля `ops.rs`.
pub mod cmd_ops {
    #![allow(unused_variables, unused_imports)]
    use super::*;
    use slint::ComponentHandle;
    use crate::{ FilterDraft, MainWindow };
    use crate::calc::{ calc_accept, calc_key };
    use crate::calendars::{ cal_day_filter, cal_day_op, cal_next_filter, cal_next_op, cal_period_filter, cal_period_op, cal_prev_filter, cal_prev_op, change_close_table_popup, open_table_calc, open_table_calendar, period_changed, tcal_day, tcal_next, tcal_period, tcal_prev, tcalc_accept, tcalc_key };
    use crate::cells::{ cell_commit, sort_by_column };
    use crate::db::open_db;
    use crate::ops::{ delete_op, detail_add_op, op_flag_toggled, op_props_cancel, op_props_clear_all, op_props_flag_toggled, op_props_save, op_props_select_all, op_props_settings, op_props_tab_selected, op_table_flag_save, op_table_flag_toggled, open_op_dialog, open_table_flags, refresh_after_change, save_op };
    use crate::tabs::{ select_row, toggle_expand, toggle_row };

        /// Сигнал интерфейса `add op`.
        #[tauri::command]
        pub fn on_add_op(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    open_op_dialog(&ui_, "new");
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `edit op`.
        #[tauri::command]
        pub fn on_edit_op(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    open_op_dialog(&ui_, "edit");
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `delete op`.
        #[tauri::command]
        pub fn on_delete_op(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    delete_op(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `transfer op`.
        #[tauri::command]
        pub fn on_transfer_op(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    open_op_dialog(&ui_, "transfer");
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `filter dialog open`.
        #[tauri::command]
        pub fn on_filter_dialog_open(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_filter_dialog_visible(true);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `header clicked`.
        #[tauri::command]
        pub fn on_header_clicked(state: tauri::State<'_, crate::AppState>, col: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    sort_by_column(&ui_, col);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `row selected`.
        #[tauri::command]
        pub fn on_row_selected(state: tauri::State<'_, crate::AppState>, idx: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_op_selected_row(idx);
                            select_row(&ui_, idx);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `row toggled`.
        #[tauri::command]
        pub fn on_row_toggled(state: tauri::State<'_, crate::AppState>, idx: i32, checked: bool) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    toggle_row(&ui_, idx, checked);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `cell clicked`.
        #[tauri::command]
        pub fn on_cell_clicked(state: tauri::State<'_, crate::AppState>, row: i32, col: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_op_edit_row(row);
                            ui_.set_op_edit_col(col);
                            if col == 8 {
                                let conn = open_db().unwrap();
                                open_table_flags(&ui_, &conn, row);
                            }
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `tcal open`.
        #[tauri::command]
        pub fn on_tcal_open(state: tauri::State<'_, crate::AppState>, row: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    open_table_calendar(&ui_, row);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `tcalc open`.
        #[tauri::command]
        pub fn on_tcalc_open(state: tauri::State<'_, crate::AppState>, row: i32, col: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    open_table_calc(&ui_, row, col);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `cell committed`.
        #[tauri::command]
        pub fn on_cell_committed(state: tauri::State<'_, crate::AppState>, row: i32, col: i32, val: SharedString) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    cell_commit(&ui_, row, col, val.to_string());
                            ui_.set_op_edit_row(-1);
                            ui_.set_op_edit_col(-1);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `row expand`.
        #[tauri::command]
        pub fn on_row_expand(state: tauri::State<'_, crate::AppState>, idx: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    toggle_expand(&ui_, idx);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `detail add`.
        #[tauri::command]
        pub fn on_detail_add(state: tauri::State<'_, crate::AppState>, g: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    detail_add_op(&ui_, g);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `tcal day`.
        #[tauri::command]
        pub fn on_tcal_day(state: tauri::State<'_, crate::AppState>, idx: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    tcal_day(&ui_, idx);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `tcal prev`.
        #[tauri::command]
        pub fn on_tcal_prev(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    tcal_prev(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `tcal next`.
        #[tauri::command]
        pub fn on_tcal_next(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    tcal_next(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `tcal period`.
        #[tauri::command]
        pub fn on_tcal_period(state: tauri::State<'_, crate::AppState>, y: i32, m: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    tcal_period(&ui_, y, m);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `tcal close`.
        #[tauri::command]
        pub fn on_tcal_close(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    change_close_table_popup(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `tcalc key`.
        #[tauri::command]
        pub fn on_tcalc_key(state: tauri::State<'_, crate::AppState>, k: SharedString) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    tcalc_key(&ui_, k.to_string());
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `tcalc accept`.
        #[tauri::command]
        pub fn on_tcalc_accept(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    tcalc_accept(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `tcalc close`.
        #[tauri::command]
        pub fn on_tcalc_close(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    change_close_table_popup(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `op save`.
        #[tauri::command]
        pub fn on_op_save(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    save_op(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `op cancel`.
        #[tauri::command]
        pub fn on_op_cancel(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_op_dialog_visible(false);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `op flag toggled`.
        #[tauri::command]
        pub fn on_op_flag_toggled(state: tauri::State<'_, crate::AppState>, idx: i32, val: bool) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    op_flag_toggled(&ui_, idx, val);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `op table flag toggled`.
        #[tauri::command]
        pub fn on_op_table_flag_toggled(state: tauri::State<'_, crate::AppState>, idx: i32, val: bool) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    op_table_flag_toggled(&ui_, idx, val);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `op table flag save`.
        #[tauri::command]
        pub fn on_op_table_flag_save(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    let conn = open_db().unwrap();
                            op_table_flag_save(&ui_, &conn);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `op calc key`.
        #[tauri::command]
        pub fn on_op_calc_key(state: tauri::State<'_, crate::AppState>, key: SharedString) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    calc_key(&ui_, key.to_string());
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `op calc accept`.
        #[tauri::command]
        pub fn on_op_calc_accept(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    calc_accept(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `op period changed`.
        #[tauri::command]
        pub fn on_op_period_changed(state: tauri::State<'_, crate::AppState>, id: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    period_changed(&ui_, id);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `op cal day`.
        #[tauri::command]
        pub fn on_op_cal_day(state: tauri::State<'_, crate::AppState>, idx: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    cal_day_op(&ui_, idx);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `op cal prev`.
        #[tauri::command]
        pub fn on_op_cal_prev(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    cal_prev_op(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `op cal next`.
        #[tauri::command]
        pub fn on_op_cal_next(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    cal_next_op(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `op cal period`.
        #[tauri::command]
        pub fn on_op_cal_period(state: tauri::State<'_, crate::AppState>, y: i32, m: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    cal_period_op(&ui_, y, m);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `op props tab selected`.
        #[tauri::command]
        pub fn on_op_props_tab_selected(state: tauri::State<'_, crate::AppState>, i: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    op_props_tab_selected(&ui_, i);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `op props flag toggled`.
        #[tauri::command]
        pub fn on_op_props_flag_toggled(state: tauri::State<'_, crate::AppState>, i: i32, v: bool) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    op_props_flag_toggled(&ui_, i, v);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `op props select all`.
        #[tauri::command]
        pub fn on_op_props_select_all(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    op_props_select_all(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `op props clear all`.
        #[tauri::command]
        pub fn on_op_props_clear_all(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    op_props_clear_all(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `op props settings`.
        #[tauri::command]
        pub fn on_op_props_settings(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    op_props_settings(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `op props save`.
        #[tauri::command]
        pub fn on_op_props_save(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    op_props_save(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `op props cancel`.
        #[tauri::command]
        pub fn on_op_props_cancel(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    op_props_cancel(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `filter save`.
        #[tauri::command]
        pub fn on_filter_save(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_filter_dialog_visible(false);
                            refresh_after_change(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `filter cancel`.
        #[tauri::command]
        pub fn on_filter_cancel(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_filter_dialog_visible(false);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `filter reset`.
        #[tauri::command]
        pub fn on_filter_reset(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_filter_draft(FilterDraft::default());
                            ui_.set_filter_dialog_visible(false);
                            ui_.set_filter_dialog_visible(true);
                            refresh_after_change(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `filter cal day`.
        #[tauri::command]
        pub fn on_filter_cal_day(state: tauri::State<'_, crate::AppState>, t: i32, idx: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    cal_day_filter(&ui_, t, idx);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `filter cal prev`.
        #[tauri::command]
        pub fn on_filter_cal_prev(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    cal_prev_filter(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `filter cal next`.
        #[tauri::command]
        pub fn on_filter_cal_next(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    cal_next_filter(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `filter cal period`.
        #[tauri::command]
        pub fn on_filter_cal_period(state: tauri::State<'_, crate::AppState>, y: i32, m: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    cal_period_filter(&ui_, y, m);
                })();
            }
            Ok(ui_.take_patches())
        }
}

/// Команды модуля `refs.rs`.
pub mod cmd_refs {
    #![allow(unused_variables, unused_imports)]
    use super::*;
    use slint::ComponentHandle;
    use crate::MainWindow;
    use crate::menus::open_settings_only;
    use crate::refs::{ bookmark_action, bookmark_save, bookmark_select, cur_action, cur_select, rate_action, ref_action, ref_save, ref_select };
    use crate::settings::{ settings_acc_add, settings_bm_add };

        /// Сигнал интерфейса `ref select`.
        #[tauri::command]
        pub fn on_ref_select(state: tauri::State<'_, crate::AppState>, idx: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ref_select(&ui_, idx);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `ref action`.
        #[tauri::command]
        pub fn on_ref_action(state: tauri::State<'_, crate::AppState>, a: SharedString) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ref_action(&ui_, a.to_string());
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `ref save`.
        #[tauri::command]
        pub fn on_ref_save(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ref_save(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `ref cancel`.
        #[tauri::command]
        pub fn on_ref_cancel(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_ref_dialog_visible(false);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `cur select`.
        #[tauri::command]
        pub fn on_cur_select(state: tauri::State<'_, crate::AppState>, idx: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    cur_select(&ui_, idx);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `cur action`.
        #[tauri::command]
        pub fn on_cur_action(state: tauri::State<'_, crate::AppState>, a: SharedString) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    cur_action(&ui_, a.to_string());
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `rate action`.
        #[tauri::command]
        pub fn on_rate_action(state: tauri::State<'_, crate::AppState>, a: SharedString) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    rate_action(&ui_, a.to_string());
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `cur close`.
        #[tauri::command]
        pub fn on_cur_close(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_currency_dialog_visible(false);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `bookmark select`.
        #[tauri::command]
        pub fn on_bookmark_select(state: tauri::State<'_, crate::AppState>, idx: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    bookmark_select(&ui_, idx);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `bookmark action`.
        #[tauri::command]
        pub fn on_bookmark_action(state: tauri::State<'_, crate::AppState>, a: SharedString) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    bookmark_action(&ui_, a.to_string());
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `bookmark save`.
        #[tauri::command]
        pub fn on_bookmark_save(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    bookmark_save(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `bookmark close`.
        #[tauri::command]
        pub fn on_bookmark_close(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_bookmark_dialog_visible(false);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `bookmark add kind changed`.
        #[tauri::command]
        pub fn on_bookmark_add_kind_changed(state: tauri::State<'_, crate::AppState>, k: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_bookmark_add_kind(k);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `bookmark add ok`.
        #[tauri::command]
        pub fn on_bookmark_add_ok(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    let kind = ui_.get_bookmark_add_kind();
                            ui_.set_bookmark_add_visible(false);
                            if kind == 0 {
                                // новая закладка
                                open_settings_only(&ui_, 0);
                                settings_bm_add(&ui_);
                            } else {
                                // новый счёт
                                open_settings_only(&ui_, 2);
                                settings_acc_add(&ui_);
                            }
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `bookmark add cancel`.
        #[tauri::command]
        pub fn on_bookmark_add_cancel(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_bookmark_add_visible(false);
                })();
            }
            Ok(ui_.take_patches())
        }
}

/// Команды модуля `reports.rs`.
pub mod cmd_reports {
    #![allow(unused_variables, unused_imports)]
    use super::*;
    use slint::ComponentHandle;
    use crate::MainWindow;
    use crate::calendars::{ cal_day_report, cal_next_report, cal_period_report, cal_prev_report };
    use crate::reports::{ report_currency_enabled, report_export_csv, report_export_excel, report_export_html, report_export_word, report_filter_all, report_filter_check, report_filter_clear, report_filter_type, report_open, report_period_picked, report_print_pdf, report_save, report_template_action };

        /// Сигнал интерфейса `reports dialog open`.
        #[tauri::command]
        pub fn on_reports_dialog_open(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    report_open(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `report list type changed`.
        #[tauri::command]
        pub fn on_report_list_type_changed(state: tauri::State<'_, crate::AppState>, t: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    report_filter_type(&ui_, t);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `report filter check`.
        #[tauri::command]
        pub fn on_report_filter_check(state: tauri::State<'_, crate::AppState>, i: i32, c: bool) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    report_filter_check(&ui_, i, c);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `report filter all`.
        #[tauri::command]
        pub fn on_report_filter_all(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    report_filter_all(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `report filter clear`.
        #[tauri::command]
        pub fn on_report_filter_clear(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    report_filter_clear(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `report currency enabled`.
        #[tauri::command]
        pub fn on_report_currency_enabled(state: tauri::State<'_, crate::AppState>, on: bool) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    report_currency_enabled(&ui_, on);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `report save`.
        #[tauri::command]
        pub fn on_report_save(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    report_save(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `report cancel`.
        #[tauri::command]
        pub fn on_report_cancel(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_report_dialog_visible(false);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `report template action`.
        #[tauri::command]
        pub fn on_report_template_action(state: tauri::State<'_, crate::AppState>, a: SharedString) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    report_template_action(&ui_, a.to_string());
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `report period picked`.
        #[tauri::command]
        pub fn on_report_period_picked(state: tauri::State<'_, crate::AppState>, id: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    report_period_picked(&ui_, id);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `report cal day`.
        #[tauri::command]
        pub fn on_report_cal_day(state: tauri::State<'_, crate::AppState>, t: i32, idx: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    cal_day_report(&ui_, t, idx);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `report cal prev`.
        #[tauri::command]
        pub fn on_report_cal_prev(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    cal_prev_report(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `report cal next`.
        #[tauri::command]
        pub fn on_report_cal_next(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    cal_next_report(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `report cal period`.
        #[tauri::command]
        pub fn on_report_cal_period(state: tauri::State<'_, crate::AppState>, y: i32, m: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    cal_period_report(&ui_, y, m);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `report tab selected`.
        #[tauri::command]
        pub fn on_report_tab_selected(state: tauri::State<'_, crate::AppState>, tab: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_report_tab(tab);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `report export csv`.
        #[tauri::command]
        pub fn on_report_export_csv(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    report_export_csv(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `report export html`.
        #[tauri::command]
        pub fn on_report_export_html(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    report_export_html(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `report export word`.
        #[tauri::command]
        pub fn on_report_export_word(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    report_export_word(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `report export excel`.
        #[tauri::command]
        pub fn on_report_export_excel(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    report_export_excel(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `report print pdf`.
        #[tauri::command]
        pub fn on_report_print_pdf(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    report_print_pdf(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `report close`.
        #[tauri::command]
        pub fn on_report_close(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_report_viewer_visible(false);
                })();
            }
            Ok(ui_.take_patches())
        }
}

/// Команды модуля `settings.rs`.
pub mod cmd_settings {
    #![allow(unused_variables, unused_imports)]
    use super::*;
    use slint::ComponentHandle;
    use crate::MainWindow;
    use crate::filter_settings::{ fs_cal_day, fs_cal_next, fs_cal_period, fs_cal_prev, fs_cancel, fs_check_toggled, fs_clear_all, fs_currency_changed, fs_list_type_changed, fs_period_changed, fs_save, fs_select_all, fs_template_delete, fs_template_new, fs_template_save, fs_template_selected };
    use crate::menus::open_settings;
    use crate::params;
    use crate::settings::{ refresh_settings_tab, settings_acc_accrue_period_changed, settings_acc_add, settings_acc_cal_day, settings_acc_cal_next, settings_acc_cal_period, settings_acc_cal_prev, settings_acc_cancel, settings_acc_currency_changed, settings_acc_delete, settings_acc_field_changed, settings_acc_owner_changed, settings_acc_rate_period_changed, settings_acc_save, settings_acc_selected, settings_addr_add, settings_addr_cancel, settings_addr_delete, settings_addr_field_changed, settings_addr_save, settings_addr_selected, settings_bm_add, settings_bm_apply_filter_changed, settings_bm_cancel, settings_bm_col_toggled, settings_bm_delete, settings_bm_filter_settings, settings_bm_name_changed, settings_bm_save, settings_bm_selected, settings_bm_sort_mode_changed, settings_bm_visible_changed, settings_cancel, settings_cat_add, settings_cat_cancel, settings_cat_delete, settings_cat_direction_changed, settings_cat_field_changed, settings_cat_save, settings_cat_selected, settings_cur_add, settings_cur_cancel, settings_cur_delete, settings_cur_field_changed, settings_cur_rate_add, settings_cur_rate_cell_changed, settings_cur_rate_delete, settings_cur_rate_load, settings_cur_rate_selected, settings_cur_save, settings_cur_selected, settings_dest_add, settings_dest_cancel, settings_dest_delete, settings_dest_field_changed, settings_dest_save, settings_dest_selected, settings_flag_add, settings_flag_cancel, settings_flag_delete, settings_flag_field_changed, settings_flag_save, settings_flag_selected, settings_rates_toggled, settings_sec_add, settings_sec_cancel, settings_sec_delete, settings_sec_filter_settings, settings_sec_name_changed, settings_sec_save, settings_sec_selected };

        /// Сигнал интерфейса `settings tab selected`.
        #[tauri::command]
        pub fn on_settings_tab_selected(state: tauri::State<'_, crate::AppState>, idx: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_settings_tab(idx);
                            refresh_settings_tab(&ui_, idx);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings rates toggled`.
        #[tauri::command]
        pub fn on_settings_rates_toggled(state: tauri::State<'_, crate::AppState>, v: bool) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_rates_toggled(&ui_, v);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings close`.
        #[tauri::command]
        pub fn on_settings_close(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_settings_visible(false);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings cancel`.
        #[tauri::command]
        pub fn on_settings_cancel(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_cancel(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings cur selected`.
        #[tauri::command]
        pub fn on_settings_cur_selected(state: tauri::State<'_, crate::AppState>, id: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_cur_selected(&ui_, id);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings cur field changed`.
        #[tauri::command]
        pub fn on_settings_cur_field_changed(state: tauri::State<'_, crate::AppState>, field: SharedString) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_cur_field_changed(&ui_, field);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings cur add`.
        #[tauri::command]
        pub fn on_settings_cur_add(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_cur_add(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings cur cancel`.
        #[tauri::command]
        pub fn on_settings_cur_cancel(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_cur_cancel(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings cur save`.
        #[tauri::command]
        pub fn on_settings_cur_save(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_cur_save(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings cur delete`.
        #[tauri::command]
        pub fn on_settings_cur_delete(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_cur_delete(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings cur rate selected`.
        #[tauri::command]
        pub fn on_settings_cur_rate_selected(state: tauri::State<'_, crate::AppState>, idx: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_cur_rate_selected(&ui_, idx);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings cur rate add`.
        #[tauri::command]
        pub fn on_settings_cur_rate_add(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_cur_rate_add(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings cur rate delete`.
        #[tauri::command]
        pub fn on_settings_cur_rate_delete(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_cur_rate_delete(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings cur rate cell changed`.
        #[tauri::command]
        pub fn on_settings_cur_rate_cell_changed(state: tauri::State<'_, crate::AppState>, row: i32, col: i32, val: SharedString) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_cur_rate_cell_changed(&ui_, row, col, val);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings cur rate load`.
        #[tauri::command]
        pub fn on_settings_cur_rate_load(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_cur_rate_load(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings flag selected`.
        #[tauri::command]
        pub fn on_settings_flag_selected(state: tauri::State<'_, crate::AppState>, id: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_flag_selected(&ui_, id);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings flag field changed`.
        #[tauri::command]
        pub fn on_settings_flag_field_changed(state: tauri::State<'_, crate::AppState>, field: SharedString) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_flag_field_changed(&ui_, field);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings flag add`.
        #[tauri::command]
        pub fn on_settings_flag_add(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_flag_add(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings flag cancel`.
        #[tauri::command]
        pub fn on_settings_flag_cancel(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_flag_cancel(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings flag save`.
        #[tauri::command]
        pub fn on_settings_flag_save(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_flag_save(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings flag delete`.
        #[tauri::command]
        pub fn on_settings_flag_delete(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_flag_delete(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `general settings tab selected`.
        #[tauri::command]
        pub fn on_general_settings_tab_selected(state: tauri::State<'_, crate::AppState>, idx: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_general_settings_tab(idx);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `general settings accept`.
        #[tauri::command]
        pub fn on_general_settings_accept(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    params::save_from_ui(&ui_);
                            ui_.set_general_settings_visible(false);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `general settings cancel`.
        #[tauri::command]
        pub fn on_general_settings_cancel(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    params::load_into_ui(&ui_);
                            ui_.set_general_settings_visible(false);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `gen mark settings`.
        #[tauri::command]
        pub fn on_gen_mark_settings(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    open_settings(&ui_, 7, false);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings bookmark selected`.
        #[tauri::command]
        pub fn on_settings_bookmark_selected(state: tauri::State<'_, crate::AppState>, id: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_bm_selected(&ui_, id);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings bookmark name changed`.
        #[tauri::command]
        pub fn on_settings_bookmark_name_changed(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_bm_name_changed(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings bookmark sort mode changed`.
        #[tauri::command]
        pub fn on_settings_bookmark_sort_mode_changed(state: tauri::State<'_, crate::AppState>, m: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_bm_sort_mode_changed(&ui_, m);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings bookmark apply filter changed`.
        #[tauri::command]
        pub fn on_settings_bookmark_apply_filter_changed(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_bm_apply_filter_changed(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings bookmark visible changed`.
        #[tauri::command]
        pub fn on_settings_bookmark_visible_changed(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_bm_visible_changed(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings bookmark col toggled`.
        #[tauri::command]
        pub fn on_settings_bookmark_col_toggled(state: tauri::State<'_, crate::AppState>, i: i32, c: bool) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_bm_col_toggled(&ui_, i, c);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings bookmark filter settings`.
        #[tauri::command]
        pub fn on_settings_bookmark_filter_settings(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_bm_filter_settings(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings bookmark add`.
        #[tauri::command]
        pub fn on_settings_bookmark_add(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_bm_add(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings bookmark delete`.
        #[tauri::command]
        pub fn on_settings_bookmark_delete(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_bm_delete(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings bookmark save`.
        #[tauri::command]
        pub fn on_settings_bookmark_save(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_bm_save(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings bookmark cancel`.
        #[tauri::command]
        pub fn on_settings_bookmark_cancel(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_bm_cancel(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings section selected`.
        #[tauri::command]
        pub fn on_settings_section_selected(state: tauri::State<'_, crate::AppState>, id: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_sec_selected(&ui_, id);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings section name changed`.
        #[tauri::command]
        pub fn on_settings_section_name_changed(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_sec_name_changed(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings section filter settings`.
        #[tauri::command]
        pub fn on_settings_section_filter_settings(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_sec_filter_settings(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings section add`.
        #[tauri::command]
        pub fn on_settings_section_add(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_sec_add(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings section delete`.
        #[tauri::command]
        pub fn on_settings_section_delete(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_sec_delete(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings section save`.
        #[tauri::command]
        pub fn on_settings_section_save(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_sec_save(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings section cancel`.
        #[tauri::command]
        pub fn on_settings_section_cancel(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_sec_cancel(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings acc selected`.
        #[tauri::command]
        pub fn on_settings_acc_selected(state: tauri::State<'_, crate::AppState>, id: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_acc_selected(&ui_, id);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings acc field changed`.
        #[tauri::command]
        pub fn on_settings_acc_field_changed(state: tauri::State<'_, crate::AppState>, f: SharedString) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_acc_field_changed(&ui_, f);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings acc currency changed`.
        #[tauri::command]
        pub fn on_settings_acc_currency_changed(state: tauri::State<'_, crate::AppState>, id: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_acc_currency_changed(&ui_, id);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings acc owner changed`.
        #[tauri::command]
        pub fn on_settings_acc_owner_changed(state: tauri::State<'_, crate::AppState>, id: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_acc_owner_changed(&ui_, id);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings acc rate period changed`.
        #[tauri::command]
        pub fn on_settings_acc_rate_period_changed(state: tauri::State<'_, crate::AppState>, p: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_acc_rate_period_changed(&ui_, p);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings acc accrue period changed`.
        #[tauri::command]
        pub fn on_settings_acc_accrue_period_changed(state: tauri::State<'_, crate::AppState>, p: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_acc_accrue_period_changed(&ui_, p);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings acc cal day`.
        #[tauri::command]
        pub fn on_settings_acc_cal_day(state: tauri::State<'_, crate::AppState>, t: i32, i: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_acc_cal_day(&ui_, t, i);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings acc cal prev`.
        #[tauri::command]
        pub fn on_settings_acc_cal_prev(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_acc_cal_prev(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings acc cal next`.
        #[tauri::command]
        pub fn on_settings_acc_cal_next(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_acc_cal_next(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings acc cal period`.
        #[tauri::command]
        pub fn on_settings_acc_cal_period(state: tauri::State<'_, crate::AppState>, y: i32, m: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_acc_cal_period(&ui_, y, m);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings acc add`.
        #[tauri::command]
        pub fn on_settings_acc_add(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_acc_add(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings acc delete`.
        #[tauri::command]
        pub fn on_settings_acc_delete(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_acc_delete(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings acc save`.
        #[tauri::command]
        pub fn on_settings_acc_save(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_acc_save(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings acc cancel`.
        #[tauri::command]
        pub fn on_settings_acc_cancel(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_acc_cancel(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings cat selected`.
        #[tauri::command]
        pub fn on_settings_cat_selected(state: tauri::State<'_, crate::AppState>, id: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_cat_selected(&ui_, id);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings cat field changed`.
        #[tauri::command]
        pub fn on_settings_cat_field_changed(state: tauri::State<'_, crate::AppState>, f: SharedString) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_cat_field_changed(&ui_, f);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings cat direction changed`.
        #[tauri::command]
        pub fn on_settings_cat_direction_changed(state: tauri::State<'_, crate::AppState>, d: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_cat_direction_changed(&ui_, d);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings cat add`.
        #[tauri::command]
        pub fn on_settings_cat_add(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_cat_add(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings cat delete`.
        #[tauri::command]
        pub fn on_settings_cat_delete(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_cat_delete(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings cat save`.
        #[tauri::command]
        pub fn on_settings_cat_save(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_cat_save(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings cat cancel`.
        #[tauri::command]
        pub fn on_settings_cat_cancel(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_cat_cancel(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings dest selected`.
        #[tauri::command]
        pub fn on_settings_dest_selected(state: tauri::State<'_, crate::AppState>, id: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_dest_selected(&ui_, id);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings dest field changed`.
        #[tauri::command]
        pub fn on_settings_dest_field_changed(state: tauri::State<'_, crate::AppState>, f: SharedString) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_dest_field_changed(&ui_, f);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings dest add`.
        #[tauri::command]
        pub fn on_settings_dest_add(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_dest_add(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings dest delete`.
        #[tauri::command]
        pub fn on_settings_dest_delete(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_dest_delete(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings dest save`.
        #[tauri::command]
        pub fn on_settings_dest_save(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_dest_save(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings dest cancel`.
        #[tauri::command]
        pub fn on_settings_dest_cancel(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_dest_cancel(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings addr selected`.
        #[tauri::command]
        pub fn on_settings_addr_selected(state: tauri::State<'_, crate::AppState>, id: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_addr_selected(&ui_, id);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings addr field changed`.
        #[tauri::command]
        pub fn on_settings_addr_field_changed(state: tauri::State<'_, crate::AppState>, f: SharedString) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_addr_field_changed(&ui_, f);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings addr add`.
        #[tauri::command]
        pub fn on_settings_addr_add(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_addr_add(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings addr delete`.
        #[tauri::command]
        pub fn on_settings_addr_delete(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_addr_delete(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings addr save`.
        #[tauri::command]
        pub fn on_settings_addr_save(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_addr_save(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `settings addr cancel`.
        #[tauri::command]
        pub fn on_settings_addr_cancel(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    settings_addr_cancel(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `fs template selected`.
        #[tauri::command]
        pub fn on_fs_template_selected(state: tauri::State<'_, crate::AppState>, id: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    fs_template_selected(&ui_, id);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `fs template save`.
        #[tauri::command]
        pub fn on_fs_template_save(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    fs_template_save(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `fs template new`.
        #[tauri::command]
        pub fn on_fs_template_new(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    fs_template_new(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `fs template delete`.
        #[tauri::command]
        pub fn on_fs_template_delete(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    fs_template_delete(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `fs period changed`.
        #[tauri::command]
        pub fn on_fs_period_changed(state: tauri::State<'_, crate::AppState>, id: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    fs_period_changed(&ui_, id);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `fs currency changed`.
        #[tauri::command]
        pub fn on_fs_currency_changed(state: tauri::State<'_, crate::AppState>, id: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    fs_currency_changed(&ui_, id);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `fs list type changed`.
        #[tauri::command]
        pub fn on_fs_list_type_changed(state: tauri::State<'_, crate::AppState>, t: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    fs_list_type_changed(&ui_, t);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `fs check toggled`.
        #[tauri::command]
        pub fn on_fs_check_toggled(state: tauri::State<'_, crate::AppState>, i: i32, c: bool) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    fs_check_toggled(&ui_, i, c);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `fs select all`.
        #[tauri::command]
        pub fn on_fs_select_all(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    fs_select_all(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `fs clear all`.
        #[tauri::command]
        pub fn on_fs_clear_all(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    fs_clear_all(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `fs cal day`.
        #[tauri::command]
        pub fn on_fs_cal_day(state: tauri::State<'_, crate::AppState>, t: i32, idx: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    fs_cal_day(&ui_, t, idx);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `fs cal prev`.
        #[tauri::command]
        pub fn on_fs_cal_prev(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    fs_cal_prev(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `fs cal next`.
        #[tauri::command]
        pub fn on_fs_cal_next(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    fs_cal_next(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `fs cal period`.
        #[tauri::command]
        pub fn on_fs_cal_period(state: tauri::State<'_, crate::AppState>, y: i32, m: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    fs_cal_period(&ui_, y, m);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `fs save`.
        #[tauri::command]
        pub fn on_fs_save(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    fs_save(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `fs cancel`.
        #[tauri::command]
        pub fn on_fs_cancel(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    fs_cancel(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
}

/// Команды модуля `tabs.rs`.
pub mod cmd_tabs {
    #![allow(unused_variables, unused_imports)]
    use super::*;
    use slint::{ ComponentHandle, Model };
    use crate::{ MainWindow, TabInfo };
    use crate::calendars::{ cal_day_acc, cal_next_acc, cal_period_acc, cal_prev_acc };
    use crate::tabs::{ add_account_tab, close_tab, group_close, group_create, group_pick, save_account, switch_account_tab, tab_context, tab_drag_drop, tab_geometry, toggle_mark };

        /// Сигнал интерфейса `tab context`.
        #[tauri::command]
        pub fn on_tab_context(state: tauri::State<'_, crate::AppState>, idx: i32, action: SharedString) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    tab_context(&ui_, idx, action.to_string());
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `tab ctrl clicked`.
        #[tauri::command]
        pub fn on_tab_ctrl_clicked(state: tauri::State<'_, crate::AppState>, idx: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    toggle_mark(&ui_, idx);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `tab drag drop`.
        #[tauri::command]
        pub fn on_tab_drag_drop(state: tauri::State<'_, crate::AppState>, idx: i32, x: f32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    tab_drag_drop(&ui_, idx, x);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `tab geometry`.
        #[tauri::command]
        pub fn on_tab_geometry(state: tauri::State<'_, crate::AppState>, idx: i32, x: f32, w: f32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    let _ = &ui_;
                            tab_geometry(idx, x, w);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `group pick`.
        #[tauri::command]
        pub fn on_group_pick(state: tauri::State<'_, crate::AppState>, gid: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    group_pick(&ui_, gid);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `group create`.
        #[tauri::command]
        pub fn on_group_create(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    group_create(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `group close`.
        #[tauri::command]
        pub fn on_group_close(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    group_close(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `tab selected`.
        #[tauri::command]
        pub fn on_tab_selected(state: tauri::State<'_, crate::AppState>, idx: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    let tabs: Vec<TabInfo> = ui_.get_tabs().iter().collect();
                            if let Some(t) = tabs.get(idx as usize) {
                                let _ = t.id;
                            }
                            switch_account_tab(&ui_, idx);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `tab close`.
        #[tauri::command]
        pub fn on_tab_close(state: tauri::State<'_, crate::AppState>, idx: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    close_tab(&ui_, idx);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `tab add`.
        #[tauri::command]
        pub fn on_tab_add(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    // добавить новую закладку счёта
                            add_account_tab(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `acc save`.
        #[tauri::command]
        pub fn on_acc_save(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    save_account(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `acc cancel`.
        #[tauri::command]
        pub fn on_acc_cancel(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    ui_.set_account_dialog_visible(false);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `acc cal day`.
        #[tauri::command]
        pub fn on_acc_cal_day(state: tauri::State<'_, crate::AppState>, idx: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    cal_day_acc(&ui_, idx);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `acc cal prev`.
        #[tauri::command]
        pub fn on_acc_cal_prev(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    cal_prev_acc(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `acc cal next`.
        #[tauri::command]
        pub fn on_acc_cal_next(state: tauri::State<'_, crate::AppState>) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    cal_next_acc(&ui_);
                })();
            }
            Ok(ui_.take_patches())
        }
        /// Сигнал интерфейса `acc cal period`.
        #[tauri::command]
        pub fn on_acc_cal_period(state: tauri::State<'_, crate::AppState>, y: i32, m: i32) -> Result<Value, String> {
            let ui_ = state.ui();
            {
                let ui_ = ui_.clone();
                (|| {
                    cal_period_acc(&ui_, y, m);
                })();
            }
            Ok(ui_.take_patches())
        }
}
