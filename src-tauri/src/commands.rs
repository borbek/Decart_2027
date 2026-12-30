//! Команды интерфейса: по одной на сигнал (203 команды) плюс read-команды.
//!
//! Каждая команда вызывает обработчик интерфейса один к одному и возвращает
//! только изменившиеся свойства окна — фронтенд накладывает их на своё
//! состояние. Список для `tauri::generate_handler!` собирается автоматически
//! макросом [`ui_commands!`] из объявлений ниже — ручного реестра нет.

#![allow(unused_variables, unused_imports)]

use serde_json::Value;

use crate::state_types::*;

/// Объявляет команду Tauri: берёт окно из состояния приложения, выполняет
/// тело обработчика и возвращает изменившиеся свойства.
macro_rules! ui_cmd {
    ($(#[$meta:meta])* $name:ident ( $($arg:ident : $ty:ty),* $(,)? ) |$ui:ident| $body:block) => {
        $(#[$meta])*
        #[tauri::command]
        pub fn $name(state: tauri::State<'_, crate::AppState> $(, $arg: $ty)*) -> Result<Value, String> {
            let ui_outer = state.ui();
            {
                let $ui = ui_outer.clone();
                (|| $body)();
            }
            Ok(ui_outer.take_patches())
        }
    };
}

/// Объявляет модули команд и собирает их имена в обработчик `invoke_handler`.
///
/// Запись команды — `имя(аргументы) |окно| { тело };`. Из неё макрос
/// генерирует команду `ui_cmd!` и добавляет `модуль::имя` в список
/// `generate_handler!` (без ручного реестра в `commands_register.rs`).
macro_rules! ui_commands {
    (
        $(
            $(#[$mdoc:meta])*
            pub mod $mname:ident {
                uses { $( $use:tt )* }
                cmds {
                    $( $name:ident ( $($arg:ident : $ty:ty),* $(,)? ) |$ui:ident| $body:block )*
                }
                $( items { $( $item:tt )* } )?
                $( extra { $( $extra:ident )* } )?
            }
        )*
    ) => {
        $(
            $(#[$mdoc])*
            pub mod $mname {
                #![allow(unused_variables, unused_imports)]
                use super::*;
                $( $use )*

                $( ui_cmd!( $name ( $($arg : $ty),* ) |$ui| $body ); )*

                $( $( $item )* )?
            }
        )*

        /// Обработчик команд Tauri для `tauri::Builder::invoke_handler`:
        /// список команд собирается автоматически из объявлений выше.
        pub fn invoke_handler<R: tauri::Runtime>(
        ) -> impl Fn(tauri::ipc::Invoke<R>) -> bool + Send + Sync + 'static {
            tauri::generate_handler![
                crate::state_full,
                crate::state_set,
                $(
                    $( $mname::$name, )*
                    $( $( $mname::$extra, )* )?
                )*
            ]
        }
    };
}

ui_commands! {

    /// Команды модуля `common.rs`.
    pub mod cmd_common {
        uses {
            use crate::MainWindow;
            use crate::menus::{ handle_menu_action, handle_toolbar_action, info_dialog };
            use crate::tips;
        }
        cmds {
            on_tips_next() |ui_| { tips::tips_next(&ui_); }
            on_tips_prev() |ui_| { tips::tips_prev(&ui_); }
            on_tips_close() |ui_| { tips::tips_close(&ui_); }
            on_settings_help() |ui_| {
                info_dialog(
                &ui_,
                "Справка",
                "Встроенная справка «Декарта 98» ещё не перенесена.\nМатериал для неё — файл DecartRU.hlp и советы дня (decart.tip).",
                );
            }
            on_toolbar_action(id: String) |ui_| { handle_toolbar_action(&ui_, id.to_string()); }
            on_menu_action(menu: String, action: String) |ui_| { handle_menu_action(&ui_, menu.to_string(), action.to_string()); }
            on_message_close() |ui_| { ui_.set_message_visible(false); }
        }
    }

    /// Команды модуля `declaration.rs`.
    pub mod cmd_declaration {
        uses {
            use crate::MainWindow;
            use crate::declaration::{ declaration_fill_income, declaration_save, declaration_save_xml };
        }
        cmds {
            on_declaration_save() |ui_| {
                declaration_save(&ui_);
                ui_.set_declaration_dialog_visible(false);
            }
            on_declaration_fill_income() |ui_| { declaration_fill_income(&ui_); }
            on_declaration_save_xml() |ui_| { declaration_save_xml(&ui_); }
            on_declaration_cancel() |ui_| { ui_.set_declaration_dialog_visible(false); }
        }
    }

    /// Команды модуля `ops.rs`.
    pub mod cmd_ops {
        uses {
            use crate::{ FilterDraft, MainWindow };
            use crate::calc::{ calc_accept, calc_key };
            use crate::calendars::{ cal_day_filter, cal_day_op, cal_next_filter, cal_next_op, cal_period_filter, cal_period_op, cal_prev_filter, cal_prev_op, change_close_table_popup, open_table_calc, open_table_calendar, period_changed, tcal_day, tcal_next, tcal_period, tcal_prev, tcalc_accept, tcalc_key };
            use crate::cells::{ cell_commit, sort_by_column };
            use crate::db::open_db;
            use crate::ops::{ add_op_inline, debt_return_add, delete_op, detail_add_op, op_flag_toggled, op_props_cancel, op_props_clear_all, op_props_flag_toggled, op_props_save, op_props_select_all, op_props_settings, op_props_tab_selected, op_table_flag_save, op_table_flag_toggled, open_op_dialog, open_table_flags, refresh_after_change, save_op };
            use crate::tabs::{ select_row, toggle_expand, toggle_row };
        }
        cmds {
            on_add_op() |ui_| { open_op_dialog(&ui_, "new"); }
            on_add_op_row() |ui_| { add_op_inline(&ui_); }
            on_edit_op() |ui_| { open_op_dialog(&ui_, "edit"); }
            on_delete_op() |ui_| { delete_op(&ui_); }
            on_transfer_op() |ui_| { open_op_dialog(&ui_, "transfer"); }
            on_filter_dialog_open() |ui_| { ui_.set_filter_dialog_visible(true); }
            on_header_clicked(col: i32) |ui_| { sort_by_column(&ui_, col); }
            on_row_selected(idx: i32) |ui_| {
                ui_.set_op_selected_row(idx);
                select_row(&ui_, idx);
            }
            on_row_toggled(idx: i32, checked: bool) |ui_| { toggle_row(&ui_, idx, checked); }
            on_cell_clicked(row: i32, col: i32) |ui_| {
                ui_.set_op_edit_row(row);
                ui_.set_op_edit_col(col);
                if col == 8 {
                let conn = open_db().unwrap();
                open_table_flags(&ui_, &conn, row);
                }
            }
            on_tcal_open(row: i32) |ui_| { open_table_calendar(&ui_, row); }
            on_tcalc_open(row: i32, col: i32) |ui_| { open_table_calc(&ui_, row, col); }
            on_cell_committed(row: i32, col: i32, val: String) |ui_| {
                cell_commit(&ui_, row, col, val.to_string());
                ui_.set_op_edit_row(-1);
                ui_.set_op_edit_col(-1);
            }
            on_row_expand(idx: i32) |ui_| { toggle_expand(&ui_, idx); }
            on_detail_add(g: i32) |ui_| { detail_add_op(&ui_, g); }
            on_debt_return_add(id: i32) |ui_| { debt_return_add(&ui_, id); }
            on_tcal_day(idx: i32) |ui_| { tcal_day(&ui_, idx); }
            on_tcal_prev() |ui_| { tcal_prev(&ui_); }
            on_tcal_next() |ui_| { tcal_next(&ui_); }
            on_tcal_period(y: i32, m: i32) |ui_| { tcal_period(&ui_, y, m); }
            on_tcal_close() |ui_| { change_close_table_popup(&ui_); }
            on_tcalc_key(k: String) |ui_| { tcalc_key(&ui_, k.to_string()); }
            on_tcalc_accept() |ui_| { tcalc_accept(&ui_); }
            on_tcalc_close() |ui_| { change_close_table_popup(&ui_); }
            on_op_save() |ui_| { save_op(&ui_); }
            on_op_cancel() |ui_| { ui_.set_op_dialog_visible(false); }
            on_op_flag_toggled(idx: i32, val: bool) |ui_| { op_flag_toggled(&ui_, idx, val); }
            on_op_table_flag_toggled(idx: i32, val: bool) |ui_| { op_table_flag_toggled(&ui_, idx, val); }
            on_op_table_flag_save() |ui_| {
                let conn = open_db().unwrap();
                op_table_flag_save(&ui_, &conn);
            }
            on_op_calc_key(key: String) |ui_| { calc_key(&ui_, key.to_string()); }
            on_op_calc_accept() |ui_| { calc_accept(&ui_); }
            on_op_period_changed(id: i32) |ui_| { period_changed(&ui_, id); }
            on_op_cal_day(idx: i32) |ui_| { cal_day_op(&ui_, idx); }
            on_op_cal_prev() |ui_| { cal_prev_op(&ui_); }
            on_op_cal_next() |ui_| { cal_next_op(&ui_); }
            on_op_cal_period(y: i32, m: i32) |ui_| { cal_period_op(&ui_, y, m); }
            on_op_props_tab_selected(i: i32) |ui_| { op_props_tab_selected(&ui_, i); }
            on_op_props_flag_toggled(i: i32, v: bool) |ui_| { op_props_flag_toggled(&ui_, i, v); }
            on_op_props_select_all() |ui_| { op_props_select_all(&ui_); }
            on_op_props_clear_all() |ui_| { op_props_clear_all(&ui_); }
            on_op_props_settings() |ui_| { op_props_settings(&ui_); }
            on_op_props_save() |ui_| { op_props_save(&ui_); }
            on_op_props_cancel() |ui_| { op_props_cancel(&ui_); }
            on_filter_save() |ui_| {
                ui_.set_filter_dialog_visible(false);
                refresh_after_change(&ui_);
            }
            on_filter_cancel() |ui_| { ui_.set_filter_dialog_visible(false); }
            on_filter_reset() |ui_| {
                ui_.set_filter_draft(FilterDraft::default());
                ui_.set_filter_dialog_visible(false);
                ui_.set_filter_dialog_visible(true);
                refresh_after_change(&ui_);
            }
            on_filter_cal_day(t: i32, idx: i32) |ui_| { cal_day_filter(&ui_, t, idx); }
            on_filter_cal_prev() |ui_| { cal_prev_filter(&ui_); }
            on_filter_cal_next() |ui_| { cal_next_filter(&ui_); }
            on_filter_cal_period(y: i32, m: i32) |ui_| { cal_period_filter(&ui_, y, m); }
        }
    }

    /// Команды модуля `refs.rs`.
    pub mod cmd_refs {
        uses {
            use crate::MainWindow;
            use crate::menus::open_settings_only;
            use crate::refs::{ bookmark_action, bookmark_save, bookmark_select, cur_action, cur_select, rate_action, ref_action, ref_save, ref_select };
            use crate::settings::{ settings_acc_add, settings_bm_add };
        }
        cmds {
            on_ref_select(idx: i32) |ui_| { ref_select(&ui_, idx); }
            on_ref_action(a: String) |ui_| { ref_action(&ui_, a.to_string()); }
            on_ref_save() |ui_| { ref_save(&ui_); }
            on_ref_cancel() |ui_| { ui_.set_ref_dialog_visible(false); }
            on_cur_select(idx: i32) |ui_| { cur_select(&ui_, idx); }
            on_cur_action(a: String) |ui_| { cur_action(&ui_, a.to_string()); }
            on_rate_action(a: String) |ui_| { rate_action(&ui_, a.to_string()); }
            on_cur_close() |ui_| { ui_.set_currency_dialog_visible(false); }
            on_bookmark_select(idx: i32) |ui_| { bookmark_select(&ui_, idx); }
            on_bookmark_action(a: String) |ui_| { bookmark_action(&ui_, a.to_string()); }
            on_bookmark_save() |ui_| { bookmark_save(&ui_); }
            on_bookmark_close() |ui_| { ui_.set_bookmark_dialog_visible(false); }
            on_bookmark_add_kind_changed(k: i32) |ui_| { ui_.set_bookmark_add_kind(k); }
            on_bookmark_add_ok() |ui_| {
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
            }
            on_bookmark_add_cancel() |ui_| { ui_.set_bookmark_add_visible(false); }
        }
    }

    /// Команды модуля `reports.rs`.
    pub mod cmd_reports {
        uses {
            use crate::MainWindow;
            use crate::calendars::{ cal_day_report, cal_next_report, cal_period_report, cal_prev_report };
            use crate::reports::{ report_currency_enabled, report_export_csv, report_export_excel, report_export_html, report_export_word, report_filter_all, report_filter_check, report_filter_clear, report_filter_type, report_open, report_period_picked, report_print_pdf, report_save, report_template_action };
        }
        cmds {
            on_reports_dialog_open() |ui_| { report_open(&ui_); }
            on_report_list_type_changed(t: i32) |ui_| { report_filter_type(&ui_, t); }
            on_report_filter_check(i: i32, c: bool) |ui_| { report_filter_check(&ui_, i, c); }
            on_report_filter_all() |ui_| { report_filter_all(&ui_); }
            on_report_filter_clear() |ui_| { report_filter_clear(&ui_); }
            on_report_currency_enabled(on: bool) |ui_| { report_currency_enabled(&ui_, on); }
            on_report_save() |ui_| { report_save(&ui_); }
            on_report_cancel() |ui_| { ui_.set_report_dialog_visible(false); }
            on_report_template_action(a: String) |ui_| { report_template_action(&ui_, a.to_string()); }
            on_report_period_picked(id: i32) |ui_| { report_period_picked(&ui_, id); }
            on_report_cal_day(t: i32, idx: i32) |ui_| { cal_day_report(&ui_, t, idx); }
            on_report_cal_prev() |ui_| { cal_prev_report(&ui_); }
            on_report_cal_next() |ui_| { cal_next_report(&ui_); }
            on_report_cal_period(y: i32, m: i32) |ui_| { cal_period_report(&ui_, y, m); }
            on_report_tab_selected(tab: i32) |ui_| { ui_.set_report_tab(tab); }
            on_report_export_csv() |ui_| { report_export_csv(&ui_); }
            on_report_export_html() |ui_| { report_export_html(&ui_); }
            on_report_export_word() |ui_| { report_export_word(&ui_); }
            on_report_export_excel() |ui_| { report_export_excel(&ui_); }
            on_report_print_pdf() |ui_| { report_print_pdf(&ui_); }
            on_report_close() |ui_| { ui_.set_report_viewer_visible(false); }
        }
        items {
            /// Read-команда пилота P3: типизированные данные просмотрщика отчёта
            /// (DTO вместо патчей). Патчи остаются для UI-состояния (видимость, вкладка).
            #[tauri::command]
            pub fn report_view_data(state: tauri::State<'_, crate::AppState>) -> ReportViewData {
                let ui = state.ui();
                ReportViewData {
                    title: ui.get_report_title().to_string(),
                    rows: ui.get_report_rows().to_vec(),
                    bars: ui.get_report_bars().to_vec(),
                    slices: ui.get_report_slices().to_vec(),
                    max_value: ui.get_report_max_value(),
                }
            }
        }
        extra { report_view_data }
    }

    /// Команды модуля `settings.rs`.
    pub mod cmd_settings {
        uses {
            use crate::MainWindow;
            use crate::filter_settings::{ fs_cal_day, fs_cal_next, fs_cal_period, fs_cal_prev, fs_cancel, fs_check_toggled, fs_clear_all, fs_currency_changed, fs_list_type_changed, fs_period_changed, fs_save, fs_select_all, fs_template_delete, fs_template_new, fs_template_save, fs_template_selected };
            use crate::menus::open_settings;
            use crate::params;
            use crate::settings::{ refresh_settings_tab, settings_acc_accrue_period_changed, settings_acc_add, settings_acc_cal_day, settings_acc_cal_next, settings_acc_cal_period, settings_acc_cal_prev, settings_acc_cancel, settings_acc_currency_changed, settings_acc_delete, settings_acc_field_changed, settings_acc_owner_changed, settings_acc_rate_period_changed, settings_acc_save, settings_acc_selected, settings_addr_add, settings_addr_cancel, settings_addr_delete, settings_addr_field_changed, settings_addr_save, settings_addr_selected, settings_bm_add, settings_bm_apply_filter_changed, settings_bm_cancel, settings_bm_col_toggled, settings_bm_delete, settings_bm_filter_settings, settings_bm_name_changed, settings_bm_save, settings_bm_selected, settings_bm_sort_mode_changed, settings_bm_visible_changed, settings_cancel, settings_cat_add, settings_cat_cancel, settings_cat_delete, settings_cat_direction_changed, settings_cat_field_changed, settings_cat_save, settings_cat_selected, settings_cur_add, settings_cur_cancel, settings_cur_delete, settings_cur_field_changed, settings_cur_rate_add, settings_cur_rate_cell_changed, settings_cur_rate_delete, settings_cur_rate_load, settings_cur_rate_selected, settings_cur_save, settings_cur_selected, settings_dest_add, settings_dest_cancel, settings_dest_delete, settings_dest_field_changed, settings_dest_save, settings_dest_selected, settings_flag_add, settings_flag_cancel, settings_flag_delete, settings_flag_field_changed, settings_flag_save, settings_flag_selected, settings_rates_toggled, settings_sec_add, settings_sec_cancel, settings_sec_delete, settings_sec_filter_settings, settings_sec_name_changed, settings_sec_save, settings_sec_selected };
        }
        cmds {
            on_settings_tab_selected(idx: i32) |ui_| {
                ui_.set_settings_tab(idx);
                refresh_settings_tab(&ui_, idx);
            }
            on_settings_rates_toggled(v: bool) |ui_| { settings_rates_toggled(&ui_, v); }
            on_settings_close() |ui_| { ui_.set_settings_visible(false); }
            on_settings_cancel() |ui_| { settings_cancel(&ui_); }
            on_settings_cur_selected(idx: i32) |ui_| { settings_cur_selected(&ui_, idx); }
            on_settings_cur_field_changed(field: String) |ui_| { settings_cur_field_changed(&ui_, field); }
            on_settings_cur_add() |ui_| { settings_cur_add(&ui_); }
            on_settings_cur_cancel() |ui_| { settings_cur_cancel(&ui_); }
            on_settings_cur_save() |ui_| { settings_cur_save(&ui_); }
            on_settings_cur_delete() |ui_| { settings_cur_delete(&ui_); }
            on_settings_cur_rate_selected(idx: i32) |ui_| { settings_cur_rate_selected(&ui_, idx); }
            on_settings_cur_rate_add() |ui_| { settings_cur_rate_add(&ui_); }
            on_settings_cur_rate_delete() |ui_| { settings_cur_rate_delete(&ui_); }
            on_settings_cur_rate_cell_changed(row: i32, col: i32, val: String) |ui_| { settings_cur_rate_cell_changed(&ui_, row, col, val); }
            on_settings_cur_rate_load() |ui_| { settings_cur_rate_load(&ui_); }
            on_settings_flag_selected(idx: i32) |ui_| { settings_flag_selected(&ui_, idx); }
            on_settings_flag_field_changed(field: String) |ui_| { settings_flag_field_changed(&ui_, field); }
            on_settings_flag_add() |ui_| { settings_flag_add(&ui_); }
            on_settings_flag_cancel() |ui_| { settings_flag_cancel(&ui_); }
            on_settings_flag_save() |ui_| { settings_flag_save(&ui_); }
            on_settings_flag_delete() |ui_| { settings_flag_delete(&ui_); }
            on_general_settings_tab_selected(idx: i32) |ui_| { ui_.set_general_settings_tab(idx); }
            on_general_settings_accept() |ui_| {
                params::save_from_ui(&ui_);
                ui_.set_general_settings_visible(false);
                crate::ops::refresh_ops(&ui_);
            }
            on_general_settings_cancel() |ui_| {
                params::load_into_ui(&ui_);
                ui_.set_general_settings_visible(false);
            }
            on_gen_mark_settings() |ui_| { open_settings(&ui_, 7, false); }
            on_settings_bookmark_selected(idx: i32) |ui_| { settings_bm_selected(&ui_, idx); }
            on_settings_bookmark_name_changed() |ui_| { settings_bm_name_changed(&ui_); }
            on_settings_bookmark_sort_mode_changed(m: i32) |ui_| { settings_bm_sort_mode_changed(&ui_, m); }
            on_settings_bookmark_apply_filter_changed() |ui_| { settings_bm_apply_filter_changed(&ui_); }
            on_settings_bookmark_visible_changed() |ui_| { settings_bm_visible_changed(&ui_); }
            on_settings_bookmark_col_toggled(i: i32, c: bool) |ui_| { settings_bm_col_toggled(&ui_, i, c); }
            on_settings_bookmark_filter_settings() |ui_| { settings_bm_filter_settings(&ui_); }
            on_settings_bookmark_add() |ui_| { settings_bm_add(&ui_); }
            on_settings_bookmark_delete() |ui_| { settings_bm_delete(&ui_); }
            on_settings_bookmark_save() |ui_| { settings_bm_save(&ui_); }
            on_settings_bookmark_cancel() |ui_| { settings_bm_cancel(&ui_); }
            on_settings_section_selected(idx: i32) |ui_| { settings_sec_selected(&ui_, idx); }
            on_settings_section_name_changed() |ui_| { settings_sec_name_changed(&ui_); }
            on_settings_section_filter_settings() |ui_| { settings_sec_filter_settings(&ui_); }
            on_settings_section_add() |ui_| { settings_sec_add(&ui_); }
            on_settings_section_delete() |ui_| { settings_sec_delete(&ui_); }
            on_settings_section_save() |ui_| { settings_sec_save(&ui_); }
            on_settings_section_cancel() |ui_| { settings_sec_cancel(&ui_); }
            on_settings_acc_selected(idx: i32) |ui_| { settings_acc_selected(&ui_, idx); }
            on_settings_acc_field_changed(f: String) |ui_| { settings_acc_field_changed(&ui_, f); }
            on_settings_acc_currency_changed(id: i32) |ui_| { settings_acc_currency_changed(&ui_, id); }
            on_settings_acc_owner_changed(id: i32) |ui_| { settings_acc_owner_changed(&ui_, id); }
            on_settings_acc_rate_period_changed(p: i32) |ui_| { settings_acc_rate_period_changed(&ui_, p); }
            on_settings_acc_accrue_period_changed(p: i32) |ui_| { settings_acc_accrue_period_changed(&ui_, p); }
            on_settings_acc_cal_day(t: i32, i: i32) |ui_| { settings_acc_cal_day(&ui_, t, i); }
            on_settings_acc_cal_prev() |ui_| { settings_acc_cal_prev(&ui_); }
            on_settings_acc_cal_next() |ui_| { settings_acc_cal_next(&ui_); }
            on_settings_acc_cal_period(y: i32, m: i32) |ui_| { settings_acc_cal_period(&ui_, y, m); }
            on_settings_acc_add() |ui_| { settings_acc_add(&ui_); }
            on_settings_acc_delete() |ui_| { settings_acc_delete(&ui_); }
            on_settings_acc_save() |ui_| { settings_acc_save(&ui_); }
            on_settings_acc_cancel() |ui_| { settings_acc_cancel(&ui_); }
            on_settings_cat_selected(idx: i32) |ui_| { settings_cat_selected(&ui_, idx); }
            on_settings_cat_field_changed(f: String) |ui_| { settings_cat_field_changed(&ui_, f); }
            on_settings_cat_direction_changed(d: i32) |ui_| { settings_cat_direction_changed(&ui_, d); }
            on_settings_cat_add() |ui_| { settings_cat_add(&ui_); }
            on_settings_cat_delete() |ui_| { settings_cat_delete(&ui_); }
            on_settings_cat_save() |ui_| { settings_cat_save(&ui_); }
            on_settings_cat_cancel() |ui_| { settings_cat_cancel(&ui_); }
            on_settings_dest_selected(idx: i32) |ui_| { settings_dest_selected(&ui_, idx); }
            on_settings_dest_field_changed(f: String) |ui_| { settings_dest_field_changed(&ui_, f); }
            on_settings_dest_add() |ui_| { settings_dest_add(&ui_); }
            on_settings_dest_delete() |ui_| { settings_dest_delete(&ui_); }
            on_settings_dest_save() |ui_| { settings_dest_save(&ui_); }
            on_settings_dest_cancel() |ui_| { settings_dest_cancel(&ui_); }
            on_settings_addr_selected(idx: i32) |ui_| { settings_addr_selected(&ui_, idx); }
            on_settings_addr_field_changed(f: String) |ui_| { settings_addr_field_changed(&ui_, f); }
            on_settings_addr_add() |ui_| { settings_addr_add(&ui_); }
            on_settings_addr_delete() |ui_| { settings_addr_delete(&ui_); }
            on_settings_addr_save() |ui_| { settings_addr_save(&ui_); }
            on_settings_addr_cancel() |ui_| { settings_addr_cancel(&ui_); }
            on_fs_template_selected(id: i32) |ui_| { fs_template_selected(&ui_, id); }
            on_fs_template_save() |ui_| { fs_template_save(&ui_); }
            on_fs_template_new() |ui_| { fs_template_new(&ui_); }
            on_fs_template_delete() |ui_| { fs_template_delete(&ui_); }
            on_fs_period_changed(id: i32) |ui_| { fs_period_changed(&ui_, id); }
            on_fs_currency_changed(id: i32) |ui_| { fs_currency_changed(&ui_, id); }
            on_fs_list_type_changed(t: i32) |ui_| { fs_list_type_changed(&ui_, t); }
            on_fs_check_toggled(i: i32, c: bool) |ui_| { fs_check_toggled(&ui_, i, c); }
            on_fs_select_all() |ui_| { fs_select_all(&ui_); }
            on_fs_clear_all() |ui_| { fs_clear_all(&ui_); }
            on_fs_cal_day(t: i32, idx: i32) |ui_| { fs_cal_day(&ui_, t, idx); }
            on_fs_cal_prev() |ui_| { fs_cal_prev(&ui_); }
            on_fs_cal_next() |ui_| { fs_cal_next(&ui_); }
            on_fs_cal_period(y: i32, m: i32) |ui_| { fs_cal_period(&ui_, y, m); }
            on_fs_save() |ui_| { fs_save(&ui_); }
            on_fs_cancel() |ui_| { fs_cancel(&ui_); }
        }
    }

    /// Команды модуля `tabs.rs`.
    pub mod cmd_tabs {
        uses {
            use crate::{ MainWindow, TabInfo };
            use crate::calendars::{ cal_day_acc, cal_next_acc, cal_period_acc, cal_prev_acc };
            use crate::tabs::{ add_account_tab, close_tab, group_close, group_create, group_pick, save_account, switch_account_tab, tab_context, tab_drag_drop, tab_geometry, toggle_mark };
        }
        cmds {
            on_tab_context(idx: i32, action: String) |ui_| { tab_context(&ui_, idx, action.to_string()); }
            on_tab_ctrl_clicked(idx: i32) |ui_| { toggle_mark(&ui_, idx); }
            on_tab_drag_drop(idx: i32, x: f32) |ui_| { tab_drag_drop(&ui_, idx, x); }
            on_tab_geometry(idx: i32, x: f32, w: f32) |ui_| {
                let _ = &ui_;
                tab_geometry(idx, x, w);
            }
            on_group_pick(gid: i32) |ui_| { group_pick(&ui_, gid); }
            on_group_create() |ui_| { group_create(&ui_); }
            on_group_close() |ui_| { group_close(&ui_); }
            on_tab_selected(idx: i32) |ui_| {
                let tabs: Vec<TabInfo> = ui_.get_tabs().iter().collect();
                if let Some(t) = tabs.get(idx as usize) {
                let _ = t.id;
                }
                switch_account_tab(&ui_, idx);
            }
            on_tab_close(idx: i32) |ui_| { close_tab(&ui_, idx); }
            on_tab_add() |ui_| {
                // добавить новую закладку счёта
                add_account_tab(&ui_);
            }
            on_acc_save() |ui_| { save_account(&ui_); }
            on_acc_cancel() |ui_| { ui_.set_account_dialog_visible(false); }
            on_acc_cal_day(idx: i32) |ui_| { cal_day_acc(&ui_, idx); }
            on_acc_cal_prev() |ui_| { cal_prev_acc(&ui_); }
            on_acc_cal_next() |ui_| { cal_next_acc(&ui_); }
            on_acc_cal_period(y: i32, m: i32) |ui_| { cal_period_acc(&ui_, y, m); }
        }
    }
}
