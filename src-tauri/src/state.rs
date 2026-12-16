//! Состояние окна программы. Файл создан генератором tools/gen-state.mjs
//! из объявлений ui/main.slint (255 свойств).
//!
//! Повторяет модель свойств Slint: доменный код читает и пишет свойства через
//! `get_*`/`set_*`, а слой Tauri забирает изменившееся (`take_patches`) и
//! отправляет во фронтенд. Так бизнес-логика не зависит от способа отрисовки.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard};

use serde_json::{Map, Value};

use crate::compat::{Color, ModelRc, SharedString, VecModel};
use crate::state_types::*;

/// Свойства окна.
struct Data {
    menu_actions: ModelRc<MenuAction>,
    menu_all: ModelRc<MenuAction>,
    menu_height: f32,
    submenu_height: f32,
    menu_open_id: SharedString,
    menu_submenu_active: bool,
    menu_drop_x: f32,
    menu_drop_y: f32,
    tabs: ModelRc<TabInfo>,
    active_bookmark_group: i32,
    group_dialog_visible: bool,
    group_items: ModelRc<ComboItem>,
    group_name: SharedString,
    group_tab_title: SharedString,
    group_tab_idx: i32,
    ops: ModelRc<OperationRow>,
    sort_arrows: ModelRc<SharedString>,
    status: StatusInfo,
    db_title: SharedString,
    accounts: ModelRc<ComboItem>,
    categories: ModelRc<ComboItem>,
    destinations: ModelRc<ComboItem>,
    addresses: ModelRc<ComboItem>,
    currencies: ModelRc<ComboItem>,
    flags: ModelRc<ComboItem>,
    flag_items: ModelRc<FlagItem>,
    parents: ModelRc<ComboItem>,
    templates: ModelRc<ComboItem>,
    op_draft: OpDraft,
    op_props_draft: OpPropsDraft,
    op_props_visible: bool,
    op_props_only_tab: i32,
    op_props_active_tab: i32,
    op_props_info_date: SharedString,
    op_props_info_category: SharedString,
    op_props_info_address: SharedString,
    op_props_info_destination: SharedString,
    op_props_flags_checked: ModelRc<bool>,
    op_props_period_index: i32,
    op_props_seq_index: i32,
    account_draft: AccountDraft,
    ref_draft: RefDraft,
    rate_draft: RateDraft,
    filter_draft: FilterDraft,
    filter_category_ids: ModelRc<i32>,
    bookmark_draft: BookmarkDraft,
    report_draft: ReportSettingsDraft,
    op_flags_checked: ModelRc<bool>,
    op_table_flags_checked: ModelRc<bool>,
    calc_expr: SharedString,
    declaration_draft: DeclarationDraft,
    declaration_sources_text: SharedString,
    op_dialog_visible: bool,
    account_dialog_visible: bool,
    ref_dialog_visible: bool,
    currency_dialog_visible: bool,
    filter_dialog_visible: bool,
    bookmark_dialog_visible: bool,
    bookmark_add_visible: bool,
    bookmark_add_kind: i32,
    report_dialog_visible: bool,
    report_viewer_visible: bool,
    declaration_dialog_visible: bool,
    message_visible: bool,
    message_title: SharedString,
    message_text: SharedString,
    ref_kind: SharedString,
    ref_list: ModelRc<RefRow>,
    ref_parents: ModelRc<ComboItem>,
    ref_selected_idx: i32,
    ref_idx_parent: i32,
    view_tabs_top: bool,
    view_tab_icons: bool,
    view_toolbar: bool,
    view_info: bool,
    view_tooltips: bool,
    view_big_buttons: bool,
    view_bw_buttons: bool,
    view_stripes: bool,
    submenu_actions: ModelRc<MenuAction>,
    settings_visible: bool,
    settings_tab: i32,
    settings_only_tab: i32,
    bm_sort_op: i32,
    settings_rates: bool,
    general_settings_visible: bool,
    general_settings_tab: i32,
    gen_show_start: bool,
    gen_start_kind: i32,
    gen_striped: bool,
    gen_color_a: i32,
    gen_color_b: i32,
    gen_sort_within_day: bool,
    gen_thousand_sep: bool,
    gen_use_debts: bool,
    gen_backup_data: bool,
    gen_autosave_data: bool,
    gen_autosave_idx: i32,
    gen_lang_idx: i32,
    gen_pwd_enabled: bool,
    gen_pwd_old: SharedString,
    gen_pwd_new: SharedString,
    gen_pwd_confirm: SharedString,
    gen_confirm_del_op: bool,
    gen_confirm_del_list: bool,
    gen_confirm_add_bookmark: bool,
    gen_confirm_exit: bool,
    gen_confirm_save_exit: bool,
    gen_msg_periodic: bool,
    gen_msg_accrual: bool,
    gen_msg_debt_due: bool,
    gen_msg_mark_accrual: bool,
    gen_msg_mark_idx: i32,
    settings_bookmarks: ModelRc<ComboItem>,
    settings_bookmark_select: i32,
    settings_bookmark_adding: bool,
    settings_bookmark_draft: BookmarkDraft,
    settings_bookmark_cols: ModelRc<SharedString>,
    settings_bookmark_col_checked: ModelRc<bool>,
    settings_sections: ModelRc<ComboItem>,
    settings_section_select: i32,
    settings_section_adding: bool,
    settings_section_draft: SectionDraft,
    settings_accs: ModelRc<ComboItem>,
    settings_acc_select: i32,
    settings_acc_adding: bool,
    settings_acc_draft: AccSettingsDraft,
    settings_acc_idx_currency: i32,
    settings_acc_idx_owner: i32,
    as_cal_year: i32,
    as_cal_month: i32,
    as_cal_cells: ModelRc<SharedString>,
    as_cal_today: i32,
    settings_cats: ModelRc<ComboItem>,
    settings_cat_select: i32,
    settings_cat_adding: bool,
    settings_cat_draft: CatSettingsDraft,
    settings_dests: ModelRc<ComboItem>,
    settings_dest_select: i32,
    settings_dest_adding: bool,
    settings_dest_draft: DestSettingsDraft,
    settings_addrs: ModelRc<ComboItem>,
    settings_addr_select: i32,
    settings_addr_adding: bool,
    settings_addr_req: bool,
    settings_addr_draft: AddrSettingsDraft,
    settings_cur_list: ModelRc<ComboItem>,
    settings_cur_select: i32,
    settings_cur_adding: bool,
    settings_cur_draft: CurrencyDraft,
    settings_cur_rates: ModelRc<CurRateRow>,
    settings_cur_rate_select: i32,
    settings_cur_rate_loading: bool,
    settings_cur_status: SharedString,
    settings_flags: ModelRc<ComboItem>,
    settings_flag_select: i32,
    settings_flag_adding: bool,
    settings_flag_draft: FlagSettingsDraft,
    filter_settings_visible: bool,
    filter_settings: FilterSettings,
    filter_templates: ModelRc<ComboItem>,
    filter_template_idx: i32,
    filter_currencies: ModelRc<ComboItem>,
    filter_currency_idx: i32,
    filter_period_idx: i32,
    filter_list: ModelRc<ComboItem>,
    filter_checked: ModelRc<bool>,
    table_col_date: bool,
    table_col_category: bool,
    table_col_contents: bool,
    table_col_address: bool,
    table_col_destination: bool,
    table_col_expense: bool,
    table_col_income: bool,
    table_col_balance: bool,
    table_col_currency: bool,
    table_col_rub: bool,
    table_col_flags: bool,
    table_col_notes: bool,
    table_col_account: bool,
    op_idx_account: i32,
    op_idx_category: i32,
    op_idx_destination: i32,
    op_idx_address: i32,
    op_idx_currency: i32,
    op_idx_period: i32,
    op_transfer_mode: bool,
    op_idx_to_account: i32,
    acc_idx_currency: i32,
    acc_idx_parent: i32,
    cur_selected: i32,
    cur_name: SharedString,
    cur_iso: i32,
    cur_digits: i32,
    cur_national: bool,
    rates: ModelRc<RateDraft>,
    filter_idx_account: i32,
    filter_idx_category: i32,
    filter_idx_destination: i32,
    filter_idx_address: i32,
    filter_idx_flag: i32,
    filter_idx_direction: i32,
    bookmark_selected_idx: i32,
    report_idx_type: i32,
    report_idx_period: i32,
    report_idx_currency: i32,
    report_idx_account: i32,
    report_idx_category: i32,
    report_idx_destination: i32,
    report_idx_address: i32,
    report_idx_flag: i32,
    report_idx_template: i32,
    report_filter_type: i32,
    report_filter_items: ModelRc<ComboItem>,
    report_filter_checked: ModelRc<bool>,
    report_title: SharedString,
    report_tab: i32,
    report_rows: ModelRc<ReportRow>,
    report_max_value: f32,
    report_bars: ModelRc<ChartBar>,
    report_slices: ModelRc<ChartSlice>,
    op_edit_row: i32,
    op_edit_col: i32,
    op_selected_row: i32,
    op_ensure_row: i32,
    tcal_year: i32,
    tcal_month: i32,
    tcal_cells: ModelRc<SharedString>,
    tcal_today: i32,
    tcal_visible: bool,
    tcalc_expr: SharedString,
    op_cal_year: i32,
    op_cal_month: i32,
    op_cal_cells: ModelRc<SharedString>,
    op_cal_today: i32,
    acc_cal_year: i32,
    acc_cal_month: i32,
    acc_cal_cells: ModelRc<SharedString>,
    acc_cal_today: i32,
    filter_cal_year: i32,
    filter_cal_month: i32,
    filter_cal_cells: ModelRc<SharedString>,
    filter_cal_today: i32,
    report_cal_year: i32,
    report_cal_month: i32,
    report_cal_cells: ModelRc<SharedString>,
    report_cal_today: i32,
    fs_cal_year: i32,
    fs_cal_month: i32,
    fs_cal_cells: ModelRc<SharedString>,
    fs_cal_today: i32,
    tips_visible: bool,
    tips_text: SharedString,
    tips_index: i32,
    tips_total: i32,
}

/// Окно программы: разделяемое состояние свойств.
#[derive(Clone)]
pub struct MainWindow {
    data: Arc<Mutex<Data>>,
    dirty: Arc<Mutex<HashSet<&'static str>>>,
    last_models: Arc<Mutex<Vec<(&'static str, u64)>>>,
}

impl Default for MainWindow {
    fn default() -> Self {
        Self::new()
    }
}

impl MainWindow {
    /// Создаёт окно со значениями по умолчанию (как `MainWindow::new()` в Slint).
    pub fn new() -> Self {
        let data = Data {
            menu_actions: ModelRc::empty(),
            menu_all: ModelRc::empty(),
            menu_height: 0.0,
            submenu_height: 0.0,
            menu_open_id: SharedString::new(),
            menu_submenu_active: false,
            menu_drop_x: 0.0,
            menu_drop_y: 0.0,
            tabs: ModelRc::empty(),
            active_bookmark_group: 0,
            group_dialog_visible: false,
            group_items: ModelRc::empty(),
            group_name: SharedString::new(),
            group_tab_title: SharedString::new(),
            group_tab_idx: -1,
            ops: ModelRc::empty(),
            sort_arrows: ModelRc::new(VecModel::new(vec![SharedString::new(), SharedString::new(), SharedString::new(), SharedString::new(), SharedString::new(), SharedString::new(), SharedString::new(), SharedString::new(), SharedString::new(), SharedString::new(), SharedString::new(), SharedString::new(), SharedString::new()])),
            status: StatusInfo { currency: SharedString::new(), balance: SharedString::new(), op_count: SharedString::new(), filter: SharedString::new() },
            db_title: SharedString::new(),
            accounts: ModelRc::empty(),
            categories: ModelRc::empty(),
            destinations: ModelRc::empty(),
            addresses: ModelRc::empty(),
            currencies: ModelRc::empty(),
            flags: ModelRc::empty(),
            flag_items: ModelRc::empty(),
            parents: ModelRc::empty(),
            templates: ModelRc::empty(),
            op_draft: OpDraft { id: 0, account_id: 0, date: SharedString::new(), sum: SharedString::new(), currency_id: 0, category_id: 0, destination_id: 0, address_id: 0, contents: SharedString::new(), notes: SharedString::new(), periodicity: SharedString::new(), interval: 0, is_income: false, to_account_id: Default::default(), rate: Default::default() },
            op_props_draft: OpPropsDraft { id: 0, periodic: false, period_index: -1, interval: SharedString::new(), mark_seq: false, seq_flag_id: 0, seq_end: false },
            op_props_visible: false,
            op_props_only_tab: -1,
            op_props_active_tab: 0,
            op_props_info_date: SharedString::new(),
            op_props_info_category: SharedString::new(),
            op_props_info_address: SharedString::new(),
            op_props_info_destination: SharedString::new(),
            op_props_flags_checked: ModelRc::empty(),
            op_props_period_index: -1,
            op_props_seq_index: -1,
            account_draft: AccountDraft { id: 0, name: SharedString::new(), currency_id: 0, open_date: SharedString::new(), open_sum: SharedString::new(), parent_id: 0 },
            ref_draft: RefDraft { id: 0, name: SharedString::new(), parent_id: 0, direction: 0 },
            rate_draft: RateDraft { id: 0, date: SharedString::new(), national: SharedString::new(), foreign: SharedString::new() },
            filter_draft: FilterDraft { from: SharedString::new(), to: SharedString::new(), account_id: 0, category_id: 0, destination_id: 0, address_id: 0, flag_id: 0, direction: 0, contents: SharedString::new() },
            filter_category_ids: ModelRc::empty(),
            bookmark_draft: BookmarkDraft { id: 0, name: SharedString::new(), visible: false, sort_mode: 0, apply_filter: false, cols: "11111111111".to_string(), btype: 0 },
            report_draft: ReportSettingsDraft { report_type: 0, period: 0, from: SharedString::new(), to: SharedString::new(), currency_id: 0, include_unconfirmed: false, account_id: 0, category_id: 0, destination_id: 0, address_id: 0, flag_id: 0, direction: Default::default(), sum_from: Default::default(), sum_to: Default::default(), accounts: Default::default(), categories: Default::default(), destinations: Default::default(), addresses: Default::default(), flags: Default::default(), add_new_accounts: Default::default(), layout_split: Default::default(), layout_interval: Default::default(), layout_count: Default::default(), layout_step: Default::default(), chart_dim: Default::default(), chart_period: Default::default() },
            op_flags_checked: ModelRc::empty(),
            op_table_flags_checked: ModelRc::empty(),
            calc_expr: SharedString::new(),
            declaration_draft: DeclarationDraft { period: SharedString::new(), adjust: 0, tax_code: SharedString::new(), oktmo: SharedString::new(), kbk: SharedString::new(), category: SharedString::new(), status: SharedString::new(), lastname: SharedString::new(), firstname: SharedString::new(), middlename: SharedString::new(), inn: SharedString::new(), birth_date: SharedString::new(), doc_code: "21".to_string(), doc_series: SharedString::new(), doc_number: SharedString::new(), doc_date: SharedString::new(), country: "643".to_string(), phone: SharedString::new(), income_sum: SharedString::new(), non_taxable: SharedString::new(), deduction: SharedString::new(), tax_refund: false, return_bik: SharedString::new(), return_account: SharedString::new() },
            declaration_sources_text: SharedString::new(),
            op_dialog_visible: false,
            account_dialog_visible: false,
            ref_dialog_visible: false,
            currency_dialog_visible: false,
            filter_dialog_visible: false,
            bookmark_dialog_visible: false,
            bookmark_add_visible: false,
            bookmark_add_kind: 0,
            report_dialog_visible: false,
            report_viewer_visible: false,
            declaration_dialog_visible: false,
            message_visible: false,
            message_title: SharedString::new(),
            message_text: SharedString::new(),
            ref_kind: "category".to_string(),
            ref_list: ModelRc::empty(),
            ref_parents: ModelRc::empty(),
            ref_selected_idx: 0,
            ref_idx_parent: 0,
            view_tabs_top: true,
            view_tab_icons: true,
            view_toolbar: true,
            view_info: true,
            view_tooltips: true,
            view_big_buttons: false,
            view_bw_buttons: false,
            view_stripes: true,
            submenu_actions: ModelRc::empty(),
            settings_visible: false,
            settings_tab: 0,
            settings_only_tab: -1,
            bm_sort_op: -1,
            settings_rates: false,
            general_settings_visible: false,
            general_settings_tab: 0,
            gen_show_start: true,
            gen_start_kind: 0,
            gen_striped: true,
            gen_color_a: 1,
            gen_color_b: 2,
            gen_sort_within_day: false,
            gen_thousand_sep: true,
            gen_use_debts: false,
            gen_backup_data: false,
            gen_autosave_data: false,
            gen_autosave_idx: 2,
            gen_lang_idx: 0,
            gen_pwd_enabled: false,
            gen_pwd_old: SharedString::new(),
            gen_pwd_new: SharedString::new(),
            gen_pwd_confirm: SharedString::new(),
            gen_confirm_del_op: false,
            gen_confirm_del_list: false,
            gen_confirm_add_bookmark: false,
            gen_confirm_exit: false,
            gen_confirm_save_exit: false,
            gen_msg_periodic: false,
            gen_msg_accrual: false,
            gen_msg_debt_due: false,
            gen_msg_mark_accrual: false,
            gen_msg_mark_idx: -1,
            settings_bookmarks: ModelRc::empty(),
            settings_bookmark_select: -1,
            settings_bookmark_adding: false,
            settings_bookmark_draft: BookmarkDraft { id: 0, name: SharedString::new(), visible: true, sort_mode: 0, apply_filter: false, cols: "11111111111".to_string(), btype: 0 },
            settings_bookmark_cols: ModelRc::new(VecModel::new(vec!["Дата".to_string(), "Категория".to_string(), "Содержание".to_string(), "Адресат".to_string(), "Назначение".to_string(), "Расход".to_string(), "Приход".to_string(), "Баланс".to_string(), "Метки".to_string(), "Примечание".to_string(), "Счет/Карта".to_string(), "Валюта".to_string(), "Рубли".to_string()])),
            settings_bookmark_col_checked: ModelRc::new(VecModel::new(vec![true, true, true, true, true, true, true, true, true, true, true])),
            settings_sections: ModelRc::empty(),
            settings_section_select: -1,
            settings_section_adding: false,
            settings_section_draft: SectionDraft { id: 0, name: SharedString::new() },
            settings_accs: ModelRc::empty(),
            settings_acc_select: -1,
            settings_acc_adding: false,
            settings_acc_draft: AccSettingsDraft { id: 0, name: SharedString::new(), open_date: SharedString::new(), open_sum: SharedString::new(), currency_id: 0, is_card: false, belongs_to: SharedString::new(), notes: SharedString::new(), number: SharedString::new(), bik: SharedString::new(), korr: SharedString::new(), bank: SharedString::new(), accrue: false, rate: SharedString::new(), rate_period: 0, accrue_num: SharedString::new(), accrue_period: 0, accrue_from: SharedString::new(), accrue_to: SharedString::new() },
            settings_acc_idx_currency: -1,
            settings_acc_idx_owner: -1,
            as_cal_year: 0,
            as_cal_month: 0,
            as_cal_cells: ModelRc::empty(),
            as_cal_today: 0,
            settings_cats: ModelRc::empty(),
            settings_cat_select: -1,
            settings_cat_adding: false,
            settings_cat_draft: CatSettingsDraft { id: 0, name: SharedString::new(), sublevel: false, belongs_to: SharedString::new(), notes: SharedString::new(), direction: 0 },
            settings_dests: ModelRc::empty(),
            settings_dest_select: -1,
            settings_dest_adding: false,
            settings_dest_draft: DestSettingsDraft { id: 0, name: SharedString::new(), sublevel: false, belongs_to: SharedString::new(), notes: SharedString::new() },
            settings_addrs: ModelRc::empty(),
            settings_addr_select: -1,
            settings_addr_adding: false,
            settings_addr_req: false,
            settings_addr_draft: AddrSettingsDraft { id: 0, name: SharedString::new(), sublevel: false, belongs_to: SharedString::new(), notes: SharedString::new(), full_name: SharedString::new(), number: SharedString::new(), inn: SharedString::new(), korr: SharedString::new(), bik: SharedString::new(), bank: SharedString::new(), okonh: SharedString::new(), okpo: SharedString::new(), legal_address: SharedString::new(), phone: SharedString::new(), fax: SharedString::new() },
            settings_cur_list: ModelRc::empty(),
            settings_cur_select: -1,
            settings_cur_adding: false,
            settings_cur_draft: CurrencyDraft { id: 0, name: SharedString::new(), iso: SharedString::new(), digits: SharedString::new(), is_national: false, disabled: false, denominate: false, symbol: SharedString::new(), notes: SharedString::new() },
            settings_cur_rates: ModelRc::empty(),
            settings_cur_rate_select: -1,
            settings_cur_rate_loading: false,
            settings_cur_status: SharedString::new(),
            settings_flags: ModelRc::empty(),
            settings_flag_select: -1,
            settings_flag_adding: false,
            settings_flag_draft: FlagSettingsDraft { id: 0, name: SharedString::new(), icon: 0, color: 0, notes: SharedString::new() },
            filter_settings_visible: false,
            filter_settings: FilterSettings { period: 0, from: SharedString::new(), to: SharedString::new(), direction: 0, currency_id: 0, currency_idx: 0, sum_enabled: false, sum_from: SharedString::new(), sum_to: SharedString::new(), list_type: 0, include_accounts: true, include_categories: true, include_destinations: true, include_addresses: true, include_flags: true, exclude_all: false, add_new_accounts: false, sel: SharedString::new() },
            filter_templates: ModelRc::empty(),
            filter_template_idx: -1,
            filter_currencies: ModelRc::empty(),
            filter_currency_idx: 0,
            filter_period_idx: 0,
            filter_list: ModelRc::empty(),
            filter_checked: ModelRc::empty(),
            table_col_date: true,
            table_col_category: true,
            table_col_contents: true,
            table_col_address: true,
            table_col_destination: true,
            table_col_expense: true,
            table_col_income: true,
            table_col_balance: false,
            table_col_currency: true,
            table_col_rub: true,
            table_col_flags: true,
            table_col_notes: true,
            table_col_account: true,
            op_idx_account: 0,
            op_idx_category: 0,
            op_idx_destination: 0,
            op_idx_address: 0,
            op_idx_currency: 0,
            op_idx_period: 0,
            op_transfer_mode: false,
            op_idx_to_account: -1,
            acc_idx_currency: 0,
            acc_idx_parent: 0,
            cur_selected: 0,
            cur_name: SharedString::new(),
            cur_iso: 0,
            cur_digits: 0,
            cur_national: false,
            rates: ModelRc::empty(),
            filter_idx_account: 0,
            filter_idx_category: 0,
            filter_idx_destination: 0,
            filter_idx_address: 0,
            filter_idx_flag: 0,
            filter_idx_direction: 0,
            bookmark_selected_idx: 0,
            report_idx_type: 0,
            report_idx_period: 0,
            report_idx_currency: 0,
            report_idx_account: 0,
            report_idx_category: 0,
            report_idx_destination: 0,
            report_idx_address: 0,
            report_idx_flag: 0,
            report_idx_template: 0,
            report_filter_type: 0,
            report_filter_items: ModelRc::empty(),
            report_filter_checked: ModelRc::empty(),
            report_title: SharedString::new(),
            report_tab: 0,
            report_rows: ModelRc::empty(),
            report_max_value: 100.0,
            report_bars: ModelRc::empty(),
            report_slices: ModelRc::empty(),
            op_edit_row: -1,
            op_edit_col: -1,
            op_selected_row: -1,
            op_ensure_row: -1,
            tcal_year: 0,
            tcal_month: 0,
            tcal_cells: ModelRc::empty(),
            tcal_today: -1,
            tcal_visible: false,
            tcalc_expr: SharedString::new(),
            op_cal_year: 0,
            op_cal_month: 0,
            op_cal_cells: ModelRc::empty(),
            op_cal_today: 0,
            acc_cal_year: 0,
            acc_cal_month: 0,
            acc_cal_cells: ModelRc::empty(),
            acc_cal_today: 0,
            filter_cal_year: 0,
            filter_cal_month: 0,
            filter_cal_cells: ModelRc::empty(),
            filter_cal_today: 0,
            report_cal_year: 0,
            report_cal_month: 0,
            report_cal_cells: ModelRc::empty(),
            report_cal_today: 0,
            fs_cal_year: 0,
            fs_cal_month: 0,
            fs_cal_cells: ModelRc::empty(),
            fs_cal_today: 0,
            tips_visible: false,
            tips_text: SharedString::new(),
            tips_index: 0,
            tips_total: 1,
        };
        Self {
            data: Arc::new(Mutex::new(data)),
            dirty: Arc::new(Mutex::new(HashSet::new())),
            last_models: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Data> {
        self.data.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn mark(&self, key: &'static str) {
        self.dirty.lock().unwrap_or_else(|e| e.into_inner()).insert(key);
    }

    /// Свойство `menu-actions`.
    pub fn get_menu_actions(&self) -> ModelRc<MenuAction> {
        self.lock().menu_actions.clone()
    }

    /// Свойство `menu-all`.
    pub fn get_menu_all(&self) -> ModelRc<MenuAction> {
        self.lock().menu_all.clone()
    }

    /// Свойство `menu-height`.
    pub fn get_menu_height(&self) -> f32 {
        self.lock().menu_height.clone()
    }

    /// Свойство `submenu-height`.
    pub fn get_submenu_height(&self) -> f32 {
        self.lock().submenu_height.clone()
    }

    /// Свойство `menu-open-id`.
    pub fn get_menu_open_id(&self) -> SharedString {
        self.lock().menu_open_id.clone()
    }

    /// Свойство `menu-submenu-active`.
    pub fn get_menu_submenu_active(&self) -> bool {
        self.lock().menu_submenu_active.clone()
    }

    /// Свойство `menu-drop-x`.
    pub fn get_menu_drop_x(&self) -> f32 {
        self.lock().menu_drop_x.clone()
    }

    /// Свойство `menu-drop-y`.
    pub fn get_menu_drop_y(&self) -> f32 {
        self.lock().menu_drop_y.clone()
    }

    /// Свойство `tabs`.
    pub fn get_tabs(&self) -> ModelRc<TabInfo> {
        self.lock().tabs.clone()
    }

    /// Свойство `active-bookmark-group`.
    pub fn get_active_bookmark_group(&self) -> i32 {
        self.lock().active_bookmark_group.clone()
    }

    /// Свойство `group-dialog-visible`.
    pub fn get_group_dialog_visible(&self) -> bool {
        self.lock().group_dialog_visible.clone()
    }

    /// Свойство `group-items`.
    pub fn get_group_items(&self) -> ModelRc<ComboItem> {
        self.lock().group_items.clone()
    }

    /// Свойство `group-name`.
    pub fn get_group_name(&self) -> SharedString {
        self.lock().group_name.clone()
    }

    /// Свойство `group-tab-title`.
    pub fn get_group_tab_title(&self) -> SharedString {
        self.lock().group_tab_title.clone()
    }

    /// Свойство `group-tab-idx`.
    pub fn get_group_tab_idx(&self) -> i32 {
        self.lock().group_tab_idx.clone()
    }

    /// Свойство `ops`.
    pub fn get_ops(&self) -> ModelRc<OperationRow> {
        self.lock().ops.clone()
    }

    /// Свойство `sort-arrows`.
    pub fn get_sort_arrows(&self) -> ModelRc<SharedString> {
        self.lock().sort_arrows.clone()
    }

    /// Свойство `status`.
    pub fn get_status(&self) -> StatusInfo {
        self.lock().status.clone()
    }

    /// Свойство `db-title`.
    pub fn get_db_title(&self) -> SharedString {
        self.lock().db_title.clone()
    }

    /// Свойство `accounts`.
    pub fn get_accounts(&self) -> ModelRc<ComboItem> {
        self.lock().accounts.clone()
    }

    /// Свойство `categories`.
    pub fn get_categories(&self) -> ModelRc<ComboItem> {
        self.lock().categories.clone()
    }

    /// Свойство `destinations`.
    pub fn get_destinations(&self) -> ModelRc<ComboItem> {
        self.lock().destinations.clone()
    }

    /// Свойство `addresses`.
    pub fn get_addresses(&self) -> ModelRc<ComboItem> {
        self.lock().addresses.clone()
    }

    /// Свойство `currencies`.
    pub fn get_currencies(&self) -> ModelRc<ComboItem> {
        self.lock().currencies.clone()
    }

    /// Свойство `flags`.
    pub fn get_flags(&self) -> ModelRc<ComboItem> {
        self.lock().flags.clone()
    }

    /// Свойство `flag-items`.
    pub fn get_flag_items(&self) -> ModelRc<FlagItem> {
        self.lock().flag_items.clone()
    }

    /// Свойство `parents`.
    pub fn get_parents(&self) -> ModelRc<ComboItem> {
        self.lock().parents.clone()
    }

    /// Свойство `templates`.
    pub fn get_templates(&self) -> ModelRc<ComboItem> {
        self.lock().templates.clone()
    }

    /// Свойство `op-draft`.
    pub fn get_op_draft(&self) -> OpDraft {
        self.lock().op_draft.clone()
    }

    /// Свойство `op-props-draft`.
    pub fn get_op_props_draft(&self) -> OpPropsDraft {
        self.lock().op_props_draft.clone()
    }

    /// Свойство `op-props-visible`.
    pub fn get_op_props_visible(&self) -> bool {
        self.lock().op_props_visible.clone()
    }

    /// Свойство `op-props-only-tab`.
    pub fn get_op_props_only_tab(&self) -> i32 {
        self.lock().op_props_only_tab.clone()
    }

    /// Свойство `op-props-active-tab`.
    pub fn get_op_props_active_tab(&self) -> i32 {
        self.lock().op_props_active_tab.clone()
    }

    /// Свойство `op-props-info-date`.
    pub fn get_op_props_info_date(&self) -> SharedString {
        self.lock().op_props_info_date.clone()
    }

    /// Свойство `op-props-info-category`.
    pub fn get_op_props_info_category(&self) -> SharedString {
        self.lock().op_props_info_category.clone()
    }

    /// Свойство `op-props-info-address`.
    pub fn get_op_props_info_address(&self) -> SharedString {
        self.lock().op_props_info_address.clone()
    }

    /// Свойство `op-props-info-destination`.
    pub fn get_op_props_info_destination(&self) -> SharedString {
        self.lock().op_props_info_destination.clone()
    }

    /// Свойство `op-props-flags-checked`.
    pub fn get_op_props_flags_checked(&self) -> ModelRc<bool> {
        self.lock().op_props_flags_checked.clone()
    }

    /// Свойство `op-props-period-index`.
    pub fn get_op_props_period_index(&self) -> i32 {
        self.lock().op_props_period_index.clone()
    }

    /// Свойство `op-props-seq-index`.
    pub fn get_op_props_seq_index(&self) -> i32 {
        self.lock().op_props_seq_index.clone()
    }

    /// Свойство `account-draft`.
    pub fn get_account_draft(&self) -> AccountDraft {
        self.lock().account_draft.clone()
    }

    /// Свойство `ref-draft`.
    pub fn get_ref_draft(&self) -> RefDraft {
        self.lock().ref_draft.clone()
    }

    /// Свойство `rate-draft`.
    pub fn get_rate_draft(&self) -> RateDraft {
        self.lock().rate_draft.clone()
    }

    /// Свойство `filter-draft`.
    pub fn get_filter_draft(&self) -> FilterDraft {
        self.lock().filter_draft.clone()
    }

    /// Свойство `filter-category-ids`.
    pub fn get_filter_category_ids(&self) -> ModelRc<i32> {
        self.lock().filter_category_ids.clone()
    }

    /// Свойство `bookmark-draft`.
    pub fn get_bookmark_draft(&self) -> BookmarkDraft {
        self.lock().bookmark_draft.clone()
    }

    /// Свойство `report-draft`.
    pub fn get_report_draft(&self) -> ReportSettingsDraft {
        self.lock().report_draft.clone()
    }

    /// Свойство `op-flags-checked`.
    pub fn get_op_flags_checked(&self) -> ModelRc<bool> {
        self.lock().op_flags_checked.clone()
    }

    /// Свойство `op-table-flags-checked`.
    pub fn get_op_table_flags_checked(&self) -> ModelRc<bool> {
        self.lock().op_table_flags_checked.clone()
    }

    /// Свойство `calc-expr`.
    pub fn get_calc_expr(&self) -> SharedString {
        self.lock().calc_expr.clone()
    }

    /// Свойство `declaration-draft`.
    pub fn get_declaration_draft(&self) -> DeclarationDraft {
        self.lock().declaration_draft.clone()
    }

    /// Свойство `declaration-sources-text`.
    pub fn get_declaration_sources_text(&self) -> SharedString {
        self.lock().declaration_sources_text.clone()
    }

    /// Свойство `op-dialog-visible`.
    pub fn get_op_dialog_visible(&self) -> bool {
        self.lock().op_dialog_visible.clone()
    }

    /// Свойство `account-dialog-visible`.
    pub fn get_account_dialog_visible(&self) -> bool {
        self.lock().account_dialog_visible.clone()
    }

    /// Свойство `ref-dialog-visible`.
    pub fn get_ref_dialog_visible(&self) -> bool {
        self.lock().ref_dialog_visible.clone()
    }

    /// Свойство `currency-dialog-visible`.
    pub fn get_currency_dialog_visible(&self) -> bool {
        self.lock().currency_dialog_visible.clone()
    }

    /// Свойство `filter-dialog-visible`.
    pub fn get_filter_dialog_visible(&self) -> bool {
        self.lock().filter_dialog_visible.clone()
    }

    /// Свойство `bookmark-dialog-visible`.
    pub fn get_bookmark_dialog_visible(&self) -> bool {
        self.lock().bookmark_dialog_visible.clone()
    }

    /// Свойство `bookmark-add-visible`.
    pub fn get_bookmark_add_visible(&self) -> bool {
        self.lock().bookmark_add_visible.clone()
    }

    /// Свойство `bookmark-add-kind`.
    pub fn get_bookmark_add_kind(&self) -> i32 {
        self.lock().bookmark_add_kind.clone()
    }

    /// Свойство `report-dialog-visible`.
    pub fn get_report_dialog_visible(&self) -> bool {
        self.lock().report_dialog_visible.clone()
    }

    /// Свойство `report-viewer-visible`.
    pub fn get_report_viewer_visible(&self) -> bool {
        self.lock().report_viewer_visible.clone()
    }

    /// Свойство `declaration-dialog-visible`.
    pub fn get_declaration_dialog_visible(&self) -> bool {
        self.lock().declaration_dialog_visible.clone()
    }

    /// Свойство `message-visible`.
    pub fn get_message_visible(&self) -> bool {
        self.lock().message_visible.clone()
    }

    /// Свойство `message-title`.
    pub fn get_message_title(&self) -> SharedString {
        self.lock().message_title.clone()
    }

    /// Свойство `message-text`.
    pub fn get_message_text(&self) -> SharedString {
        self.lock().message_text.clone()
    }

    /// Свойство `ref-kind`.
    pub fn get_ref_kind(&self) -> SharedString {
        self.lock().ref_kind.clone()
    }

    /// Свойство `ref-list`.
    pub fn get_ref_list(&self) -> ModelRc<RefRow> {
        self.lock().ref_list.clone()
    }

    /// Свойство `ref-parents`.
    pub fn get_ref_parents(&self) -> ModelRc<ComboItem> {
        self.lock().ref_parents.clone()
    }

    /// Свойство `ref-selected-idx`.
    pub fn get_ref_selected_idx(&self) -> i32 {
        self.lock().ref_selected_idx.clone()
    }

    /// Свойство `ref-idx-parent`.
    pub fn get_ref_idx_parent(&self) -> i32 {
        self.lock().ref_idx_parent.clone()
    }

    /// Свойство `view-tabs-top`.
    pub fn get_view_tabs_top(&self) -> bool {
        self.lock().view_tabs_top.clone()
    }

    /// Свойство `view-tab-icons`.
    pub fn get_view_tab_icons(&self) -> bool {
        self.lock().view_tab_icons.clone()
    }

    /// Свойство `view-toolbar`.
    pub fn get_view_toolbar(&self) -> bool {
        self.lock().view_toolbar.clone()
    }

    /// Свойство `view-info`.
    pub fn get_view_info(&self) -> bool {
        self.lock().view_info.clone()
    }

    /// Свойство `view-tooltips`.
    pub fn get_view_tooltips(&self) -> bool {
        self.lock().view_tooltips.clone()
    }

    /// Свойство `view-big-buttons`.
    pub fn get_view_big_buttons(&self) -> bool {
        self.lock().view_big_buttons.clone()
    }

    /// Свойство `view-bw-buttons`.
    pub fn get_view_bw_buttons(&self) -> bool {
        self.lock().view_bw_buttons.clone()
    }

    /// Свойство `view-stripes`.
    pub fn get_view_stripes(&self) -> bool {
        self.lock().view_stripes.clone()
    }

    /// Свойство `submenu-actions`.
    pub fn get_submenu_actions(&self) -> ModelRc<MenuAction> {
        self.lock().submenu_actions.clone()
    }

    /// Свойство `settings-visible`.
    pub fn get_settings_visible(&self) -> bool {
        self.lock().settings_visible.clone()
    }

    /// Свойство `settings-tab`.
    pub fn get_settings_tab(&self) -> i32 {
        self.lock().settings_tab.clone()
    }

    /// Свойство `settings-only-tab`.
    pub fn get_settings_only_tab(&self) -> i32 {
        self.lock().settings_only_tab.clone()
    }

    /// Свойство `bm-sort-op`.
    pub fn get_bm_sort_op(&self) -> i32 {
        self.lock().bm_sort_op.clone()
    }

    /// Свойство `settings-rates`.
    pub fn get_settings_rates(&self) -> bool {
        self.lock().settings_rates.clone()
    }

    /// Свойство `general-settings-visible`.
    pub fn get_general_settings_visible(&self) -> bool {
        self.lock().general_settings_visible.clone()
    }

    /// Свойство `general-settings-tab`.
    pub fn get_general_settings_tab(&self) -> i32 {
        self.lock().general_settings_tab.clone()
    }

    /// Свойство `gen-show-start`.
    pub fn get_gen_show_start(&self) -> bool {
        self.lock().gen_show_start.clone()
    }

    /// Свойство `gen-start-kind`.
    pub fn get_gen_start_kind(&self) -> i32 {
        self.lock().gen_start_kind.clone()
    }

    /// Свойство `gen-striped`.
    pub fn get_gen_striped(&self) -> bool {
        self.lock().gen_striped.clone()
    }

    /// Свойство `gen-color-a`.
    pub fn get_gen_color_a(&self) -> i32 {
        self.lock().gen_color_a.clone()
    }

    /// Свойство `gen-color-b`.
    pub fn get_gen_color_b(&self) -> i32 {
        self.lock().gen_color_b.clone()
    }

    /// Свойство `gen-sort-within-day`.
    pub fn get_gen_sort_within_day(&self) -> bool {
        self.lock().gen_sort_within_day.clone()
    }

    /// Свойство `gen-thousand-sep`.
    pub fn get_gen_thousand_sep(&self) -> bool {
        self.lock().gen_thousand_sep.clone()
    }

    /// Свойство `gen-use-debts`.
    pub fn get_gen_use_debts(&self) -> bool {
        self.lock().gen_use_debts.clone()
    }

    /// Свойство `gen-backup-data`.
    pub fn get_gen_backup_data(&self) -> bool {
        self.lock().gen_backup_data.clone()
    }

    /// Свойство `gen-autosave-data`.
    pub fn get_gen_autosave_data(&self) -> bool {
        self.lock().gen_autosave_data.clone()
    }

    /// Свойство `gen-autosave-idx`.
    pub fn get_gen_autosave_idx(&self) -> i32 {
        self.lock().gen_autosave_idx.clone()
    }

    /// Свойство `gen-lang-idx`.
    pub fn get_gen_lang_idx(&self) -> i32 {
        self.lock().gen_lang_idx.clone()
    }

    /// Свойство `gen-pwd-enabled`.
    pub fn get_gen_pwd_enabled(&self) -> bool {
        self.lock().gen_pwd_enabled.clone()
    }

    /// Свойство `gen-pwd-old`.
    pub fn get_gen_pwd_old(&self) -> SharedString {
        self.lock().gen_pwd_old.clone()
    }

    /// Свойство `gen-pwd-new`.
    pub fn get_gen_pwd_new(&self) -> SharedString {
        self.lock().gen_pwd_new.clone()
    }

    /// Свойство `gen-pwd-confirm`.
    pub fn get_gen_pwd_confirm(&self) -> SharedString {
        self.lock().gen_pwd_confirm.clone()
    }

    /// Свойство `gen-confirm-del-op`.
    pub fn get_gen_confirm_del_op(&self) -> bool {
        self.lock().gen_confirm_del_op.clone()
    }

    /// Свойство `gen-confirm-del-list`.
    pub fn get_gen_confirm_del_list(&self) -> bool {
        self.lock().gen_confirm_del_list.clone()
    }

    /// Свойство `gen-confirm-add-bookmark`.
    pub fn get_gen_confirm_add_bookmark(&self) -> bool {
        self.lock().gen_confirm_add_bookmark.clone()
    }

    /// Свойство `gen-confirm-exit`.
    pub fn get_gen_confirm_exit(&self) -> bool {
        self.lock().gen_confirm_exit.clone()
    }

    /// Свойство `gen-confirm-save-exit`.
    pub fn get_gen_confirm_save_exit(&self) -> bool {
        self.lock().gen_confirm_save_exit.clone()
    }

    /// Свойство `gen-msg-periodic`.
    pub fn get_gen_msg_periodic(&self) -> bool {
        self.lock().gen_msg_periodic.clone()
    }

    /// Свойство `gen-msg-accrual`.
    pub fn get_gen_msg_accrual(&self) -> bool {
        self.lock().gen_msg_accrual.clone()
    }

    /// Свойство `gen-msg-debt-due`.
    pub fn get_gen_msg_debt_due(&self) -> bool {
        self.lock().gen_msg_debt_due.clone()
    }

    /// Свойство `gen-msg-mark-accrual`.
    pub fn get_gen_msg_mark_accrual(&self) -> bool {
        self.lock().gen_msg_mark_accrual.clone()
    }

    /// Свойство `gen-msg-mark-idx`.
    pub fn get_gen_msg_mark_idx(&self) -> i32 {
        self.lock().gen_msg_mark_idx.clone()
    }

    /// Свойство `settings-bookmarks`.
    pub fn get_settings_bookmarks(&self) -> ModelRc<ComboItem> {
        self.lock().settings_bookmarks.clone()
    }

    /// Свойство `settings-bookmark-select`.
    pub fn get_settings_bookmark_select(&self) -> i32 {
        self.lock().settings_bookmark_select.clone()
    }

    /// Свойство `settings-bookmark-adding`.
    pub fn get_settings_bookmark_adding(&self) -> bool {
        self.lock().settings_bookmark_adding.clone()
    }

    /// Свойство `settings-bookmark-draft`.
    pub fn get_settings_bookmark_draft(&self) -> BookmarkDraft {
        self.lock().settings_bookmark_draft.clone()
    }

    /// Свойство `settings-bookmark-cols`.
    pub fn get_settings_bookmark_cols(&self) -> ModelRc<SharedString> {
        self.lock().settings_bookmark_cols.clone()
    }

    /// Свойство `settings-bookmark-col-checked`.
    pub fn get_settings_bookmark_col_checked(&self) -> ModelRc<bool> {
        self.lock().settings_bookmark_col_checked.clone()
    }

    /// Свойство `settings-sections`.
    pub fn get_settings_sections(&self) -> ModelRc<ComboItem> {
        self.lock().settings_sections.clone()
    }

    /// Свойство `settings-section-select`.
    pub fn get_settings_section_select(&self) -> i32 {
        self.lock().settings_section_select.clone()
    }

    /// Свойство `settings-section-adding`.
    pub fn get_settings_section_adding(&self) -> bool {
        self.lock().settings_section_adding.clone()
    }

    /// Свойство `settings-section-draft`.
    pub fn get_settings_section_draft(&self) -> SectionDraft {
        self.lock().settings_section_draft.clone()
    }

    /// Свойство `settings-accs`.
    pub fn get_settings_accs(&self) -> ModelRc<ComboItem> {
        self.lock().settings_accs.clone()
    }

    /// Свойство `settings-acc-select`.
    pub fn get_settings_acc_select(&self) -> i32 {
        self.lock().settings_acc_select.clone()
    }

    /// Свойство `settings-acc-adding`.
    pub fn get_settings_acc_adding(&self) -> bool {
        self.lock().settings_acc_adding.clone()
    }

    /// Свойство `settings-acc-draft`.
    pub fn get_settings_acc_draft(&self) -> AccSettingsDraft {
        self.lock().settings_acc_draft.clone()
    }

    /// Свойство `settings-acc-idx-currency`.
    pub fn get_settings_acc_idx_currency(&self) -> i32 {
        self.lock().settings_acc_idx_currency.clone()
    }

    /// Свойство `settings-acc-idx-owner`.
    pub fn get_settings_acc_idx_owner(&self) -> i32 {
        self.lock().settings_acc_idx_owner.clone()
    }

    /// Свойство `as-cal-year`.
    pub fn get_as_cal_year(&self) -> i32 {
        self.lock().as_cal_year.clone()
    }

    /// Свойство `as-cal-month`.
    pub fn get_as_cal_month(&self) -> i32 {
        self.lock().as_cal_month.clone()
    }

    /// Свойство `as-cal-cells`.
    pub fn get_as_cal_cells(&self) -> ModelRc<SharedString> {
        self.lock().as_cal_cells.clone()
    }

    /// Свойство `as-cal-today`.
    pub fn get_as_cal_today(&self) -> i32 {
        self.lock().as_cal_today.clone()
    }

    /// Свойство `settings-cats`.
    pub fn get_settings_cats(&self) -> ModelRc<ComboItem> {
        self.lock().settings_cats.clone()
    }

    /// Свойство `settings-cat-select`.
    pub fn get_settings_cat_select(&self) -> i32 {
        self.lock().settings_cat_select.clone()
    }

    /// Свойство `settings-cat-adding`.
    pub fn get_settings_cat_adding(&self) -> bool {
        self.lock().settings_cat_adding.clone()
    }

    /// Свойство `settings-cat-draft`.
    pub fn get_settings_cat_draft(&self) -> CatSettingsDraft {
        self.lock().settings_cat_draft.clone()
    }

    /// Свойство `settings-dests`.
    pub fn get_settings_dests(&self) -> ModelRc<ComboItem> {
        self.lock().settings_dests.clone()
    }

    /// Свойство `settings-dest-select`.
    pub fn get_settings_dest_select(&self) -> i32 {
        self.lock().settings_dest_select.clone()
    }

    /// Свойство `settings-dest-adding`.
    pub fn get_settings_dest_adding(&self) -> bool {
        self.lock().settings_dest_adding.clone()
    }

    /// Свойство `settings-dest-draft`.
    pub fn get_settings_dest_draft(&self) -> DestSettingsDraft {
        self.lock().settings_dest_draft.clone()
    }

    /// Свойство `settings-addrs`.
    pub fn get_settings_addrs(&self) -> ModelRc<ComboItem> {
        self.lock().settings_addrs.clone()
    }

    /// Свойство `settings-addr-select`.
    pub fn get_settings_addr_select(&self) -> i32 {
        self.lock().settings_addr_select.clone()
    }

    /// Свойство `settings-addr-adding`.
    pub fn get_settings_addr_adding(&self) -> bool {
        self.lock().settings_addr_adding.clone()
    }

    /// Свойство `settings-addr-req`.
    pub fn get_settings_addr_req(&self) -> bool {
        self.lock().settings_addr_req.clone()
    }

    /// Свойство `settings-addr-draft`.
    pub fn get_settings_addr_draft(&self) -> AddrSettingsDraft {
        self.lock().settings_addr_draft.clone()
    }

    /// Свойство `settings-cur-list`.
    pub fn get_settings_cur_list(&self) -> ModelRc<ComboItem> {
        self.lock().settings_cur_list.clone()
    }

    /// Свойство `settings-cur-select`.
    pub fn get_settings_cur_select(&self) -> i32 {
        self.lock().settings_cur_select.clone()
    }

    /// Свойство `settings-cur-adding`.
    pub fn get_settings_cur_adding(&self) -> bool {
        self.lock().settings_cur_adding.clone()
    }

    /// Свойство `settings-cur-draft`.
    pub fn get_settings_cur_draft(&self) -> CurrencyDraft {
        self.lock().settings_cur_draft.clone()
    }

    /// Свойство `settings-cur-rates`.
    pub fn get_settings_cur_rates(&self) -> ModelRc<CurRateRow> {
        self.lock().settings_cur_rates.clone()
    }

    /// Свойство `settings-cur-rate-select`.
    pub fn get_settings_cur_rate_select(&self) -> i32 {
        self.lock().settings_cur_rate_select.clone()
    }

    /// Свойство `settings-cur-rate-loading`.
    pub fn get_settings_cur_rate_loading(&self) -> bool {
        self.lock().settings_cur_rate_loading.clone()
    }

    /// Свойство `settings-cur-status`.
    pub fn get_settings_cur_status(&self) -> SharedString {
        self.lock().settings_cur_status.clone()
    }

    /// Свойство `settings-flags`.
    pub fn get_settings_flags(&self) -> ModelRc<ComboItem> {
        self.lock().settings_flags.clone()
    }

    /// Свойство `settings-flag-select`.
    pub fn get_settings_flag_select(&self) -> i32 {
        self.lock().settings_flag_select.clone()
    }

    /// Свойство `settings-flag-adding`.
    pub fn get_settings_flag_adding(&self) -> bool {
        self.lock().settings_flag_adding.clone()
    }

    /// Свойство `settings-flag-draft`.
    pub fn get_settings_flag_draft(&self) -> FlagSettingsDraft {
        self.lock().settings_flag_draft.clone()
    }

    /// Свойство `filter-settings-visible`.
    pub fn get_filter_settings_visible(&self) -> bool {
        self.lock().filter_settings_visible.clone()
    }

    /// Свойство `filter-settings`.
    pub fn get_filter_settings(&self) -> FilterSettings {
        self.lock().filter_settings.clone()
    }

    /// Свойство `filter-templates`.
    pub fn get_filter_templates(&self) -> ModelRc<ComboItem> {
        self.lock().filter_templates.clone()
    }

    /// Свойство `filter-template-idx`.
    pub fn get_filter_template_idx(&self) -> i32 {
        self.lock().filter_template_idx.clone()
    }

    /// Свойство `filter-currencies`.
    pub fn get_filter_currencies(&self) -> ModelRc<ComboItem> {
        self.lock().filter_currencies.clone()
    }

    /// Свойство `filter-currency-idx`.
    pub fn get_filter_currency_idx(&self) -> i32 {
        self.lock().filter_currency_idx.clone()
    }

    /// Свойство `filter-period-idx`.
    pub fn get_filter_period_idx(&self) -> i32 {
        self.lock().filter_period_idx.clone()
    }

    /// Свойство `filter-list`.
    pub fn get_filter_list(&self) -> ModelRc<ComboItem> {
        self.lock().filter_list.clone()
    }

    /// Свойство `filter-checked`.
    pub fn get_filter_checked(&self) -> ModelRc<bool> {
        self.lock().filter_checked.clone()
    }

    /// Свойство `table-col-date`.
    pub fn get_table_col_date(&self) -> bool {
        self.lock().table_col_date.clone()
    }

    /// Свойство `table-col-category`.
    pub fn get_table_col_category(&self) -> bool {
        self.lock().table_col_category.clone()
    }

    /// Свойство `table-col-contents`.
    pub fn get_table_col_contents(&self) -> bool {
        self.lock().table_col_contents.clone()
    }

    /// Свойство `table-col-address`.
    pub fn get_table_col_address(&self) -> bool {
        self.lock().table_col_address.clone()
    }

    /// Свойство `table-col-destination`.
    pub fn get_table_col_destination(&self) -> bool {
        self.lock().table_col_destination.clone()
    }

    /// Свойство `table-col-expense`.
    pub fn get_table_col_expense(&self) -> bool {
        self.lock().table_col_expense.clone()
    }

    /// Свойство `table-col-income`.
    pub fn get_table_col_income(&self) -> bool {
        self.lock().table_col_income.clone()
    }

    /// Свойство `table-col-balance`.
    pub fn get_table_col_balance(&self) -> bool {
        self.lock().table_col_balance.clone()
    }

    /// Свойство `table-col-currency`.
    pub fn get_table_col_currency(&self) -> bool {
        self.lock().table_col_currency.clone()
    }

    /// Свойство `table-col-rub`.
    pub fn get_table_col_rub(&self) -> bool {
        self.lock().table_col_rub.clone()
    }

    /// Свойство `table-col-flags`.
    pub fn get_table_col_flags(&self) -> bool {
        self.lock().table_col_flags.clone()
    }

    /// Свойство `table-col-notes`.
    pub fn get_table_col_notes(&self) -> bool {
        self.lock().table_col_notes.clone()
    }

    /// Свойство `table-col-account`.
    pub fn get_table_col_account(&self) -> bool {
        self.lock().table_col_account.clone()
    }

    /// Свойство `op-idx-account`.
    pub fn get_op_idx_account(&self) -> i32 {
        self.lock().op_idx_account.clone()
    }

    /// Свойство `op-idx-category`.
    pub fn get_op_idx_category(&self) -> i32 {
        self.lock().op_idx_category.clone()
    }

    /// Свойство `op-idx-destination`.
    pub fn get_op_idx_destination(&self) -> i32 {
        self.lock().op_idx_destination.clone()
    }

    /// Свойство `op-idx-address`.
    pub fn get_op_idx_address(&self) -> i32 {
        self.lock().op_idx_address.clone()
    }

    /// Свойство `op-idx-currency`.
    pub fn get_op_idx_currency(&self) -> i32 {
        self.lock().op_idx_currency.clone()
    }

    /// Свойство `op-idx-period`.
    pub fn get_op_idx_period(&self) -> i32 {
        self.lock().op_idx_period.clone()
    }

    /// Свойство `op-transfer-mode`.
    pub fn get_op_transfer_mode(&self) -> bool {
        self.lock().op_transfer_mode.clone()
    }

    /// Свойство `op-idx-to-account`.
    pub fn get_op_idx_to_account(&self) -> i32 {
        self.lock().op_idx_to_account.clone()
    }

    /// Свойство `acc-idx-currency`.
    pub fn get_acc_idx_currency(&self) -> i32 {
        self.lock().acc_idx_currency.clone()
    }

    /// Свойство `acc-idx-parent`.
    pub fn get_acc_idx_parent(&self) -> i32 {
        self.lock().acc_idx_parent.clone()
    }

    /// Свойство `cur-selected`.
    pub fn get_cur_selected(&self) -> i32 {
        self.lock().cur_selected.clone()
    }

    /// Свойство `cur-name`.
    pub fn get_cur_name(&self) -> SharedString {
        self.lock().cur_name.clone()
    }

    /// Свойство `cur-iso`.
    pub fn get_cur_iso(&self) -> i32 {
        self.lock().cur_iso.clone()
    }

    /// Свойство `cur-digits`.
    pub fn get_cur_digits(&self) -> i32 {
        self.lock().cur_digits.clone()
    }

    /// Свойство `cur-national`.
    pub fn get_cur_national(&self) -> bool {
        self.lock().cur_national.clone()
    }

    /// Свойство `rates`.
    pub fn get_rates(&self) -> ModelRc<RateDraft> {
        self.lock().rates.clone()
    }

    /// Свойство `filter-idx-account`.
    pub fn get_filter_idx_account(&self) -> i32 {
        self.lock().filter_idx_account.clone()
    }

    /// Свойство `filter-idx-category`.
    pub fn get_filter_idx_category(&self) -> i32 {
        self.lock().filter_idx_category.clone()
    }

    /// Свойство `filter-idx-destination`.
    pub fn get_filter_idx_destination(&self) -> i32 {
        self.lock().filter_idx_destination.clone()
    }

    /// Свойство `filter-idx-address`.
    pub fn get_filter_idx_address(&self) -> i32 {
        self.lock().filter_idx_address.clone()
    }

    /// Свойство `filter-idx-flag`.
    pub fn get_filter_idx_flag(&self) -> i32 {
        self.lock().filter_idx_flag.clone()
    }

    /// Свойство `filter-idx-direction`.
    pub fn get_filter_idx_direction(&self) -> i32 {
        self.lock().filter_idx_direction.clone()
    }

    /// Свойство `bookmark-selected-idx`.
    pub fn get_bookmark_selected_idx(&self) -> i32 {
        self.lock().bookmark_selected_idx.clone()
    }

    /// Свойство `report-idx-type`.
    pub fn get_report_idx_type(&self) -> i32 {
        self.lock().report_idx_type.clone()
    }

    /// Свойство `report-idx-period`.
    pub fn get_report_idx_period(&self) -> i32 {
        self.lock().report_idx_period.clone()
    }

    /// Свойство `report-idx-currency`.
    pub fn get_report_idx_currency(&self) -> i32 {
        self.lock().report_idx_currency.clone()
    }

    /// Свойство `report-idx-account`.
    pub fn get_report_idx_account(&self) -> i32 {
        self.lock().report_idx_account.clone()
    }

    /// Свойство `report-idx-category`.
    pub fn get_report_idx_category(&self) -> i32 {
        self.lock().report_idx_category.clone()
    }

    /// Свойство `report-idx-destination`.
    pub fn get_report_idx_destination(&self) -> i32 {
        self.lock().report_idx_destination.clone()
    }

    /// Свойство `report-idx-address`.
    pub fn get_report_idx_address(&self) -> i32 {
        self.lock().report_idx_address.clone()
    }

    /// Свойство `report-idx-flag`.
    pub fn get_report_idx_flag(&self) -> i32 {
        self.lock().report_idx_flag.clone()
    }

    /// Свойство `report-idx-template`.
    pub fn get_report_idx_template(&self) -> i32 {
        self.lock().report_idx_template.clone()
    }

    /// Свойство `report-filter-type`.
    pub fn get_report_filter_type(&self) -> i32 {
        self.lock().report_filter_type.clone()
    }

    /// Свойство `report-filter-items`.
    pub fn get_report_filter_items(&self) -> ModelRc<ComboItem> {
        self.lock().report_filter_items.clone()
    }

    /// Свойство `report-filter-checked`.
    pub fn get_report_filter_checked(&self) -> ModelRc<bool> {
        self.lock().report_filter_checked.clone()
    }

    /// Свойство `report-title`.
    pub fn get_report_title(&self) -> SharedString {
        self.lock().report_title.clone()
    }

    /// Свойство `report-tab`.
    pub fn get_report_tab(&self) -> i32 {
        self.lock().report_tab.clone()
    }

    /// Свойство `report-rows`.
    pub fn get_report_rows(&self) -> ModelRc<ReportRow> {
        self.lock().report_rows.clone()
    }

    /// Свойство `report-max-value`.
    pub fn get_report_max_value(&self) -> f32 {
        self.lock().report_max_value.clone()
    }

    /// Свойство `report-bars`.
    pub fn get_report_bars(&self) -> ModelRc<ChartBar> {
        self.lock().report_bars.clone()
    }

    /// Свойство `report-slices`.
    pub fn get_report_slices(&self) -> ModelRc<ChartSlice> {
        self.lock().report_slices.clone()
    }

    /// Свойство `op-edit-row`.
    pub fn get_op_edit_row(&self) -> i32 {
        self.lock().op_edit_row.clone()
    }

    /// Свойство `op-edit-col`.
    pub fn get_op_edit_col(&self) -> i32 {
        self.lock().op_edit_col.clone()
    }

    /// Свойство `op-selected-row`.
    pub fn get_op_selected_row(&self) -> i32 {
        self.lock().op_selected_row.clone()
    }

    /// Свойство `op-ensure-row`.
    pub fn get_op_ensure_row(&self) -> i32 {
        self.lock().op_ensure_row.clone()
    }

    /// Свойство `tcal-year`.
    pub fn get_tcal_year(&self) -> i32 {
        self.lock().tcal_year.clone()
    }

    /// Свойство `tcal-month`.
    pub fn get_tcal_month(&self) -> i32 {
        self.lock().tcal_month.clone()
    }

    /// Свойство `tcal-cells`.
    pub fn get_tcal_cells(&self) -> ModelRc<SharedString> {
        self.lock().tcal_cells.clone()
    }

    /// Свойство `tcal-today`.
    pub fn get_tcal_today(&self) -> i32 {
        self.lock().tcal_today.clone()
    }

    /// Свойство `tcal-visible`.
    pub fn get_tcal_visible(&self) -> bool {
        self.lock().tcal_visible.clone()
    }

    /// Свойство `tcalc-expr`.
    pub fn get_tcalc_expr(&self) -> SharedString {
        self.lock().tcalc_expr.clone()
    }

    /// Свойство `op-cal-year`.
    pub fn get_op_cal_year(&self) -> i32 {
        self.lock().op_cal_year.clone()
    }

    /// Свойство `op-cal-month`.
    pub fn get_op_cal_month(&self) -> i32 {
        self.lock().op_cal_month.clone()
    }

    /// Свойство `op-cal-cells`.
    pub fn get_op_cal_cells(&self) -> ModelRc<SharedString> {
        self.lock().op_cal_cells.clone()
    }

    /// Свойство `op-cal-today`.
    pub fn get_op_cal_today(&self) -> i32 {
        self.lock().op_cal_today.clone()
    }

    /// Свойство `acc-cal-year`.
    pub fn get_acc_cal_year(&self) -> i32 {
        self.lock().acc_cal_year.clone()
    }

    /// Свойство `acc-cal-month`.
    pub fn get_acc_cal_month(&self) -> i32 {
        self.lock().acc_cal_month.clone()
    }

    /// Свойство `acc-cal-cells`.
    pub fn get_acc_cal_cells(&self) -> ModelRc<SharedString> {
        self.lock().acc_cal_cells.clone()
    }

    /// Свойство `acc-cal-today`.
    pub fn get_acc_cal_today(&self) -> i32 {
        self.lock().acc_cal_today.clone()
    }

    /// Свойство `filter-cal-year`.
    pub fn get_filter_cal_year(&self) -> i32 {
        self.lock().filter_cal_year.clone()
    }

    /// Свойство `filter-cal-month`.
    pub fn get_filter_cal_month(&self) -> i32 {
        self.lock().filter_cal_month.clone()
    }

    /// Свойство `filter-cal-cells`.
    pub fn get_filter_cal_cells(&self) -> ModelRc<SharedString> {
        self.lock().filter_cal_cells.clone()
    }

    /// Свойство `filter-cal-today`.
    pub fn get_filter_cal_today(&self) -> i32 {
        self.lock().filter_cal_today.clone()
    }

    /// Свойство `report-cal-year`.
    pub fn get_report_cal_year(&self) -> i32 {
        self.lock().report_cal_year.clone()
    }

    /// Свойство `report-cal-month`.
    pub fn get_report_cal_month(&self) -> i32 {
        self.lock().report_cal_month.clone()
    }

    /// Свойство `report-cal-cells`.
    pub fn get_report_cal_cells(&self) -> ModelRc<SharedString> {
        self.lock().report_cal_cells.clone()
    }

    /// Свойство `report-cal-today`.
    pub fn get_report_cal_today(&self) -> i32 {
        self.lock().report_cal_today.clone()
    }

    /// Свойство `fs-cal-year`.
    pub fn get_fs_cal_year(&self) -> i32 {
        self.lock().fs_cal_year.clone()
    }

    /// Свойство `fs-cal-month`.
    pub fn get_fs_cal_month(&self) -> i32 {
        self.lock().fs_cal_month.clone()
    }

    /// Свойство `fs-cal-cells`.
    pub fn get_fs_cal_cells(&self) -> ModelRc<SharedString> {
        self.lock().fs_cal_cells.clone()
    }

    /// Свойство `fs-cal-today`.
    pub fn get_fs_cal_today(&self) -> i32 {
        self.lock().fs_cal_today.clone()
    }

    /// Свойство `tips-visible`.
    pub fn get_tips_visible(&self) -> bool {
        self.lock().tips_visible.clone()
    }

    /// Свойство `tips-text`.
    pub fn get_tips_text(&self) -> SharedString {
        self.lock().tips_text.clone()
    }

    /// Свойство `tips-index`.
    pub fn get_tips_index(&self) -> i32 {
        self.lock().tips_index.clone()
    }

    /// Свойство `tips-total`.
    pub fn get_tips_total(&self) -> i32 {
        self.lock().tips_total.clone()
    }

    /// Свойство `menu-actions`.
    pub fn set_menu_actions(&self, value: ModelRc<MenuAction>) {
        {
            let mut data = self.lock();
            if data.menu_actions == value {
                return;
            }
            data.menu_actions = value;
        }
        self.mark("menuActions");
    }

    /// Свойство `menu-all`.
    pub fn set_menu_all(&self, value: ModelRc<MenuAction>) {
        {
            let mut data = self.lock();
            if data.menu_all == value {
                return;
            }
            data.menu_all = value;
        }
        self.mark("menuAll");
    }

    /// Свойство `menu-height`.
    pub fn set_menu_height(&self, value: f32) {
        {
            let mut data = self.lock();
            if data.menu_height == value {
                return;
            }
            data.menu_height = value;
        }
        self.mark("menuHeight");
    }

    /// Свойство `submenu-height`.
    pub fn set_submenu_height(&self, value: f32) {
        {
            let mut data = self.lock();
            if data.submenu_height == value {
                return;
            }
            data.submenu_height = value;
        }
        self.mark("submenuHeight");
    }

    /// Свойство `menu-open-id`.
    pub fn set_menu_open_id(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.menu_open_id == value {
                return;
            }
            data.menu_open_id = value;
        }
        self.mark("menuOpenId");
    }

    /// Свойство `menu-submenu-active`.
    pub fn set_menu_submenu_active(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.menu_submenu_active == value {
                return;
            }
            data.menu_submenu_active = value;
        }
        self.mark("menuSubmenuActive");
    }

    /// Свойство `menu-drop-x`.
    pub fn set_menu_drop_x(&self, value: f32) {
        {
            let mut data = self.lock();
            if data.menu_drop_x == value {
                return;
            }
            data.menu_drop_x = value;
        }
        self.mark("menuDropX");
    }

    /// Свойство `menu-drop-y`.
    pub fn set_menu_drop_y(&self, value: f32) {
        {
            let mut data = self.lock();
            if data.menu_drop_y == value {
                return;
            }
            data.menu_drop_y = value;
        }
        self.mark("menuDropY");
    }

    /// Свойство `tabs`.
    pub fn set_tabs(&self, value: ModelRc<TabInfo>) {
        {
            let mut data = self.lock();
            if data.tabs == value {
                return;
            }
            data.tabs = value;
        }
        self.mark("tabs");
    }

    /// Свойство `active-bookmark-group`.
    pub fn set_active_bookmark_group(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.active_bookmark_group == value {
                return;
            }
            data.active_bookmark_group = value;
        }
        self.mark("activeBookmarkGroup");
    }

    /// Свойство `group-dialog-visible`.
    pub fn set_group_dialog_visible(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.group_dialog_visible == value {
                return;
            }
            data.group_dialog_visible = value;
        }
        self.mark("groupDialogVisible");
    }

    /// Свойство `group-items`.
    pub fn set_group_items(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.group_items == value {
                return;
            }
            data.group_items = value;
        }
        self.mark("groupItems");
    }

    /// Свойство `group-name`.
    pub fn set_group_name(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.group_name == value {
                return;
            }
            data.group_name = value;
        }
        self.mark("groupName");
    }

    /// Свойство `group-tab-title`.
    pub fn set_group_tab_title(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.group_tab_title == value {
                return;
            }
            data.group_tab_title = value;
        }
        self.mark("groupTabTitle");
    }

    /// Свойство `group-tab-idx`.
    pub fn set_group_tab_idx(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.group_tab_idx == value {
                return;
            }
            data.group_tab_idx = value;
        }
        self.mark("groupTabIdx");
    }

    /// Свойство `ops`.
    pub fn set_ops(&self, value: ModelRc<OperationRow>) {
        {
            let mut data = self.lock();
            if data.ops == value {
                return;
            }
            data.ops = value;
        }
        self.mark("ops");
    }

    /// Свойство `sort-arrows`.
    pub fn set_sort_arrows(&self, value: ModelRc<SharedString>) {
        {
            let mut data = self.lock();
            if data.sort_arrows == value {
                return;
            }
            data.sort_arrows = value;
        }
        self.mark("sortArrows");
    }

    /// Свойство `status`.
    pub fn set_status(&self, value: StatusInfo) {
        {
            let mut data = self.lock();
            if data.status == value {
                return;
            }
            data.status = value;
        }
        self.mark("status");
    }

    /// Свойство `db-title`.
    pub fn set_db_title(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.db_title == value {
                return;
            }
            data.db_title = value;
        }
        self.mark("dbTitle");
    }

    /// Свойство `accounts`.
    pub fn set_accounts(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.accounts == value {
                return;
            }
            data.accounts = value;
        }
        self.mark("accounts");
    }

    /// Свойство `categories`.
    pub fn set_categories(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.categories == value {
                return;
            }
            data.categories = value;
        }
        self.mark("categories");
    }

    /// Свойство `destinations`.
    pub fn set_destinations(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.destinations == value {
                return;
            }
            data.destinations = value;
        }
        self.mark("destinations");
    }

    /// Свойство `addresses`.
    pub fn set_addresses(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.addresses == value {
                return;
            }
            data.addresses = value;
        }
        self.mark("addresses");
    }

    /// Свойство `currencies`.
    pub fn set_currencies(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.currencies == value {
                return;
            }
            data.currencies = value;
        }
        self.mark("currencies");
    }

    /// Свойство `flags`.
    pub fn set_flags(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.flags == value {
                return;
            }
            data.flags = value;
        }
        self.mark("flags");
    }

    /// Свойство `flag-items`.
    pub fn set_flag_items(&self, value: ModelRc<FlagItem>) {
        {
            let mut data = self.lock();
            if data.flag_items == value {
                return;
            }
            data.flag_items = value;
        }
        self.mark("flagItems");
    }

    /// Свойство `parents`.
    pub fn set_parents(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.parents == value {
                return;
            }
            data.parents = value;
        }
        self.mark("parents");
    }

    /// Свойство `templates`.
    pub fn set_templates(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.templates == value {
                return;
            }
            data.templates = value;
        }
        self.mark("templates");
    }

    /// Свойство `op-draft`.
    pub fn set_op_draft(&self, value: OpDraft) {
        {
            let mut data = self.lock();
            if data.op_draft == value {
                return;
            }
            data.op_draft = value;
        }
        self.mark("opDraft");
    }

    /// Свойство `op-props-draft`.
    pub fn set_op_props_draft(&self, value: OpPropsDraft) {
        {
            let mut data = self.lock();
            if data.op_props_draft == value {
                return;
            }
            data.op_props_draft = value;
        }
        self.mark("opPropsDraft");
    }

    /// Свойство `op-props-visible`.
    pub fn set_op_props_visible(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.op_props_visible == value {
                return;
            }
            data.op_props_visible = value;
        }
        self.mark("opPropsVisible");
    }

    /// Свойство `op-props-only-tab`.
    pub fn set_op_props_only_tab(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.op_props_only_tab == value {
                return;
            }
            data.op_props_only_tab = value;
        }
        self.mark("opPropsOnlyTab");
    }

    /// Свойство `op-props-active-tab`.
    pub fn set_op_props_active_tab(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.op_props_active_tab == value {
                return;
            }
            data.op_props_active_tab = value;
        }
        self.mark("opPropsActiveTab");
    }

    /// Свойство `op-props-info-date`.
    pub fn set_op_props_info_date(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.op_props_info_date == value {
                return;
            }
            data.op_props_info_date = value;
        }
        self.mark("opPropsInfoDate");
    }

    /// Свойство `op-props-info-category`.
    pub fn set_op_props_info_category(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.op_props_info_category == value {
                return;
            }
            data.op_props_info_category = value;
        }
        self.mark("opPropsInfoCategory");
    }

    /// Свойство `op-props-info-address`.
    pub fn set_op_props_info_address(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.op_props_info_address == value {
                return;
            }
            data.op_props_info_address = value;
        }
        self.mark("opPropsInfoAddress");
    }

    /// Свойство `op-props-info-destination`.
    pub fn set_op_props_info_destination(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.op_props_info_destination == value {
                return;
            }
            data.op_props_info_destination = value;
        }
        self.mark("opPropsInfoDestination");
    }

    /// Свойство `op-props-flags-checked`.
    pub fn set_op_props_flags_checked(&self, value: ModelRc<bool>) {
        {
            let mut data = self.lock();
            if data.op_props_flags_checked == value {
                return;
            }
            data.op_props_flags_checked = value;
        }
        self.mark("opPropsFlagsChecked");
    }

    /// Свойство `op-props-period-index`.
    pub fn set_op_props_period_index(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.op_props_period_index == value {
                return;
            }
            data.op_props_period_index = value;
        }
        self.mark("opPropsPeriodIndex");
    }

    /// Свойство `op-props-seq-index`.
    pub fn set_op_props_seq_index(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.op_props_seq_index == value {
                return;
            }
            data.op_props_seq_index = value;
        }
        self.mark("opPropsSeqIndex");
    }

    /// Свойство `account-draft`.
    pub fn set_account_draft(&self, value: AccountDraft) {
        {
            let mut data = self.lock();
            if data.account_draft == value {
                return;
            }
            data.account_draft = value;
        }
        self.mark("accountDraft");
    }

    /// Свойство `ref-draft`.
    pub fn set_ref_draft(&self, value: RefDraft) {
        {
            let mut data = self.lock();
            if data.ref_draft == value {
                return;
            }
            data.ref_draft = value;
        }
        self.mark("refDraft");
    }

    /// Свойство `rate-draft`.
    pub fn set_rate_draft(&self, value: RateDraft) {
        {
            let mut data = self.lock();
            if data.rate_draft == value {
                return;
            }
            data.rate_draft = value;
        }
        self.mark("rateDraft");
    }

    /// Свойство `filter-draft`.
    pub fn set_filter_draft(&self, value: FilterDraft) {
        {
            let mut data = self.lock();
            if data.filter_draft == value {
                return;
            }
            data.filter_draft = value;
        }
        self.mark("filterDraft");
    }

    /// Свойство `filter-category-ids`.
    pub fn set_filter_category_ids(&self, value: ModelRc<i32>) {
        {
            let mut data = self.lock();
            if data.filter_category_ids == value {
                return;
            }
            data.filter_category_ids = value;
        }
        self.mark("filterCategoryIds");
    }

    /// Свойство `bookmark-draft`.
    pub fn set_bookmark_draft(&self, value: BookmarkDraft) {
        {
            let mut data = self.lock();
            if data.bookmark_draft == value {
                return;
            }
            data.bookmark_draft = value;
        }
        self.mark("bookmarkDraft");
    }

    /// Свойство `report-draft`.
    pub fn set_report_draft(&self, value: ReportSettingsDraft) {
        {
            let mut data = self.lock();
            if data.report_draft == value {
                return;
            }
            data.report_draft = value;
        }
        self.mark("reportDraft");
    }

    /// Свойство `op-flags-checked`.
    pub fn set_op_flags_checked(&self, value: ModelRc<bool>) {
        {
            let mut data = self.lock();
            if data.op_flags_checked == value {
                return;
            }
            data.op_flags_checked = value;
        }
        self.mark("opFlagsChecked");
    }

    /// Свойство `op-table-flags-checked`.
    pub fn set_op_table_flags_checked(&self, value: ModelRc<bool>) {
        {
            let mut data = self.lock();
            if data.op_table_flags_checked == value {
                return;
            }
            data.op_table_flags_checked = value;
        }
        self.mark("opTableFlagsChecked");
    }

    /// Свойство `calc-expr`.
    pub fn set_calc_expr(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.calc_expr == value {
                return;
            }
            data.calc_expr = value;
        }
        self.mark("calcExpr");
    }

    /// Свойство `declaration-draft`.
    pub fn set_declaration_draft(&self, value: DeclarationDraft) {
        {
            let mut data = self.lock();
            if data.declaration_draft == value {
                return;
            }
            data.declaration_draft = value;
        }
        self.mark("declarationDraft");
    }

    /// Свойство `declaration-sources-text`.
    pub fn set_declaration_sources_text(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.declaration_sources_text == value {
                return;
            }
            data.declaration_sources_text = value;
        }
        self.mark("declarationSourcesText");
    }

    /// Свойство `op-dialog-visible`.
    pub fn set_op_dialog_visible(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.op_dialog_visible == value {
                return;
            }
            data.op_dialog_visible = value;
        }
        self.mark("opDialogVisible");
    }

    /// Свойство `account-dialog-visible`.
    pub fn set_account_dialog_visible(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.account_dialog_visible == value {
                return;
            }
            data.account_dialog_visible = value;
        }
        self.mark("accountDialogVisible");
    }

    /// Свойство `ref-dialog-visible`.
    pub fn set_ref_dialog_visible(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.ref_dialog_visible == value {
                return;
            }
            data.ref_dialog_visible = value;
        }
        self.mark("refDialogVisible");
    }

    /// Свойство `currency-dialog-visible`.
    pub fn set_currency_dialog_visible(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.currency_dialog_visible == value {
                return;
            }
            data.currency_dialog_visible = value;
        }
        self.mark("currencyDialogVisible");
    }

    /// Свойство `filter-dialog-visible`.
    pub fn set_filter_dialog_visible(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.filter_dialog_visible == value {
                return;
            }
            data.filter_dialog_visible = value;
        }
        self.mark("filterDialogVisible");
    }

    /// Свойство `bookmark-dialog-visible`.
    pub fn set_bookmark_dialog_visible(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.bookmark_dialog_visible == value {
                return;
            }
            data.bookmark_dialog_visible = value;
        }
        self.mark("bookmarkDialogVisible");
    }

    /// Свойство `bookmark-add-visible`.
    pub fn set_bookmark_add_visible(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.bookmark_add_visible == value {
                return;
            }
            data.bookmark_add_visible = value;
        }
        self.mark("bookmarkAddVisible");
    }

    /// Свойство `bookmark-add-kind`.
    pub fn set_bookmark_add_kind(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.bookmark_add_kind == value {
                return;
            }
            data.bookmark_add_kind = value;
        }
        self.mark("bookmarkAddKind");
    }

    /// Свойство `report-dialog-visible`.
    pub fn set_report_dialog_visible(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.report_dialog_visible == value {
                return;
            }
            data.report_dialog_visible = value;
        }
        self.mark("reportDialogVisible");
    }

    /// Свойство `report-viewer-visible`.
    pub fn set_report_viewer_visible(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.report_viewer_visible == value {
                return;
            }
            data.report_viewer_visible = value;
        }
        self.mark("reportViewerVisible");
    }

    /// Свойство `declaration-dialog-visible`.
    pub fn set_declaration_dialog_visible(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.declaration_dialog_visible == value {
                return;
            }
            data.declaration_dialog_visible = value;
        }
        self.mark("declarationDialogVisible");
    }

    /// Свойство `message-visible`.
    pub fn set_message_visible(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.message_visible == value {
                return;
            }
            data.message_visible = value;
        }
        self.mark("messageVisible");
    }

    /// Свойство `message-title`.
    pub fn set_message_title(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.message_title == value {
                return;
            }
            data.message_title = value;
        }
        self.mark("messageTitle");
    }

    /// Свойство `message-text`.
    pub fn set_message_text(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.message_text == value {
                return;
            }
            data.message_text = value;
        }
        self.mark("messageText");
    }

    /// Свойство `ref-kind`.
    pub fn set_ref_kind(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.ref_kind == value {
                return;
            }
            data.ref_kind = value;
        }
        self.mark("refKind");
    }

    /// Свойство `ref-list`.
    pub fn set_ref_list(&self, value: ModelRc<RefRow>) {
        {
            let mut data = self.lock();
            if data.ref_list == value {
                return;
            }
            data.ref_list = value;
        }
        self.mark("refList");
    }

    /// Свойство `ref-parents`.
    pub fn set_ref_parents(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.ref_parents == value {
                return;
            }
            data.ref_parents = value;
        }
        self.mark("refParents");
    }

    /// Свойство `ref-selected-idx`.
    pub fn set_ref_selected_idx(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.ref_selected_idx == value {
                return;
            }
            data.ref_selected_idx = value;
        }
        self.mark("refSelectedIdx");
    }

    /// Свойство `ref-idx-parent`.
    pub fn set_ref_idx_parent(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.ref_idx_parent == value {
                return;
            }
            data.ref_idx_parent = value;
        }
        self.mark("refIdxParent");
    }

    /// Свойство `view-tabs-top`.
    pub fn set_view_tabs_top(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.view_tabs_top == value {
                return;
            }
            data.view_tabs_top = value;
        }
        self.mark("viewTabsTop");
    }

    /// Свойство `view-tab-icons`.
    pub fn set_view_tab_icons(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.view_tab_icons == value {
                return;
            }
            data.view_tab_icons = value;
        }
        self.mark("viewTabIcons");
    }

    /// Свойство `view-toolbar`.
    pub fn set_view_toolbar(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.view_toolbar == value {
                return;
            }
            data.view_toolbar = value;
        }
        self.mark("viewToolbar");
    }

    /// Свойство `view-info`.
    pub fn set_view_info(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.view_info == value {
                return;
            }
            data.view_info = value;
        }
        self.mark("viewInfo");
    }

    /// Свойство `view-tooltips`.
    pub fn set_view_tooltips(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.view_tooltips == value {
                return;
            }
            data.view_tooltips = value;
        }
        self.mark("viewTooltips");
    }

    /// Свойство `view-big-buttons`.
    pub fn set_view_big_buttons(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.view_big_buttons == value {
                return;
            }
            data.view_big_buttons = value;
        }
        self.mark("viewBigButtons");
    }

    /// Свойство `view-bw-buttons`.
    pub fn set_view_bw_buttons(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.view_bw_buttons == value {
                return;
            }
            data.view_bw_buttons = value;
        }
        self.mark("viewBwButtons");
    }

    /// Свойство `view-stripes`.
    pub fn set_view_stripes(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.view_stripes == value {
                return;
            }
            data.view_stripes = value;
        }
        self.mark("viewStripes");
    }

    /// Свойство `submenu-actions`.
    pub fn set_submenu_actions(&self, value: ModelRc<MenuAction>) {
        {
            let mut data = self.lock();
            if data.submenu_actions == value {
                return;
            }
            data.submenu_actions = value;
        }
        self.mark("submenuActions");
    }

    /// Свойство `settings-visible`.
    pub fn set_settings_visible(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.settings_visible == value {
                return;
            }
            data.settings_visible = value;
        }
        self.mark("settingsVisible");
    }

    /// Свойство `settings-tab`.
    pub fn set_settings_tab(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.settings_tab == value {
                return;
            }
            data.settings_tab = value;
        }
        self.mark("settingsTab");
    }

    /// Свойство `settings-only-tab`.
    pub fn set_settings_only_tab(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.settings_only_tab == value {
                return;
            }
            data.settings_only_tab = value;
        }
        self.mark("settingsOnlyTab");
    }

    /// Свойство `bm-sort-op`.
    pub fn set_bm_sort_op(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.bm_sort_op == value {
                return;
            }
            data.bm_sort_op = value;
        }
        self.mark("bmSortOp");
    }

    /// Свойство `settings-rates`.
    pub fn set_settings_rates(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.settings_rates == value {
                return;
            }
            data.settings_rates = value;
        }
        self.mark("settingsRates");
    }

    /// Свойство `general-settings-visible`.
    pub fn set_general_settings_visible(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.general_settings_visible == value {
                return;
            }
            data.general_settings_visible = value;
        }
        self.mark("generalSettingsVisible");
    }

    /// Свойство `general-settings-tab`.
    pub fn set_general_settings_tab(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.general_settings_tab == value {
                return;
            }
            data.general_settings_tab = value;
        }
        self.mark("generalSettingsTab");
    }

    /// Свойство `gen-show-start`.
    pub fn set_gen_show_start(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.gen_show_start == value {
                return;
            }
            data.gen_show_start = value;
        }
        self.mark("genShowStart");
    }

    /// Свойство `gen-start-kind`.
    pub fn set_gen_start_kind(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.gen_start_kind == value {
                return;
            }
            data.gen_start_kind = value;
        }
        self.mark("genStartKind");
    }

    /// Свойство `gen-striped`.
    pub fn set_gen_striped(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.gen_striped == value {
                return;
            }
            data.gen_striped = value;
        }
        self.mark("genStriped");
    }

    /// Свойство `gen-color-a`.
    pub fn set_gen_color_a(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.gen_color_a == value {
                return;
            }
            data.gen_color_a = value;
        }
        self.mark("genColorA");
    }

    /// Свойство `gen-color-b`.
    pub fn set_gen_color_b(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.gen_color_b == value {
                return;
            }
            data.gen_color_b = value;
        }
        self.mark("genColorB");
    }

    /// Свойство `gen-sort-within-day`.
    pub fn set_gen_sort_within_day(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.gen_sort_within_day == value {
                return;
            }
            data.gen_sort_within_day = value;
        }
        self.mark("genSortWithinDay");
    }

    /// Свойство `gen-thousand-sep`.
    pub fn set_gen_thousand_sep(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.gen_thousand_sep == value {
                return;
            }
            data.gen_thousand_sep = value;
        }
        self.mark("genThousandSep");
    }

    /// Свойство `gen-use-debts`.
    pub fn set_gen_use_debts(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.gen_use_debts == value {
                return;
            }
            data.gen_use_debts = value;
        }
        self.mark("genUseDebts");
    }

    /// Свойство `gen-backup-data`.
    pub fn set_gen_backup_data(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.gen_backup_data == value {
                return;
            }
            data.gen_backup_data = value;
        }
        self.mark("genBackupData");
    }

    /// Свойство `gen-autosave-data`.
    pub fn set_gen_autosave_data(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.gen_autosave_data == value {
                return;
            }
            data.gen_autosave_data = value;
        }
        self.mark("genAutosaveData");
    }

    /// Свойство `gen-autosave-idx`.
    pub fn set_gen_autosave_idx(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.gen_autosave_idx == value {
                return;
            }
            data.gen_autosave_idx = value;
        }
        self.mark("genAutosaveIdx");
    }

    /// Свойство `gen-lang-idx`.
    pub fn set_gen_lang_idx(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.gen_lang_idx == value {
                return;
            }
            data.gen_lang_idx = value;
        }
        self.mark("genLangIdx");
    }

    /// Свойство `gen-pwd-enabled`.
    pub fn set_gen_pwd_enabled(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.gen_pwd_enabled == value {
                return;
            }
            data.gen_pwd_enabled = value;
        }
        self.mark("genPwdEnabled");
    }

    /// Свойство `gen-pwd-old`.
    pub fn set_gen_pwd_old(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.gen_pwd_old == value {
                return;
            }
            data.gen_pwd_old = value;
        }
        self.mark("genPwdOld");
    }

    /// Свойство `gen-pwd-new`.
    pub fn set_gen_pwd_new(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.gen_pwd_new == value {
                return;
            }
            data.gen_pwd_new = value;
        }
        self.mark("genPwdNew");
    }

    /// Свойство `gen-pwd-confirm`.
    pub fn set_gen_pwd_confirm(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.gen_pwd_confirm == value {
                return;
            }
            data.gen_pwd_confirm = value;
        }
        self.mark("genPwdConfirm");
    }

    /// Свойство `gen-confirm-del-op`.
    pub fn set_gen_confirm_del_op(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.gen_confirm_del_op == value {
                return;
            }
            data.gen_confirm_del_op = value;
        }
        self.mark("genConfirmDelOp");
    }

    /// Свойство `gen-confirm-del-list`.
    pub fn set_gen_confirm_del_list(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.gen_confirm_del_list == value {
                return;
            }
            data.gen_confirm_del_list = value;
        }
        self.mark("genConfirmDelList");
    }

    /// Свойство `gen-confirm-add-bookmark`.
    pub fn set_gen_confirm_add_bookmark(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.gen_confirm_add_bookmark == value {
                return;
            }
            data.gen_confirm_add_bookmark = value;
        }
        self.mark("genConfirmAddBookmark");
    }

    /// Свойство `gen-confirm-exit`.
    pub fn set_gen_confirm_exit(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.gen_confirm_exit == value {
                return;
            }
            data.gen_confirm_exit = value;
        }
        self.mark("genConfirmExit");
    }

    /// Свойство `gen-confirm-save-exit`.
    pub fn set_gen_confirm_save_exit(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.gen_confirm_save_exit == value {
                return;
            }
            data.gen_confirm_save_exit = value;
        }
        self.mark("genConfirmSaveExit");
    }

    /// Свойство `gen-msg-periodic`.
    pub fn set_gen_msg_periodic(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.gen_msg_periodic == value {
                return;
            }
            data.gen_msg_periodic = value;
        }
        self.mark("genMsgPeriodic");
    }

    /// Свойство `gen-msg-accrual`.
    pub fn set_gen_msg_accrual(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.gen_msg_accrual == value {
                return;
            }
            data.gen_msg_accrual = value;
        }
        self.mark("genMsgAccrual");
    }

    /// Свойство `gen-msg-debt-due`.
    pub fn set_gen_msg_debt_due(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.gen_msg_debt_due == value {
                return;
            }
            data.gen_msg_debt_due = value;
        }
        self.mark("genMsgDebtDue");
    }

    /// Свойство `gen-msg-mark-accrual`.
    pub fn set_gen_msg_mark_accrual(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.gen_msg_mark_accrual == value {
                return;
            }
            data.gen_msg_mark_accrual = value;
        }
        self.mark("genMsgMarkAccrual");
    }

    /// Свойство `gen-msg-mark-idx`.
    pub fn set_gen_msg_mark_idx(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.gen_msg_mark_idx == value {
                return;
            }
            data.gen_msg_mark_idx = value;
        }
        self.mark("genMsgMarkIdx");
    }

    /// Свойство `settings-bookmarks`.
    pub fn set_settings_bookmarks(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.settings_bookmarks == value {
                return;
            }
            data.settings_bookmarks = value;
        }
        self.mark("settingsBookmarks");
    }

    /// Свойство `settings-bookmark-select`.
    pub fn set_settings_bookmark_select(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.settings_bookmark_select == value {
                return;
            }
            data.settings_bookmark_select = value;
        }
        self.mark("settingsBookmarkSelect");
    }

    /// Свойство `settings-bookmark-adding`.
    pub fn set_settings_bookmark_adding(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.settings_bookmark_adding == value {
                return;
            }
            data.settings_bookmark_adding = value;
        }
        self.mark("settingsBookmarkAdding");
    }

    /// Свойство `settings-bookmark-draft`.
    pub fn set_settings_bookmark_draft(&self, value: BookmarkDraft) {
        {
            let mut data = self.lock();
            if data.settings_bookmark_draft == value {
                return;
            }
            data.settings_bookmark_draft = value;
        }
        self.mark("settingsBookmarkDraft");
    }

    /// Свойство `settings-bookmark-cols`.
    pub fn set_settings_bookmark_cols(&self, value: ModelRc<SharedString>) {
        {
            let mut data = self.lock();
            if data.settings_bookmark_cols == value {
                return;
            }
            data.settings_bookmark_cols = value;
        }
        self.mark("settingsBookmarkCols");
    }

    /// Свойство `settings-bookmark-col-checked`.
    pub fn set_settings_bookmark_col_checked(&self, value: ModelRc<bool>) {
        {
            let mut data = self.lock();
            if data.settings_bookmark_col_checked == value {
                return;
            }
            data.settings_bookmark_col_checked = value;
        }
        self.mark("settingsBookmarkColChecked");
    }

    /// Свойство `settings-sections`.
    pub fn set_settings_sections(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.settings_sections == value {
                return;
            }
            data.settings_sections = value;
        }
        self.mark("settingsSections");
    }

    /// Свойство `settings-section-select`.
    pub fn set_settings_section_select(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.settings_section_select == value {
                return;
            }
            data.settings_section_select = value;
        }
        self.mark("settingsSectionSelect");
    }

    /// Свойство `settings-section-adding`.
    pub fn set_settings_section_adding(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.settings_section_adding == value {
                return;
            }
            data.settings_section_adding = value;
        }
        self.mark("settingsSectionAdding");
    }

    /// Свойство `settings-section-draft`.
    pub fn set_settings_section_draft(&self, value: SectionDraft) {
        {
            let mut data = self.lock();
            if data.settings_section_draft == value {
                return;
            }
            data.settings_section_draft = value;
        }
        self.mark("settingsSectionDraft");
    }

    /// Свойство `settings-accs`.
    pub fn set_settings_accs(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.settings_accs == value {
                return;
            }
            data.settings_accs = value;
        }
        self.mark("settingsAccs");
    }

    /// Свойство `settings-acc-select`.
    pub fn set_settings_acc_select(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.settings_acc_select == value {
                return;
            }
            data.settings_acc_select = value;
        }
        self.mark("settingsAccSelect");
    }

    /// Свойство `settings-acc-adding`.
    pub fn set_settings_acc_adding(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.settings_acc_adding == value {
                return;
            }
            data.settings_acc_adding = value;
        }
        self.mark("settingsAccAdding");
    }

    /// Свойство `settings-acc-draft`.
    pub fn set_settings_acc_draft(&self, value: AccSettingsDraft) {
        {
            let mut data = self.lock();
            if data.settings_acc_draft == value {
                return;
            }
            data.settings_acc_draft = value;
        }
        self.mark("settingsAccDraft");
    }

    /// Свойство `settings-acc-idx-currency`.
    pub fn set_settings_acc_idx_currency(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.settings_acc_idx_currency == value {
                return;
            }
            data.settings_acc_idx_currency = value;
        }
        self.mark("settingsAccIdxCurrency");
    }

    /// Свойство `settings-acc-idx-owner`.
    pub fn set_settings_acc_idx_owner(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.settings_acc_idx_owner == value {
                return;
            }
            data.settings_acc_idx_owner = value;
        }
        self.mark("settingsAccIdxOwner");
    }

    /// Свойство `as-cal-year`.
    pub fn set_as_cal_year(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.as_cal_year == value {
                return;
            }
            data.as_cal_year = value;
        }
        self.mark("asCalYear");
    }

    /// Свойство `as-cal-month`.
    pub fn set_as_cal_month(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.as_cal_month == value {
                return;
            }
            data.as_cal_month = value;
        }
        self.mark("asCalMonth");
    }

    /// Свойство `as-cal-cells`.
    pub fn set_as_cal_cells(&self, value: ModelRc<SharedString>) {
        {
            let mut data = self.lock();
            if data.as_cal_cells == value {
                return;
            }
            data.as_cal_cells = value;
        }
        self.mark("asCalCells");
    }

    /// Свойство `as-cal-today`.
    pub fn set_as_cal_today(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.as_cal_today == value {
                return;
            }
            data.as_cal_today = value;
        }
        self.mark("asCalToday");
    }

    /// Свойство `settings-cats`.
    pub fn set_settings_cats(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.settings_cats == value {
                return;
            }
            data.settings_cats = value;
        }
        self.mark("settingsCats");
    }

    /// Свойство `settings-cat-select`.
    pub fn set_settings_cat_select(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.settings_cat_select == value {
                return;
            }
            data.settings_cat_select = value;
        }
        self.mark("settingsCatSelect");
    }

    /// Свойство `settings-cat-adding`.
    pub fn set_settings_cat_adding(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.settings_cat_adding == value {
                return;
            }
            data.settings_cat_adding = value;
        }
        self.mark("settingsCatAdding");
    }

    /// Свойство `settings-cat-draft`.
    pub fn set_settings_cat_draft(&self, value: CatSettingsDraft) {
        {
            let mut data = self.lock();
            if data.settings_cat_draft == value {
                return;
            }
            data.settings_cat_draft = value;
        }
        self.mark("settingsCatDraft");
    }

    /// Свойство `settings-dests`.
    pub fn set_settings_dests(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.settings_dests == value {
                return;
            }
            data.settings_dests = value;
        }
        self.mark("settingsDests");
    }

    /// Свойство `settings-dest-select`.
    pub fn set_settings_dest_select(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.settings_dest_select == value {
                return;
            }
            data.settings_dest_select = value;
        }
        self.mark("settingsDestSelect");
    }

    /// Свойство `settings-dest-adding`.
    pub fn set_settings_dest_adding(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.settings_dest_adding == value {
                return;
            }
            data.settings_dest_adding = value;
        }
        self.mark("settingsDestAdding");
    }

    /// Свойство `settings-dest-draft`.
    pub fn set_settings_dest_draft(&self, value: DestSettingsDraft) {
        {
            let mut data = self.lock();
            if data.settings_dest_draft == value {
                return;
            }
            data.settings_dest_draft = value;
        }
        self.mark("settingsDestDraft");
    }

    /// Свойство `settings-addrs`.
    pub fn set_settings_addrs(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.settings_addrs == value {
                return;
            }
            data.settings_addrs = value;
        }
        self.mark("settingsAddrs");
    }

    /// Свойство `settings-addr-select`.
    pub fn set_settings_addr_select(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.settings_addr_select == value {
                return;
            }
            data.settings_addr_select = value;
        }
        self.mark("settingsAddrSelect");
    }

    /// Свойство `settings-addr-adding`.
    pub fn set_settings_addr_adding(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.settings_addr_adding == value {
                return;
            }
            data.settings_addr_adding = value;
        }
        self.mark("settingsAddrAdding");
    }

    /// Свойство `settings-addr-req`.
    pub fn set_settings_addr_req(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.settings_addr_req == value {
                return;
            }
            data.settings_addr_req = value;
        }
        self.mark("settingsAddrReq");
    }

    /// Свойство `settings-addr-draft`.
    pub fn set_settings_addr_draft(&self, value: AddrSettingsDraft) {
        {
            let mut data = self.lock();
            if data.settings_addr_draft == value {
                return;
            }
            data.settings_addr_draft = value;
        }
        self.mark("settingsAddrDraft");
    }

    /// Свойство `settings-cur-list`.
    pub fn set_settings_cur_list(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.settings_cur_list == value {
                return;
            }
            data.settings_cur_list = value;
        }
        self.mark("settingsCurList");
    }

    /// Свойство `settings-cur-select`.
    pub fn set_settings_cur_select(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.settings_cur_select == value {
                return;
            }
            data.settings_cur_select = value;
        }
        self.mark("settingsCurSelect");
    }

    /// Свойство `settings-cur-adding`.
    pub fn set_settings_cur_adding(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.settings_cur_adding == value {
                return;
            }
            data.settings_cur_adding = value;
        }
        self.mark("settingsCurAdding");
    }

    /// Свойство `settings-cur-draft`.
    pub fn set_settings_cur_draft(&self, value: CurrencyDraft) {
        {
            let mut data = self.lock();
            if data.settings_cur_draft == value {
                return;
            }
            data.settings_cur_draft = value;
        }
        self.mark("settingsCurDraft");
    }

    /// Свойство `settings-cur-rates`.
    pub fn set_settings_cur_rates(&self, value: ModelRc<CurRateRow>) {
        {
            let mut data = self.lock();
            if data.settings_cur_rates == value {
                return;
            }
            data.settings_cur_rates = value;
        }
        self.mark("settingsCurRates");
    }

    /// Свойство `settings-cur-rate-select`.
    pub fn set_settings_cur_rate_select(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.settings_cur_rate_select == value {
                return;
            }
            data.settings_cur_rate_select = value;
        }
        self.mark("settingsCurRateSelect");
    }

    /// Свойство `settings-cur-rate-loading`.
    pub fn set_settings_cur_rate_loading(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.settings_cur_rate_loading == value {
                return;
            }
            data.settings_cur_rate_loading = value;
        }
        self.mark("settingsCurRateLoading");
    }

    /// Свойство `settings-cur-status`.
    pub fn set_settings_cur_status(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.settings_cur_status == value {
                return;
            }
            data.settings_cur_status = value;
        }
        self.mark("settingsCurStatus");
    }

    /// Свойство `settings-flags`.
    pub fn set_settings_flags(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.settings_flags == value {
                return;
            }
            data.settings_flags = value;
        }
        self.mark("settingsFlags");
    }

    /// Свойство `settings-flag-select`.
    pub fn set_settings_flag_select(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.settings_flag_select == value {
                return;
            }
            data.settings_flag_select = value;
        }
        self.mark("settingsFlagSelect");
    }

    /// Свойство `settings-flag-adding`.
    pub fn set_settings_flag_adding(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.settings_flag_adding == value {
                return;
            }
            data.settings_flag_adding = value;
        }
        self.mark("settingsFlagAdding");
    }

    /// Свойство `settings-flag-draft`.
    pub fn set_settings_flag_draft(&self, value: FlagSettingsDraft) {
        {
            let mut data = self.lock();
            if data.settings_flag_draft == value {
                return;
            }
            data.settings_flag_draft = value;
        }
        self.mark("settingsFlagDraft");
    }

    /// Свойство `filter-settings-visible`.
    pub fn set_filter_settings_visible(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.filter_settings_visible == value {
                return;
            }
            data.filter_settings_visible = value;
        }
        self.mark("filterSettingsVisible");
    }

    /// Свойство `filter-settings`.
    pub fn set_filter_settings(&self, value: FilterSettings) {
        {
            let mut data = self.lock();
            if data.filter_settings == value {
                return;
            }
            data.filter_settings = value;
        }
        self.mark("filterSettings");
    }

    /// Свойство `filter-templates`.
    pub fn set_filter_templates(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.filter_templates == value {
                return;
            }
            data.filter_templates = value;
        }
        self.mark("filterTemplates");
    }

    /// Свойство `filter-template-idx`.
    pub fn set_filter_template_idx(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.filter_template_idx == value {
                return;
            }
            data.filter_template_idx = value;
        }
        self.mark("filterTemplateIdx");
    }

    /// Свойство `filter-currencies`.
    pub fn set_filter_currencies(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.filter_currencies == value {
                return;
            }
            data.filter_currencies = value;
        }
        self.mark("filterCurrencies");
    }

    /// Свойство `filter-currency-idx`.
    pub fn set_filter_currency_idx(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.filter_currency_idx == value {
                return;
            }
            data.filter_currency_idx = value;
        }
        self.mark("filterCurrencyIdx");
    }

    /// Свойство `filter-period-idx`.
    pub fn set_filter_period_idx(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.filter_period_idx == value {
                return;
            }
            data.filter_period_idx = value;
        }
        self.mark("filterPeriodIdx");
    }

    /// Свойство `filter-list`.
    pub fn set_filter_list(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.filter_list == value {
                return;
            }
            data.filter_list = value;
        }
        self.mark("filterList");
    }

    /// Свойство `filter-checked`.
    pub fn set_filter_checked(&self, value: ModelRc<bool>) {
        {
            let mut data = self.lock();
            if data.filter_checked == value {
                return;
            }
            data.filter_checked = value;
        }
        self.mark("filterChecked");
    }

    /// Свойство `table-col-date`.
    pub fn set_table_col_date(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.table_col_date == value {
                return;
            }
            data.table_col_date = value;
        }
        self.mark("tableColDate");
    }

    /// Свойство `table-col-category`.
    pub fn set_table_col_category(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.table_col_category == value {
                return;
            }
            data.table_col_category = value;
        }
        self.mark("tableColCategory");
    }

    /// Свойство `table-col-contents`.
    pub fn set_table_col_contents(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.table_col_contents == value {
                return;
            }
            data.table_col_contents = value;
        }
        self.mark("tableColContents");
    }

    /// Свойство `table-col-address`.
    pub fn set_table_col_address(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.table_col_address == value {
                return;
            }
            data.table_col_address = value;
        }
        self.mark("tableColAddress");
    }

    /// Свойство `table-col-destination`.
    pub fn set_table_col_destination(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.table_col_destination == value {
                return;
            }
            data.table_col_destination = value;
        }
        self.mark("tableColDestination");
    }

    /// Свойство `table-col-expense`.
    pub fn set_table_col_expense(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.table_col_expense == value {
                return;
            }
            data.table_col_expense = value;
        }
        self.mark("tableColExpense");
    }

    /// Свойство `table-col-income`.
    pub fn set_table_col_income(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.table_col_income == value {
                return;
            }
            data.table_col_income = value;
        }
        self.mark("tableColIncome");
    }

    /// Свойство `table-col-balance`.
    pub fn set_table_col_balance(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.table_col_balance == value {
                return;
            }
            data.table_col_balance = value;
        }
        self.mark("tableColBalance");
    }

    /// Свойство `table-col-currency`.
    pub fn set_table_col_currency(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.table_col_currency == value {
                return;
            }
            data.table_col_currency = value;
        }
        self.mark("tableColCurrency");
    }

    /// Свойство `table-col-rub`.
    pub fn set_table_col_rub(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.table_col_rub == value {
                return;
            }
            data.table_col_rub = value;
        }
        self.mark("tableColRub");
    }

    /// Свойство `table-col-flags`.
    pub fn set_table_col_flags(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.table_col_flags == value {
                return;
            }
            data.table_col_flags = value;
        }
        self.mark("tableColFlags");
    }

    /// Свойство `table-col-notes`.
    pub fn set_table_col_notes(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.table_col_notes == value {
                return;
            }
            data.table_col_notes = value;
        }
        self.mark("tableColNotes");
    }

    /// Свойство `table-col-account`.
    pub fn set_table_col_account(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.table_col_account == value {
                return;
            }
            data.table_col_account = value;
        }
        self.mark("tableColAccount");
    }

    /// Свойство `op-idx-account`.
    pub fn set_op_idx_account(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.op_idx_account == value {
                return;
            }
            data.op_idx_account = value;
        }
        self.mark("opIdxAccount");
    }

    /// Свойство `op-idx-category`.
    pub fn set_op_idx_category(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.op_idx_category == value {
                return;
            }
            data.op_idx_category = value;
        }
        self.mark("opIdxCategory");
    }

    /// Свойство `op-idx-destination`.
    pub fn set_op_idx_destination(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.op_idx_destination == value {
                return;
            }
            data.op_idx_destination = value;
        }
        self.mark("opIdxDestination");
    }

    /// Свойство `op-idx-address`.
    pub fn set_op_idx_address(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.op_idx_address == value {
                return;
            }
            data.op_idx_address = value;
        }
        self.mark("opIdxAddress");
    }

    /// Свойство `op-idx-currency`.
    pub fn set_op_idx_currency(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.op_idx_currency == value {
                return;
            }
            data.op_idx_currency = value;
        }
        self.mark("opIdxCurrency");
    }

    /// Свойство `op-idx-period`.
    pub fn set_op_idx_period(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.op_idx_period == value {
                return;
            }
            data.op_idx_period = value;
        }
        self.mark("opIdxPeriod");
    }

    /// Свойство `op-transfer-mode`.
    pub fn set_op_transfer_mode(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.op_transfer_mode == value {
                return;
            }
            data.op_transfer_mode = value;
        }
        self.mark("opTransferMode");
    }

    /// Свойство `op-idx-to-account`.
    pub fn set_op_idx_to_account(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.op_idx_to_account == value {
                return;
            }
            data.op_idx_to_account = value;
        }
        self.mark("opIdxToAccount");
    }

    /// Свойство `acc-idx-currency`.
    pub fn set_acc_idx_currency(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.acc_idx_currency == value {
                return;
            }
            data.acc_idx_currency = value;
        }
        self.mark("accIdxCurrency");
    }

    /// Свойство `acc-idx-parent`.
    pub fn set_acc_idx_parent(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.acc_idx_parent == value {
                return;
            }
            data.acc_idx_parent = value;
        }
        self.mark("accIdxParent");
    }

    /// Свойство `cur-selected`.
    pub fn set_cur_selected(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.cur_selected == value {
                return;
            }
            data.cur_selected = value;
        }
        self.mark("curSelected");
    }

    /// Свойство `cur-name`.
    pub fn set_cur_name(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.cur_name == value {
                return;
            }
            data.cur_name = value;
        }
        self.mark("curName");
    }

    /// Свойство `cur-iso`.
    pub fn set_cur_iso(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.cur_iso == value {
                return;
            }
            data.cur_iso = value;
        }
        self.mark("curIso");
    }

    /// Свойство `cur-digits`.
    pub fn set_cur_digits(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.cur_digits == value {
                return;
            }
            data.cur_digits = value;
        }
        self.mark("curDigits");
    }

    /// Свойство `cur-national`.
    pub fn set_cur_national(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.cur_national == value {
                return;
            }
            data.cur_national = value;
        }
        self.mark("curNational");
    }

    /// Свойство `rates`.
    pub fn set_rates(&self, value: ModelRc<RateDraft>) {
        {
            let mut data = self.lock();
            if data.rates == value {
                return;
            }
            data.rates = value;
        }
        self.mark("rates");
    }

    /// Свойство `filter-idx-account`.
    pub fn set_filter_idx_account(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.filter_idx_account == value {
                return;
            }
            data.filter_idx_account = value;
        }
        self.mark("filterIdxAccount");
    }

    /// Свойство `filter-idx-category`.
    pub fn set_filter_idx_category(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.filter_idx_category == value {
                return;
            }
            data.filter_idx_category = value;
        }
        self.mark("filterIdxCategory");
    }

    /// Свойство `filter-idx-destination`.
    pub fn set_filter_idx_destination(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.filter_idx_destination == value {
                return;
            }
            data.filter_idx_destination = value;
        }
        self.mark("filterIdxDestination");
    }

    /// Свойство `filter-idx-address`.
    pub fn set_filter_idx_address(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.filter_idx_address == value {
                return;
            }
            data.filter_idx_address = value;
        }
        self.mark("filterIdxAddress");
    }

    /// Свойство `filter-idx-flag`.
    pub fn set_filter_idx_flag(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.filter_idx_flag == value {
                return;
            }
            data.filter_idx_flag = value;
        }
        self.mark("filterIdxFlag");
    }

    /// Свойство `filter-idx-direction`.
    pub fn set_filter_idx_direction(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.filter_idx_direction == value {
                return;
            }
            data.filter_idx_direction = value;
        }
        self.mark("filterIdxDirection");
    }

    /// Свойство `bookmark-selected-idx`.
    pub fn set_bookmark_selected_idx(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.bookmark_selected_idx == value {
                return;
            }
            data.bookmark_selected_idx = value;
        }
        self.mark("bookmarkSelectedIdx");
    }

    /// Свойство `report-idx-type`.
    pub fn set_report_idx_type(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.report_idx_type == value {
                return;
            }
            data.report_idx_type = value;
        }
        self.mark("reportIdxType");
    }

    /// Свойство `report-idx-period`.
    pub fn set_report_idx_period(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.report_idx_period == value {
                return;
            }
            data.report_idx_period = value;
        }
        self.mark("reportIdxPeriod");
    }

    /// Свойство `report-idx-currency`.
    pub fn set_report_idx_currency(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.report_idx_currency == value {
                return;
            }
            data.report_idx_currency = value;
        }
        self.mark("reportIdxCurrency");
    }

    /// Свойство `report-idx-account`.
    pub fn set_report_idx_account(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.report_idx_account == value {
                return;
            }
            data.report_idx_account = value;
        }
        self.mark("reportIdxAccount");
    }

    /// Свойство `report-idx-category`.
    pub fn set_report_idx_category(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.report_idx_category == value {
                return;
            }
            data.report_idx_category = value;
        }
        self.mark("reportIdxCategory");
    }

    /// Свойство `report-idx-destination`.
    pub fn set_report_idx_destination(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.report_idx_destination == value {
                return;
            }
            data.report_idx_destination = value;
        }
        self.mark("reportIdxDestination");
    }

    /// Свойство `report-idx-address`.
    pub fn set_report_idx_address(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.report_idx_address == value {
                return;
            }
            data.report_idx_address = value;
        }
        self.mark("reportIdxAddress");
    }

    /// Свойство `report-idx-flag`.
    pub fn set_report_idx_flag(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.report_idx_flag == value {
                return;
            }
            data.report_idx_flag = value;
        }
        self.mark("reportIdxFlag");
    }

    /// Свойство `report-idx-template`.
    pub fn set_report_idx_template(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.report_idx_template == value {
                return;
            }
            data.report_idx_template = value;
        }
        self.mark("reportIdxTemplate");
    }

    /// Свойство `report-filter-type`.
    pub fn set_report_filter_type(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.report_filter_type == value {
                return;
            }
            data.report_filter_type = value;
        }
        self.mark("reportFilterType");
    }

    /// Свойство `report-filter-items`.
    pub fn set_report_filter_items(&self, value: ModelRc<ComboItem>) {
        {
            let mut data = self.lock();
            if data.report_filter_items == value {
                return;
            }
            data.report_filter_items = value;
        }
        self.mark("reportFilterItems");
    }

    /// Свойство `report-filter-checked`.
    pub fn set_report_filter_checked(&self, value: ModelRc<bool>) {
        {
            let mut data = self.lock();
            if data.report_filter_checked == value {
                return;
            }
            data.report_filter_checked = value;
        }
        self.mark("reportFilterChecked");
    }

    /// Свойство `report-title`.
    pub fn set_report_title(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.report_title == value {
                return;
            }
            data.report_title = value;
        }
        self.mark("reportTitle");
    }

    /// Свойство `report-tab`.
    pub fn set_report_tab(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.report_tab == value {
                return;
            }
            data.report_tab = value;
        }
        self.mark("reportTab");
    }

    /// Свойство `report-rows`.
    pub fn set_report_rows(&self, value: ModelRc<ReportRow>) {
        {
            let mut data = self.lock();
            if data.report_rows == value {
                return;
            }
            data.report_rows = value;
        }
        self.mark("reportRows");
    }

    /// Свойство `report-max-value`.
    pub fn set_report_max_value(&self, value: f32) {
        {
            let mut data = self.lock();
            if data.report_max_value == value {
                return;
            }
            data.report_max_value = value;
        }
        self.mark("reportMaxValue");
    }

    /// Свойство `report-bars`.
    pub fn set_report_bars(&self, value: ModelRc<ChartBar>) {
        {
            let mut data = self.lock();
            if data.report_bars == value {
                return;
            }
            data.report_bars = value;
        }
        self.mark("reportBars");
    }

    /// Свойство `report-slices`.
    pub fn set_report_slices(&self, value: ModelRc<ChartSlice>) {
        {
            let mut data = self.lock();
            if data.report_slices == value {
                return;
            }
            data.report_slices = value;
        }
        self.mark("reportSlices");
    }

    /// Свойство `op-edit-row`.
    pub fn set_op_edit_row(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.op_edit_row == value {
                return;
            }
            data.op_edit_row = value;
        }
        self.mark("opEditRow");
    }

    /// Свойство `op-edit-col`.
    pub fn set_op_edit_col(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.op_edit_col == value {
                return;
            }
            data.op_edit_col = value;
        }
        self.mark("opEditCol");
    }

    /// Свойство `op-selected-row`.
    pub fn set_op_selected_row(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.op_selected_row == value {
                return;
            }
            data.op_selected_row = value;
        }
        self.mark("opSelectedRow");
    }

    /// Свойство `op-ensure-row`.
    pub fn set_op_ensure_row(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.op_ensure_row == value {
                return;
            }
            data.op_ensure_row = value;
        }
        self.mark("opEnsureRow");
    }

    /// Свойство `tcal-year`.
    pub fn set_tcal_year(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.tcal_year == value {
                return;
            }
            data.tcal_year = value;
        }
        self.mark("tcalYear");
    }

    /// Свойство `tcal-month`.
    pub fn set_tcal_month(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.tcal_month == value {
                return;
            }
            data.tcal_month = value;
        }
        self.mark("tcalMonth");
    }

    /// Свойство `tcal-cells`.
    pub fn set_tcal_cells(&self, value: ModelRc<SharedString>) {
        {
            let mut data = self.lock();
            if data.tcal_cells == value {
                return;
            }
            data.tcal_cells = value;
        }
        self.mark("tcalCells");
    }

    /// Свойство `tcal-today`.
    pub fn set_tcal_today(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.tcal_today == value {
                return;
            }
            data.tcal_today = value;
        }
        self.mark("tcalToday");
    }

    /// Свойство `tcal-visible`.
    pub fn set_tcal_visible(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.tcal_visible == value {
                return;
            }
            data.tcal_visible = value;
        }
        self.mark("tcalVisible");
    }

    /// Свойство `tcalc-expr`.
    pub fn set_tcalc_expr(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.tcalc_expr == value {
                return;
            }
            data.tcalc_expr = value;
        }
        self.mark("tcalcExpr");
    }

    /// Свойство `op-cal-year`.
    pub fn set_op_cal_year(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.op_cal_year == value {
                return;
            }
            data.op_cal_year = value;
        }
        self.mark("opCalYear");
    }

    /// Свойство `op-cal-month`.
    pub fn set_op_cal_month(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.op_cal_month == value {
                return;
            }
            data.op_cal_month = value;
        }
        self.mark("opCalMonth");
    }

    /// Свойство `op-cal-cells`.
    pub fn set_op_cal_cells(&self, value: ModelRc<SharedString>) {
        {
            let mut data = self.lock();
            if data.op_cal_cells == value {
                return;
            }
            data.op_cal_cells = value;
        }
        self.mark("opCalCells");
    }

    /// Свойство `op-cal-today`.
    pub fn set_op_cal_today(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.op_cal_today == value {
                return;
            }
            data.op_cal_today = value;
        }
        self.mark("opCalToday");
    }

    /// Свойство `acc-cal-year`.
    pub fn set_acc_cal_year(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.acc_cal_year == value {
                return;
            }
            data.acc_cal_year = value;
        }
        self.mark("accCalYear");
    }

    /// Свойство `acc-cal-month`.
    pub fn set_acc_cal_month(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.acc_cal_month == value {
                return;
            }
            data.acc_cal_month = value;
        }
        self.mark("accCalMonth");
    }

    /// Свойство `acc-cal-cells`.
    pub fn set_acc_cal_cells(&self, value: ModelRc<SharedString>) {
        {
            let mut data = self.lock();
            if data.acc_cal_cells == value {
                return;
            }
            data.acc_cal_cells = value;
        }
        self.mark("accCalCells");
    }

    /// Свойство `acc-cal-today`.
    pub fn set_acc_cal_today(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.acc_cal_today == value {
                return;
            }
            data.acc_cal_today = value;
        }
        self.mark("accCalToday");
    }

    /// Свойство `filter-cal-year`.
    pub fn set_filter_cal_year(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.filter_cal_year == value {
                return;
            }
            data.filter_cal_year = value;
        }
        self.mark("filterCalYear");
    }

    /// Свойство `filter-cal-month`.
    pub fn set_filter_cal_month(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.filter_cal_month == value {
                return;
            }
            data.filter_cal_month = value;
        }
        self.mark("filterCalMonth");
    }

    /// Свойство `filter-cal-cells`.
    pub fn set_filter_cal_cells(&self, value: ModelRc<SharedString>) {
        {
            let mut data = self.lock();
            if data.filter_cal_cells == value {
                return;
            }
            data.filter_cal_cells = value;
        }
        self.mark("filterCalCells");
    }

    /// Свойство `filter-cal-today`.
    pub fn set_filter_cal_today(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.filter_cal_today == value {
                return;
            }
            data.filter_cal_today = value;
        }
        self.mark("filterCalToday");
    }

    /// Свойство `report-cal-year`.
    pub fn set_report_cal_year(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.report_cal_year == value {
                return;
            }
            data.report_cal_year = value;
        }
        self.mark("reportCalYear");
    }

    /// Свойство `report-cal-month`.
    pub fn set_report_cal_month(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.report_cal_month == value {
                return;
            }
            data.report_cal_month = value;
        }
        self.mark("reportCalMonth");
    }

    /// Свойство `report-cal-cells`.
    pub fn set_report_cal_cells(&self, value: ModelRc<SharedString>) {
        {
            let mut data = self.lock();
            if data.report_cal_cells == value {
                return;
            }
            data.report_cal_cells = value;
        }
        self.mark("reportCalCells");
    }

    /// Свойство `report-cal-today`.
    pub fn set_report_cal_today(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.report_cal_today == value {
                return;
            }
            data.report_cal_today = value;
        }
        self.mark("reportCalToday");
    }

    /// Свойство `fs-cal-year`.
    pub fn set_fs_cal_year(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.fs_cal_year == value {
                return;
            }
            data.fs_cal_year = value;
        }
        self.mark("fsCalYear");
    }

    /// Свойство `fs-cal-month`.
    pub fn set_fs_cal_month(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.fs_cal_month == value {
                return;
            }
            data.fs_cal_month = value;
        }
        self.mark("fsCalMonth");
    }

    /// Свойство `fs-cal-cells`.
    pub fn set_fs_cal_cells(&self, value: ModelRc<SharedString>) {
        {
            let mut data = self.lock();
            if data.fs_cal_cells == value {
                return;
            }
            data.fs_cal_cells = value;
        }
        self.mark("fsCalCells");
    }

    /// Свойство `fs-cal-today`.
    pub fn set_fs_cal_today(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.fs_cal_today == value {
                return;
            }
            data.fs_cal_today = value;
        }
        self.mark("fsCalToday");
    }

    /// Свойство `tips-visible`.
    pub fn set_tips_visible(&self, value: bool) {
        {
            let mut data = self.lock();
            if data.tips_visible == value {
                return;
            }
            data.tips_visible = value;
        }
        self.mark("tipsVisible");
    }

    /// Свойство `tips-text`.
    pub fn set_tips_text(&self, value: SharedString) {
        {
            let mut data = self.lock();
            if data.tips_text == value {
                return;
            }
            data.tips_text = value;
        }
        self.mark("tipsText");
    }

    /// Свойство `tips-index`.
    pub fn set_tips_index(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.tips_index == value {
                return;
            }
            data.tips_index = value;
        }
        self.mark("tipsIndex");
    }

    /// Свойство `tips-total`.
    pub fn set_tips_total(&self, value: i32) {
        {
            let mut data = self.lock();
            if data.tips_total == value {
                return;
            }
            data.tips_total = value;
        }
        self.mark("tipsTotal");
    }

    /// JSON-значение одного свойства по ключу фронтенда.
    fn serialize_prop(&self, key: &str) -> Option<Value> {
        match key {
            "menuActions" => serde_json::to_value(self.get_menu_actions()).ok(),
            "menuAll" => serde_json::to_value(self.get_menu_all()).ok(),
            "menuHeight" => serde_json::to_value(self.get_menu_height()).ok(),
            "submenuHeight" => serde_json::to_value(self.get_submenu_height()).ok(),
            "menuOpenId" => serde_json::to_value(self.get_menu_open_id()).ok(),
            "menuSubmenuActive" => serde_json::to_value(self.get_menu_submenu_active()).ok(),
            "menuDropX" => serde_json::to_value(self.get_menu_drop_x()).ok(),
            "menuDropY" => serde_json::to_value(self.get_menu_drop_y()).ok(),
            "tabs" => serde_json::to_value(self.get_tabs()).ok(),
            "activeBookmarkGroup" => serde_json::to_value(self.get_active_bookmark_group()).ok(),
            "groupDialogVisible" => serde_json::to_value(self.get_group_dialog_visible()).ok(),
            "groupItems" => serde_json::to_value(self.get_group_items()).ok(),
            "groupName" => serde_json::to_value(self.get_group_name()).ok(),
            "groupTabTitle" => serde_json::to_value(self.get_group_tab_title()).ok(),
            "groupTabIdx" => serde_json::to_value(self.get_group_tab_idx()).ok(),
            "ops" => serde_json::to_value(self.get_ops()).ok(),
            "sortArrows" => serde_json::to_value(self.get_sort_arrows()).ok(),
            "status" => serde_json::to_value(self.get_status()).ok(),
            "dbTitle" => serde_json::to_value(self.get_db_title()).ok(),
            "accounts" => serde_json::to_value(self.get_accounts()).ok(),
            "categories" => serde_json::to_value(self.get_categories()).ok(),
            "destinations" => serde_json::to_value(self.get_destinations()).ok(),
            "addresses" => serde_json::to_value(self.get_addresses()).ok(),
            "currencies" => serde_json::to_value(self.get_currencies()).ok(),
            "flags" => serde_json::to_value(self.get_flags()).ok(),
            "flagItems" => serde_json::to_value(self.get_flag_items()).ok(),
            "parents" => serde_json::to_value(self.get_parents()).ok(),
            "templates" => serde_json::to_value(self.get_templates()).ok(),
            "opDraft" => serde_json::to_value(self.get_op_draft()).ok(),
            "opPropsDraft" => serde_json::to_value(self.get_op_props_draft()).ok(),
            "opPropsVisible" => serde_json::to_value(self.get_op_props_visible()).ok(),
            "opPropsOnlyTab" => serde_json::to_value(self.get_op_props_only_tab()).ok(),
            "opPropsActiveTab" => serde_json::to_value(self.get_op_props_active_tab()).ok(),
            "opPropsInfoDate" => serde_json::to_value(self.get_op_props_info_date()).ok(),
            "opPropsInfoCategory" => serde_json::to_value(self.get_op_props_info_category()).ok(),
            "opPropsInfoAddress" => serde_json::to_value(self.get_op_props_info_address()).ok(),
            "opPropsInfoDestination" => serde_json::to_value(self.get_op_props_info_destination()).ok(),
            "opPropsFlagsChecked" => serde_json::to_value(self.get_op_props_flags_checked()).ok(),
            "opPropsPeriodIndex" => serde_json::to_value(self.get_op_props_period_index()).ok(),
            "opPropsSeqIndex" => serde_json::to_value(self.get_op_props_seq_index()).ok(),
            "accountDraft" => serde_json::to_value(self.get_account_draft()).ok(),
            "refDraft" => serde_json::to_value(self.get_ref_draft()).ok(),
            "rateDraft" => serde_json::to_value(self.get_rate_draft()).ok(),
            "filterDraft" => serde_json::to_value(self.get_filter_draft()).ok(),
            "filterCategoryIds" => serde_json::to_value(self.get_filter_category_ids()).ok(),
            "bookmarkDraft" => serde_json::to_value(self.get_bookmark_draft()).ok(),
            "reportDraft" => serde_json::to_value(self.get_report_draft()).ok(),
            "opFlagsChecked" => serde_json::to_value(self.get_op_flags_checked()).ok(),
            "opTableFlagsChecked" => serde_json::to_value(self.get_op_table_flags_checked()).ok(),
            "calcExpr" => serde_json::to_value(self.get_calc_expr()).ok(),
            "declarationDraft" => serde_json::to_value(self.get_declaration_draft()).ok(),
            "declarationSourcesText" => serde_json::to_value(self.get_declaration_sources_text()).ok(),
            "opDialogVisible" => serde_json::to_value(self.get_op_dialog_visible()).ok(),
            "accountDialogVisible" => serde_json::to_value(self.get_account_dialog_visible()).ok(),
            "refDialogVisible" => serde_json::to_value(self.get_ref_dialog_visible()).ok(),
            "currencyDialogVisible" => serde_json::to_value(self.get_currency_dialog_visible()).ok(),
            "filterDialogVisible" => serde_json::to_value(self.get_filter_dialog_visible()).ok(),
            "bookmarkDialogVisible" => serde_json::to_value(self.get_bookmark_dialog_visible()).ok(),
            "bookmarkAddVisible" => serde_json::to_value(self.get_bookmark_add_visible()).ok(),
            "bookmarkAddKind" => serde_json::to_value(self.get_bookmark_add_kind()).ok(),
            "reportDialogVisible" => serde_json::to_value(self.get_report_dialog_visible()).ok(),
            "reportViewerVisible" => serde_json::to_value(self.get_report_viewer_visible()).ok(),
            "declarationDialogVisible" => serde_json::to_value(self.get_declaration_dialog_visible()).ok(),
            "messageVisible" => serde_json::to_value(self.get_message_visible()).ok(),
            "messageTitle" => serde_json::to_value(self.get_message_title()).ok(),
            "messageText" => serde_json::to_value(self.get_message_text()).ok(),
            "refKind" => serde_json::to_value(self.get_ref_kind()).ok(),
            "refList" => serde_json::to_value(self.get_ref_list()).ok(),
            "refParents" => serde_json::to_value(self.get_ref_parents()).ok(),
            "refSelectedIdx" => serde_json::to_value(self.get_ref_selected_idx()).ok(),
            "refIdxParent" => serde_json::to_value(self.get_ref_idx_parent()).ok(),
            "viewTabsTop" => serde_json::to_value(self.get_view_tabs_top()).ok(),
            "viewTabIcons" => serde_json::to_value(self.get_view_tab_icons()).ok(),
            "viewToolbar" => serde_json::to_value(self.get_view_toolbar()).ok(),
            "viewInfo" => serde_json::to_value(self.get_view_info()).ok(),
            "viewTooltips" => serde_json::to_value(self.get_view_tooltips()).ok(),
            "viewBigButtons" => serde_json::to_value(self.get_view_big_buttons()).ok(),
            "viewBwButtons" => serde_json::to_value(self.get_view_bw_buttons()).ok(),
            "viewStripes" => serde_json::to_value(self.get_view_stripes()).ok(),
            "submenuActions" => serde_json::to_value(self.get_submenu_actions()).ok(),
            "settingsVisible" => serde_json::to_value(self.get_settings_visible()).ok(),
            "settingsTab" => serde_json::to_value(self.get_settings_tab()).ok(),
            "settingsOnlyTab" => serde_json::to_value(self.get_settings_only_tab()).ok(),
            "bmSortOp" => serde_json::to_value(self.get_bm_sort_op()).ok(),
            "settingsRates" => serde_json::to_value(self.get_settings_rates()).ok(),
            "generalSettingsVisible" => serde_json::to_value(self.get_general_settings_visible()).ok(),
            "generalSettingsTab" => serde_json::to_value(self.get_general_settings_tab()).ok(),
            "genShowStart" => serde_json::to_value(self.get_gen_show_start()).ok(),
            "genStartKind" => serde_json::to_value(self.get_gen_start_kind()).ok(),
            "genStriped" => serde_json::to_value(self.get_gen_striped()).ok(),
            "genColorA" => serde_json::to_value(self.get_gen_color_a()).ok(),
            "genColorB" => serde_json::to_value(self.get_gen_color_b()).ok(),
            "genSortWithinDay" => serde_json::to_value(self.get_gen_sort_within_day()).ok(),
            "genThousandSep" => serde_json::to_value(self.get_gen_thousand_sep()).ok(),
            "genUseDebts" => serde_json::to_value(self.get_gen_use_debts()).ok(),
            "genBackupData" => serde_json::to_value(self.get_gen_backup_data()).ok(),
            "genAutosaveData" => serde_json::to_value(self.get_gen_autosave_data()).ok(),
            "genAutosaveIdx" => serde_json::to_value(self.get_gen_autosave_idx()).ok(),
            "genLangIdx" => serde_json::to_value(self.get_gen_lang_idx()).ok(),
            "genPwdEnabled" => serde_json::to_value(self.get_gen_pwd_enabled()).ok(),
            "genPwdOld" => serde_json::to_value(self.get_gen_pwd_old()).ok(),
            "genPwdNew" => serde_json::to_value(self.get_gen_pwd_new()).ok(),
            "genPwdConfirm" => serde_json::to_value(self.get_gen_pwd_confirm()).ok(),
            "genConfirmDelOp" => serde_json::to_value(self.get_gen_confirm_del_op()).ok(),
            "genConfirmDelList" => serde_json::to_value(self.get_gen_confirm_del_list()).ok(),
            "genConfirmAddBookmark" => serde_json::to_value(self.get_gen_confirm_add_bookmark()).ok(),
            "genConfirmExit" => serde_json::to_value(self.get_gen_confirm_exit()).ok(),
            "genConfirmSaveExit" => serde_json::to_value(self.get_gen_confirm_save_exit()).ok(),
            "genMsgPeriodic" => serde_json::to_value(self.get_gen_msg_periodic()).ok(),
            "genMsgAccrual" => serde_json::to_value(self.get_gen_msg_accrual()).ok(),
            "genMsgDebtDue" => serde_json::to_value(self.get_gen_msg_debt_due()).ok(),
            "genMsgMarkAccrual" => serde_json::to_value(self.get_gen_msg_mark_accrual()).ok(),
            "genMsgMarkIdx" => serde_json::to_value(self.get_gen_msg_mark_idx()).ok(),
            "settingsBookmarks" => serde_json::to_value(self.get_settings_bookmarks()).ok(),
            "settingsBookmarkSelect" => serde_json::to_value(self.get_settings_bookmark_select()).ok(),
            "settingsBookmarkAdding" => serde_json::to_value(self.get_settings_bookmark_adding()).ok(),
            "settingsBookmarkDraft" => serde_json::to_value(self.get_settings_bookmark_draft()).ok(),
            "settingsBookmarkCols" => serde_json::to_value(self.get_settings_bookmark_cols()).ok(),
            "settingsBookmarkColChecked" => serde_json::to_value(self.get_settings_bookmark_col_checked()).ok(),
            "settingsSections" => serde_json::to_value(self.get_settings_sections()).ok(),
            "settingsSectionSelect" => serde_json::to_value(self.get_settings_section_select()).ok(),
            "settingsSectionAdding" => serde_json::to_value(self.get_settings_section_adding()).ok(),
            "settingsSectionDraft" => serde_json::to_value(self.get_settings_section_draft()).ok(),
            "settingsAccs" => serde_json::to_value(self.get_settings_accs()).ok(),
            "settingsAccSelect" => serde_json::to_value(self.get_settings_acc_select()).ok(),
            "settingsAccAdding" => serde_json::to_value(self.get_settings_acc_adding()).ok(),
            "settingsAccDraft" => serde_json::to_value(self.get_settings_acc_draft()).ok(),
            "settingsAccIdxCurrency" => serde_json::to_value(self.get_settings_acc_idx_currency()).ok(),
            "settingsAccIdxOwner" => serde_json::to_value(self.get_settings_acc_idx_owner()).ok(),
            "asCalYear" => serde_json::to_value(self.get_as_cal_year()).ok(),
            "asCalMonth" => serde_json::to_value(self.get_as_cal_month()).ok(),
            "asCalCells" => serde_json::to_value(self.get_as_cal_cells()).ok(),
            "asCalToday" => serde_json::to_value(self.get_as_cal_today()).ok(),
            "settingsCats" => serde_json::to_value(self.get_settings_cats()).ok(),
            "settingsCatSelect" => serde_json::to_value(self.get_settings_cat_select()).ok(),
            "settingsCatAdding" => serde_json::to_value(self.get_settings_cat_adding()).ok(),
            "settingsCatDraft" => serde_json::to_value(self.get_settings_cat_draft()).ok(),
            "settingsDests" => serde_json::to_value(self.get_settings_dests()).ok(),
            "settingsDestSelect" => serde_json::to_value(self.get_settings_dest_select()).ok(),
            "settingsDestAdding" => serde_json::to_value(self.get_settings_dest_adding()).ok(),
            "settingsDestDraft" => serde_json::to_value(self.get_settings_dest_draft()).ok(),
            "settingsAddrs" => serde_json::to_value(self.get_settings_addrs()).ok(),
            "settingsAddrSelect" => serde_json::to_value(self.get_settings_addr_select()).ok(),
            "settingsAddrAdding" => serde_json::to_value(self.get_settings_addr_adding()).ok(),
            "settingsAddrReq" => serde_json::to_value(self.get_settings_addr_req()).ok(),
            "settingsAddrDraft" => serde_json::to_value(self.get_settings_addr_draft()).ok(),
            "settingsCurList" => serde_json::to_value(self.get_settings_cur_list()).ok(),
            "settingsCurSelect" => serde_json::to_value(self.get_settings_cur_select()).ok(),
            "settingsCurAdding" => serde_json::to_value(self.get_settings_cur_adding()).ok(),
            "settingsCurDraft" => serde_json::to_value(self.get_settings_cur_draft()).ok(),
            "settingsCurRates" => serde_json::to_value(self.get_settings_cur_rates()).ok(),
            "settingsCurRateSelect" => serde_json::to_value(self.get_settings_cur_rate_select()).ok(),
            "settingsCurRateLoading" => serde_json::to_value(self.get_settings_cur_rate_loading()).ok(),
            "settingsCurStatus" => serde_json::to_value(self.get_settings_cur_status()).ok(),
            "settingsFlags" => serde_json::to_value(self.get_settings_flags()).ok(),
            "settingsFlagSelect" => serde_json::to_value(self.get_settings_flag_select()).ok(),
            "settingsFlagAdding" => serde_json::to_value(self.get_settings_flag_adding()).ok(),
            "settingsFlagDraft" => serde_json::to_value(self.get_settings_flag_draft()).ok(),
            "filterSettingsVisible" => serde_json::to_value(self.get_filter_settings_visible()).ok(),
            "filterSettings" => serde_json::to_value(self.get_filter_settings()).ok(),
            "filterTemplates" => serde_json::to_value(self.get_filter_templates()).ok(),
            "filterTemplateIdx" => serde_json::to_value(self.get_filter_template_idx()).ok(),
            "filterCurrencies" => serde_json::to_value(self.get_filter_currencies()).ok(),
            "filterCurrencyIdx" => serde_json::to_value(self.get_filter_currency_idx()).ok(),
            "filterPeriodIdx" => serde_json::to_value(self.get_filter_period_idx()).ok(),
            "filterList" => serde_json::to_value(self.get_filter_list()).ok(),
            "filterChecked" => serde_json::to_value(self.get_filter_checked()).ok(),
            "tableColDate" => serde_json::to_value(self.get_table_col_date()).ok(),
            "tableColCategory" => serde_json::to_value(self.get_table_col_category()).ok(),
            "tableColContents" => serde_json::to_value(self.get_table_col_contents()).ok(),
            "tableColAddress" => serde_json::to_value(self.get_table_col_address()).ok(),
            "tableColDestination" => serde_json::to_value(self.get_table_col_destination()).ok(),
            "tableColExpense" => serde_json::to_value(self.get_table_col_expense()).ok(),
            "tableColIncome" => serde_json::to_value(self.get_table_col_income()).ok(),
            "tableColBalance" => serde_json::to_value(self.get_table_col_balance()).ok(),
            "tableColCurrency" => serde_json::to_value(self.get_table_col_currency()).ok(),
            "tableColRub" => serde_json::to_value(self.get_table_col_rub()).ok(),
            "tableColFlags" => serde_json::to_value(self.get_table_col_flags()).ok(),
            "tableColNotes" => serde_json::to_value(self.get_table_col_notes()).ok(),
            "tableColAccount" => serde_json::to_value(self.get_table_col_account()).ok(),
            "opIdxAccount" => serde_json::to_value(self.get_op_idx_account()).ok(),
            "opIdxCategory" => serde_json::to_value(self.get_op_idx_category()).ok(),
            "opIdxDestination" => serde_json::to_value(self.get_op_idx_destination()).ok(),
            "opIdxAddress" => serde_json::to_value(self.get_op_idx_address()).ok(),
            "opIdxCurrency" => serde_json::to_value(self.get_op_idx_currency()).ok(),
            "opIdxPeriod" => serde_json::to_value(self.get_op_idx_period()).ok(),
            "opTransferMode" => serde_json::to_value(self.get_op_transfer_mode()).ok(),
            "opIdxToAccount" => serde_json::to_value(self.get_op_idx_to_account()).ok(),
            "accIdxCurrency" => serde_json::to_value(self.get_acc_idx_currency()).ok(),
            "accIdxParent" => serde_json::to_value(self.get_acc_idx_parent()).ok(),
            "curSelected" => serde_json::to_value(self.get_cur_selected()).ok(),
            "curName" => serde_json::to_value(self.get_cur_name()).ok(),
            "curIso" => serde_json::to_value(self.get_cur_iso()).ok(),
            "curDigits" => serde_json::to_value(self.get_cur_digits()).ok(),
            "curNational" => serde_json::to_value(self.get_cur_national()).ok(),
            "rates" => serde_json::to_value(self.get_rates()).ok(),
            "filterIdxAccount" => serde_json::to_value(self.get_filter_idx_account()).ok(),
            "filterIdxCategory" => serde_json::to_value(self.get_filter_idx_category()).ok(),
            "filterIdxDestination" => serde_json::to_value(self.get_filter_idx_destination()).ok(),
            "filterIdxAddress" => serde_json::to_value(self.get_filter_idx_address()).ok(),
            "filterIdxFlag" => serde_json::to_value(self.get_filter_idx_flag()).ok(),
            "filterIdxDirection" => serde_json::to_value(self.get_filter_idx_direction()).ok(),
            "bookmarkSelectedIdx" => serde_json::to_value(self.get_bookmark_selected_idx()).ok(),
            "reportIdxType" => serde_json::to_value(self.get_report_idx_type()).ok(),
            "reportIdxPeriod" => serde_json::to_value(self.get_report_idx_period()).ok(),
            "reportIdxCurrency" => serde_json::to_value(self.get_report_idx_currency()).ok(),
            "reportIdxAccount" => serde_json::to_value(self.get_report_idx_account()).ok(),
            "reportIdxCategory" => serde_json::to_value(self.get_report_idx_category()).ok(),
            "reportIdxDestination" => serde_json::to_value(self.get_report_idx_destination()).ok(),
            "reportIdxAddress" => serde_json::to_value(self.get_report_idx_address()).ok(),
            "reportIdxFlag" => serde_json::to_value(self.get_report_idx_flag()).ok(),
            "reportIdxTemplate" => serde_json::to_value(self.get_report_idx_template()).ok(),
            "reportFilterType" => serde_json::to_value(self.get_report_filter_type()).ok(),
            "reportFilterItems" => serde_json::to_value(self.get_report_filter_items()).ok(),
            "reportFilterChecked" => serde_json::to_value(self.get_report_filter_checked()).ok(),
            "reportTitle" => serde_json::to_value(self.get_report_title()).ok(),
            "reportTab" => serde_json::to_value(self.get_report_tab()).ok(),
            "reportRows" => serde_json::to_value(self.get_report_rows()).ok(),
            "reportMaxValue" => serde_json::to_value(self.get_report_max_value()).ok(),
            "reportBars" => serde_json::to_value(self.get_report_bars()).ok(),
            "reportSlices" => serde_json::to_value(self.get_report_slices()).ok(),
            "opEditRow" => serde_json::to_value(self.get_op_edit_row()).ok(),
            "opEditCol" => serde_json::to_value(self.get_op_edit_col()).ok(),
            "opSelectedRow" => serde_json::to_value(self.get_op_selected_row()).ok(),
            "opEnsureRow" => serde_json::to_value(self.get_op_ensure_row()).ok(),
            "tcalYear" => serde_json::to_value(self.get_tcal_year()).ok(),
            "tcalMonth" => serde_json::to_value(self.get_tcal_month()).ok(),
            "tcalCells" => serde_json::to_value(self.get_tcal_cells()).ok(),
            "tcalToday" => serde_json::to_value(self.get_tcal_today()).ok(),
            "tcalVisible" => serde_json::to_value(self.get_tcal_visible()).ok(),
            "tcalcExpr" => serde_json::to_value(self.get_tcalc_expr()).ok(),
            "opCalYear" => serde_json::to_value(self.get_op_cal_year()).ok(),
            "opCalMonth" => serde_json::to_value(self.get_op_cal_month()).ok(),
            "opCalCells" => serde_json::to_value(self.get_op_cal_cells()).ok(),
            "opCalToday" => serde_json::to_value(self.get_op_cal_today()).ok(),
            "accCalYear" => serde_json::to_value(self.get_acc_cal_year()).ok(),
            "accCalMonth" => serde_json::to_value(self.get_acc_cal_month()).ok(),
            "accCalCells" => serde_json::to_value(self.get_acc_cal_cells()).ok(),
            "accCalToday" => serde_json::to_value(self.get_acc_cal_today()).ok(),
            "filterCalYear" => serde_json::to_value(self.get_filter_cal_year()).ok(),
            "filterCalMonth" => serde_json::to_value(self.get_filter_cal_month()).ok(),
            "filterCalCells" => serde_json::to_value(self.get_filter_cal_cells()).ok(),
            "filterCalToday" => serde_json::to_value(self.get_filter_cal_today()).ok(),
            "reportCalYear" => serde_json::to_value(self.get_report_cal_year()).ok(),
            "reportCalMonth" => serde_json::to_value(self.get_report_cal_month()).ok(),
            "reportCalCells" => serde_json::to_value(self.get_report_cal_cells()).ok(),
            "reportCalToday" => serde_json::to_value(self.get_report_cal_today()).ok(),
            "fsCalYear" => serde_json::to_value(self.get_fs_cal_year()).ok(),
            "fsCalMonth" => serde_json::to_value(self.get_fs_cal_month()).ok(),
            "fsCalCells" => serde_json::to_value(self.get_fs_cal_cells()).ok(),
            "fsCalToday" => serde_json::to_value(self.get_fs_cal_today()).ok(),
            "tipsVisible" => serde_json::to_value(self.get_tips_visible()).ok(),
            "tipsText" => serde_json::to_value(self.get_tips_text()).ok(),
            "tipsIndex" => serde_json::to_value(self.get_tips_index()).ok(),
            "tipsTotal" => serde_json::to_value(self.get_tips_total()).ok(),
            _ => None,
        }
    }

    /// Записывает свойство из JSON-патча фронтенда (черновики диалогов,
    /// индексы комбобоксов, параметры вида). Возвращает true при успехе.
    pub fn apply_patch(&self, key: &str, value: &Value) -> bool {
        match key {
            "menuActions" => match serde_json::from_value::<ModelRc<MenuAction>>(value.clone()) {
                Ok(v) => {
                    self.set_menu_actions(v);
                    true
                }
                Err(_) => false,
            },
            "menuAll" => match serde_json::from_value::<ModelRc<MenuAction>>(value.clone()) {
                Ok(v) => {
                    self.set_menu_all(v);
                    true
                }
                Err(_) => false,
            },
            "menuHeight" => match serde_json::from_value::<f32>(value.clone()) {
                Ok(v) => {
                    self.set_menu_height(v);
                    true
                }
                Err(_) => false,
            },
            "submenuHeight" => match serde_json::from_value::<f32>(value.clone()) {
                Ok(v) => {
                    self.set_submenu_height(v);
                    true
                }
                Err(_) => false,
            },
            "menuOpenId" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_menu_open_id(v);
                    true
                }
                Err(_) => false,
            },
            "menuSubmenuActive" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_menu_submenu_active(v);
                    true
                }
                Err(_) => false,
            },
            "menuDropX" => match serde_json::from_value::<f32>(value.clone()) {
                Ok(v) => {
                    self.set_menu_drop_x(v);
                    true
                }
                Err(_) => false,
            },
            "menuDropY" => match serde_json::from_value::<f32>(value.clone()) {
                Ok(v) => {
                    self.set_menu_drop_y(v);
                    true
                }
                Err(_) => false,
            },
            "tabs" => match serde_json::from_value::<ModelRc<TabInfo>>(value.clone()) {
                Ok(v) => {
                    self.set_tabs(v);
                    true
                }
                Err(_) => false,
            },
            "activeBookmarkGroup" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_active_bookmark_group(v);
                    true
                }
                Err(_) => false,
            },
            "groupDialogVisible" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_group_dialog_visible(v);
                    true
                }
                Err(_) => false,
            },
            "groupItems" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_group_items(v);
                    true
                }
                Err(_) => false,
            },
            "groupName" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_group_name(v);
                    true
                }
                Err(_) => false,
            },
            "groupTabTitle" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_group_tab_title(v);
                    true
                }
                Err(_) => false,
            },
            "groupTabIdx" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_group_tab_idx(v);
                    true
                }
                Err(_) => false,
            },
            "ops" => match serde_json::from_value::<ModelRc<OperationRow>>(value.clone()) {
                Ok(v) => {
                    self.set_ops(v);
                    true
                }
                Err(_) => false,
            },
            "sortArrows" => match serde_json::from_value::<ModelRc<SharedString>>(value.clone()) {
                Ok(v) => {
                    self.set_sort_arrows(v);
                    true
                }
                Err(_) => false,
            },
            "status" => match serde_json::from_value::<StatusInfo>(value.clone()) {
                Ok(v) => {
                    self.set_status(v);
                    true
                }
                Err(_) => false,
            },
            "dbTitle" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_db_title(v);
                    true
                }
                Err(_) => false,
            },
            "accounts" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_accounts(v);
                    true
                }
                Err(_) => false,
            },
            "categories" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_categories(v);
                    true
                }
                Err(_) => false,
            },
            "destinations" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_destinations(v);
                    true
                }
                Err(_) => false,
            },
            "addresses" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_addresses(v);
                    true
                }
                Err(_) => false,
            },
            "currencies" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_currencies(v);
                    true
                }
                Err(_) => false,
            },
            "flags" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_flags(v);
                    true
                }
                Err(_) => false,
            },
            "flagItems" => match serde_json::from_value::<ModelRc<FlagItem>>(value.clone()) {
                Ok(v) => {
                    self.set_flag_items(v);
                    true
                }
                Err(_) => false,
            },
            "parents" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_parents(v);
                    true
                }
                Err(_) => false,
            },
            "templates" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_templates(v);
                    true
                }
                Err(_) => false,
            },
            "opDraft" => match serde_json::from_value::<OpDraft>(value.clone()) {
                Ok(v) => {
                    self.set_op_draft(v);
                    true
                }
                Err(_) => false,
            },
            "opPropsDraft" => match serde_json::from_value::<OpPropsDraft>(value.clone()) {
                Ok(v) => {
                    self.set_op_props_draft(v);
                    true
                }
                Err(_) => false,
            },
            "opPropsVisible" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_op_props_visible(v);
                    true
                }
                Err(_) => false,
            },
            "opPropsOnlyTab" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_op_props_only_tab(v);
                    true
                }
                Err(_) => false,
            },
            "opPropsActiveTab" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_op_props_active_tab(v);
                    true
                }
                Err(_) => false,
            },
            "opPropsInfoDate" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_op_props_info_date(v);
                    true
                }
                Err(_) => false,
            },
            "opPropsInfoCategory" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_op_props_info_category(v);
                    true
                }
                Err(_) => false,
            },
            "opPropsInfoAddress" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_op_props_info_address(v);
                    true
                }
                Err(_) => false,
            },
            "opPropsInfoDestination" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_op_props_info_destination(v);
                    true
                }
                Err(_) => false,
            },
            "opPropsFlagsChecked" => match serde_json::from_value::<ModelRc<bool>>(value.clone()) {
                Ok(v) => {
                    self.set_op_props_flags_checked(v);
                    true
                }
                Err(_) => false,
            },
            "opPropsPeriodIndex" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_op_props_period_index(v);
                    true
                }
                Err(_) => false,
            },
            "opPropsSeqIndex" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_op_props_seq_index(v);
                    true
                }
                Err(_) => false,
            },
            "accountDraft" => match serde_json::from_value::<AccountDraft>(value.clone()) {
                Ok(v) => {
                    self.set_account_draft(v);
                    true
                }
                Err(_) => false,
            },
            "refDraft" => match serde_json::from_value::<RefDraft>(value.clone()) {
                Ok(v) => {
                    self.set_ref_draft(v);
                    true
                }
                Err(_) => false,
            },
            "rateDraft" => match serde_json::from_value::<RateDraft>(value.clone()) {
                Ok(v) => {
                    self.set_rate_draft(v);
                    true
                }
                Err(_) => false,
            },
            "filterDraft" => match serde_json::from_value::<FilterDraft>(value.clone()) {
                Ok(v) => {
                    self.set_filter_draft(v);
                    true
                }
                Err(_) => false,
            },
            "filterCategoryIds" => match serde_json::from_value::<ModelRc<i32>>(value.clone()) {
                Ok(v) => {
                    self.set_filter_category_ids(v);
                    true
                }
                Err(_) => false,
            },
            "bookmarkDraft" => match serde_json::from_value::<BookmarkDraft>(value.clone()) {
                Ok(v) => {
                    self.set_bookmark_draft(v);
                    true
                }
                Err(_) => false,
            },
            "reportDraft" => match serde_json::from_value::<ReportSettingsDraft>(value.clone()) {
                Ok(v) => {
                    self.set_report_draft(v);
                    true
                }
                Err(_) => false,
            },
            "opFlagsChecked" => match serde_json::from_value::<ModelRc<bool>>(value.clone()) {
                Ok(v) => {
                    self.set_op_flags_checked(v);
                    true
                }
                Err(_) => false,
            },
            "opTableFlagsChecked" => match serde_json::from_value::<ModelRc<bool>>(value.clone()) {
                Ok(v) => {
                    self.set_op_table_flags_checked(v);
                    true
                }
                Err(_) => false,
            },
            "calcExpr" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_calc_expr(v);
                    true
                }
                Err(_) => false,
            },
            "declarationDraft" => match serde_json::from_value::<DeclarationDraft>(value.clone()) {
                Ok(v) => {
                    self.set_declaration_draft(v);
                    true
                }
                Err(_) => false,
            },
            "declarationSourcesText" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_declaration_sources_text(v);
                    true
                }
                Err(_) => false,
            },
            "opDialogVisible" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_op_dialog_visible(v);
                    true
                }
                Err(_) => false,
            },
            "accountDialogVisible" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_account_dialog_visible(v);
                    true
                }
                Err(_) => false,
            },
            "refDialogVisible" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_ref_dialog_visible(v);
                    true
                }
                Err(_) => false,
            },
            "currencyDialogVisible" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_currency_dialog_visible(v);
                    true
                }
                Err(_) => false,
            },
            "filterDialogVisible" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_filter_dialog_visible(v);
                    true
                }
                Err(_) => false,
            },
            "bookmarkDialogVisible" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_bookmark_dialog_visible(v);
                    true
                }
                Err(_) => false,
            },
            "bookmarkAddVisible" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_bookmark_add_visible(v);
                    true
                }
                Err(_) => false,
            },
            "bookmarkAddKind" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_bookmark_add_kind(v);
                    true
                }
                Err(_) => false,
            },
            "reportDialogVisible" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_report_dialog_visible(v);
                    true
                }
                Err(_) => false,
            },
            "reportViewerVisible" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_report_viewer_visible(v);
                    true
                }
                Err(_) => false,
            },
            "declarationDialogVisible" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_declaration_dialog_visible(v);
                    true
                }
                Err(_) => false,
            },
            "messageVisible" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_message_visible(v);
                    true
                }
                Err(_) => false,
            },
            "messageTitle" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_message_title(v);
                    true
                }
                Err(_) => false,
            },
            "messageText" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_message_text(v);
                    true
                }
                Err(_) => false,
            },
            "refKind" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_ref_kind(v);
                    true
                }
                Err(_) => false,
            },
            "refList" => match serde_json::from_value::<ModelRc<RefRow>>(value.clone()) {
                Ok(v) => {
                    self.set_ref_list(v);
                    true
                }
                Err(_) => false,
            },
            "refParents" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_ref_parents(v);
                    true
                }
                Err(_) => false,
            },
            "refSelectedIdx" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_ref_selected_idx(v);
                    true
                }
                Err(_) => false,
            },
            "refIdxParent" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_ref_idx_parent(v);
                    true
                }
                Err(_) => false,
            },
            "viewTabsTop" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_view_tabs_top(v);
                    true
                }
                Err(_) => false,
            },
            "viewTabIcons" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_view_tab_icons(v);
                    true
                }
                Err(_) => false,
            },
            "viewToolbar" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_view_toolbar(v);
                    true
                }
                Err(_) => false,
            },
            "viewInfo" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_view_info(v);
                    true
                }
                Err(_) => false,
            },
            "viewTooltips" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_view_tooltips(v);
                    true
                }
                Err(_) => false,
            },
            "viewBigButtons" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_view_big_buttons(v);
                    true
                }
                Err(_) => false,
            },
            "viewBwButtons" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_view_bw_buttons(v);
                    true
                }
                Err(_) => false,
            },
            "viewStripes" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_view_stripes(v);
                    true
                }
                Err(_) => false,
            },
            "submenuActions" => match serde_json::from_value::<ModelRc<MenuAction>>(value.clone()) {
                Ok(v) => {
                    self.set_submenu_actions(v);
                    true
                }
                Err(_) => false,
            },
            "settingsVisible" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_settings_visible(v);
                    true
                }
                Err(_) => false,
            },
            "settingsTab" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_settings_tab(v);
                    true
                }
                Err(_) => false,
            },
            "settingsOnlyTab" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_settings_only_tab(v);
                    true
                }
                Err(_) => false,
            },
            "bmSortOp" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_bm_sort_op(v);
                    true
                }
                Err(_) => false,
            },
            "settingsRates" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_settings_rates(v);
                    true
                }
                Err(_) => false,
            },
            "generalSettingsVisible" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_general_settings_visible(v);
                    true
                }
                Err(_) => false,
            },
            "generalSettingsTab" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_general_settings_tab(v);
                    true
                }
                Err(_) => false,
            },
            "genShowStart" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_gen_show_start(v);
                    true
                }
                Err(_) => false,
            },
            "genStartKind" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_gen_start_kind(v);
                    true
                }
                Err(_) => false,
            },
            "genStriped" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_gen_striped(v);
                    true
                }
                Err(_) => false,
            },
            "genColorA" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_gen_color_a(v);
                    true
                }
                Err(_) => false,
            },
            "genColorB" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_gen_color_b(v);
                    true
                }
                Err(_) => false,
            },
            "genSortWithinDay" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_gen_sort_within_day(v);
                    true
                }
                Err(_) => false,
            },
            "genThousandSep" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_gen_thousand_sep(v);
                    true
                }
                Err(_) => false,
            },
            "genUseDebts" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_gen_use_debts(v);
                    true
                }
                Err(_) => false,
            },
            "genBackupData" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_gen_backup_data(v);
                    true
                }
                Err(_) => false,
            },
            "genAutosaveData" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_gen_autosave_data(v);
                    true
                }
                Err(_) => false,
            },
            "genAutosaveIdx" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_gen_autosave_idx(v);
                    true
                }
                Err(_) => false,
            },
            "genLangIdx" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_gen_lang_idx(v);
                    true
                }
                Err(_) => false,
            },
            "genPwdEnabled" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_gen_pwd_enabled(v);
                    true
                }
                Err(_) => false,
            },
            "genPwdOld" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_gen_pwd_old(v);
                    true
                }
                Err(_) => false,
            },
            "genPwdNew" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_gen_pwd_new(v);
                    true
                }
                Err(_) => false,
            },
            "genPwdConfirm" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_gen_pwd_confirm(v);
                    true
                }
                Err(_) => false,
            },
            "genConfirmDelOp" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_gen_confirm_del_op(v);
                    true
                }
                Err(_) => false,
            },
            "genConfirmDelList" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_gen_confirm_del_list(v);
                    true
                }
                Err(_) => false,
            },
            "genConfirmAddBookmark" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_gen_confirm_add_bookmark(v);
                    true
                }
                Err(_) => false,
            },
            "genConfirmExit" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_gen_confirm_exit(v);
                    true
                }
                Err(_) => false,
            },
            "genConfirmSaveExit" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_gen_confirm_save_exit(v);
                    true
                }
                Err(_) => false,
            },
            "genMsgPeriodic" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_gen_msg_periodic(v);
                    true
                }
                Err(_) => false,
            },
            "genMsgAccrual" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_gen_msg_accrual(v);
                    true
                }
                Err(_) => false,
            },
            "genMsgDebtDue" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_gen_msg_debt_due(v);
                    true
                }
                Err(_) => false,
            },
            "genMsgMarkAccrual" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_gen_msg_mark_accrual(v);
                    true
                }
                Err(_) => false,
            },
            "genMsgMarkIdx" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_gen_msg_mark_idx(v);
                    true
                }
                Err(_) => false,
            },
            "settingsBookmarks" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_settings_bookmarks(v);
                    true
                }
                Err(_) => false,
            },
            "settingsBookmarkSelect" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_settings_bookmark_select(v);
                    true
                }
                Err(_) => false,
            },
            "settingsBookmarkAdding" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_settings_bookmark_adding(v);
                    true
                }
                Err(_) => false,
            },
            "settingsBookmarkDraft" => match serde_json::from_value::<BookmarkDraft>(value.clone()) {
                Ok(v) => {
                    self.set_settings_bookmark_draft(v);
                    true
                }
                Err(_) => false,
            },
            "settingsBookmarkCols" => match serde_json::from_value::<ModelRc<SharedString>>(value.clone()) {
                Ok(v) => {
                    self.set_settings_bookmark_cols(v);
                    true
                }
                Err(_) => false,
            },
            "settingsBookmarkColChecked" => match serde_json::from_value::<ModelRc<bool>>(value.clone()) {
                Ok(v) => {
                    self.set_settings_bookmark_col_checked(v);
                    true
                }
                Err(_) => false,
            },
            "settingsSections" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_settings_sections(v);
                    true
                }
                Err(_) => false,
            },
            "settingsSectionSelect" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_settings_section_select(v);
                    true
                }
                Err(_) => false,
            },
            "settingsSectionAdding" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_settings_section_adding(v);
                    true
                }
                Err(_) => false,
            },
            "settingsSectionDraft" => match serde_json::from_value::<SectionDraft>(value.clone()) {
                Ok(v) => {
                    self.set_settings_section_draft(v);
                    true
                }
                Err(_) => false,
            },
            "settingsAccs" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_settings_accs(v);
                    true
                }
                Err(_) => false,
            },
            "settingsAccSelect" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_settings_acc_select(v);
                    true
                }
                Err(_) => false,
            },
            "settingsAccAdding" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_settings_acc_adding(v);
                    true
                }
                Err(_) => false,
            },
            "settingsAccDraft" => match serde_json::from_value::<AccSettingsDraft>(value.clone()) {
                Ok(v) => {
                    self.set_settings_acc_draft(v);
                    true
                }
                Err(_) => false,
            },
            "settingsAccIdxCurrency" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_settings_acc_idx_currency(v);
                    true
                }
                Err(_) => false,
            },
            "settingsAccIdxOwner" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_settings_acc_idx_owner(v);
                    true
                }
                Err(_) => false,
            },
            "asCalYear" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_as_cal_year(v);
                    true
                }
                Err(_) => false,
            },
            "asCalMonth" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_as_cal_month(v);
                    true
                }
                Err(_) => false,
            },
            "asCalCells" => match serde_json::from_value::<ModelRc<SharedString>>(value.clone()) {
                Ok(v) => {
                    self.set_as_cal_cells(v);
                    true
                }
                Err(_) => false,
            },
            "asCalToday" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_as_cal_today(v);
                    true
                }
                Err(_) => false,
            },
            "settingsCats" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_settings_cats(v);
                    true
                }
                Err(_) => false,
            },
            "settingsCatSelect" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_settings_cat_select(v);
                    true
                }
                Err(_) => false,
            },
            "settingsCatAdding" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_settings_cat_adding(v);
                    true
                }
                Err(_) => false,
            },
            "settingsCatDraft" => match serde_json::from_value::<CatSettingsDraft>(value.clone()) {
                Ok(v) => {
                    self.set_settings_cat_draft(v);
                    true
                }
                Err(_) => false,
            },
            "settingsDests" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_settings_dests(v);
                    true
                }
                Err(_) => false,
            },
            "settingsDestSelect" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_settings_dest_select(v);
                    true
                }
                Err(_) => false,
            },
            "settingsDestAdding" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_settings_dest_adding(v);
                    true
                }
                Err(_) => false,
            },
            "settingsDestDraft" => match serde_json::from_value::<DestSettingsDraft>(value.clone()) {
                Ok(v) => {
                    self.set_settings_dest_draft(v);
                    true
                }
                Err(_) => false,
            },
            "settingsAddrs" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_settings_addrs(v);
                    true
                }
                Err(_) => false,
            },
            "settingsAddrSelect" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_settings_addr_select(v);
                    true
                }
                Err(_) => false,
            },
            "settingsAddrAdding" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_settings_addr_adding(v);
                    true
                }
                Err(_) => false,
            },
            "settingsAddrReq" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_settings_addr_req(v);
                    true
                }
                Err(_) => false,
            },
            "settingsAddrDraft" => match serde_json::from_value::<AddrSettingsDraft>(value.clone()) {
                Ok(v) => {
                    self.set_settings_addr_draft(v);
                    true
                }
                Err(_) => false,
            },
            "settingsCurList" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_settings_cur_list(v);
                    true
                }
                Err(_) => false,
            },
            "settingsCurSelect" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_settings_cur_select(v);
                    true
                }
                Err(_) => false,
            },
            "settingsCurAdding" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_settings_cur_adding(v);
                    true
                }
                Err(_) => false,
            },
            "settingsCurDraft" => match serde_json::from_value::<CurrencyDraft>(value.clone()) {
                Ok(v) => {
                    self.set_settings_cur_draft(v);
                    true
                }
                Err(_) => false,
            },
            "settingsCurRates" => match serde_json::from_value::<ModelRc<CurRateRow>>(value.clone()) {
                Ok(v) => {
                    self.set_settings_cur_rates(v);
                    true
                }
                Err(_) => false,
            },
            "settingsCurRateSelect" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_settings_cur_rate_select(v);
                    true
                }
                Err(_) => false,
            },
            "settingsCurRateLoading" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_settings_cur_rate_loading(v);
                    true
                }
                Err(_) => false,
            },
            "settingsCurStatus" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_settings_cur_status(v);
                    true
                }
                Err(_) => false,
            },
            "settingsFlags" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_settings_flags(v);
                    true
                }
                Err(_) => false,
            },
            "settingsFlagSelect" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_settings_flag_select(v);
                    true
                }
                Err(_) => false,
            },
            "settingsFlagAdding" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_settings_flag_adding(v);
                    true
                }
                Err(_) => false,
            },
            "settingsFlagDraft" => match serde_json::from_value::<FlagSettingsDraft>(value.clone()) {
                Ok(v) => {
                    self.set_settings_flag_draft(v);
                    true
                }
                Err(_) => false,
            },
            "filterSettingsVisible" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_filter_settings_visible(v);
                    true
                }
                Err(_) => false,
            },
            "filterSettings" => match serde_json::from_value::<FilterSettings>(value.clone()) {
                Ok(v) => {
                    self.set_filter_settings(v);
                    true
                }
                Err(_) => false,
            },
            "filterTemplates" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_filter_templates(v);
                    true
                }
                Err(_) => false,
            },
            "filterTemplateIdx" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_filter_template_idx(v);
                    true
                }
                Err(_) => false,
            },
            "filterCurrencies" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_filter_currencies(v);
                    true
                }
                Err(_) => false,
            },
            "filterCurrencyIdx" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_filter_currency_idx(v);
                    true
                }
                Err(_) => false,
            },
            "filterPeriodIdx" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_filter_period_idx(v);
                    true
                }
                Err(_) => false,
            },
            "filterList" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_filter_list(v);
                    true
                }
                Err(_) => false,
            },
            "filterChecked" => match serde_json::from_value::<ModelRc<bool>>(value.clone()) {
                Ok(v) => {
                    self.set_filter_checked(v);
                    true
                }
                Err(_) => false,
            },
            "tableColDate" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_table_col_date(v);
                    true
                }
                Err(_) => false,
            },
            "tableColCategory" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_table_col_category(v);
                    true
                }
                Err(_) => false,
            },
            "tableColContents" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_table_col_contents(v);
                    true
                }
                Err(_) => false,
            },
            "tableColAddress" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_table_col_address(v);
                    true
                }
                Err(_) => false,
            },
            "tableColDestination" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_table_col_destination(v);
                    true
                }
                Err(_) => false,
            },
            "tableColExpense" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_table_col_expense(v);
                    true
                }
                Err(_) => false,
            },
            "tableColIncome" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_table_col_income(v);
                    true
                }
                Err(_) => false,
            },
            "tableColBalance" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_table_col_balance(v);
                    true
                }
                Err(_) => false,
            },
            "tableColCurrency" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_table_col_currency(v);
                    true
                }
                Err(_) => false,
            },
            "tableColRub" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_table_col_rub(v);
                    true
                }
                Err(_) => false,
            },
            "tableColFlags" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_table_col_flags(v);
                    true
                }
                Err(_) => false,
            },
            "tableColNotes" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_table_col_notes(v);
                    true
                }
                Err(_) => false,
            },
            "tableColAccount" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_table_col_account(v);
                    true
                }
                Err(_) => false,
            },
            "opIdxAccount" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_op_idx_account(v);
                    true
                }
                Err(_) => false,
            },
            "opIdxCategory" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_op_idx_category(v);
                    true
                }
                Err(_) => false,
            },
            "opIdxDestination" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_op_idx_destination(v);
                    true
                }
                Err(_) => false,
            },
            "opIdxAddress" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_op_idx_address(v);
                    true
                }
                Err(_) => false,
            },
            "opIdxCurrency" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_op_idx_currency(v);
                    true
                }
                Err(_) => false,
            },
            "opIdxPeriod" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_op_idx_period(v);
                    true
                }
                Err(_) => false,
            },
            "opTransferMode" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_op_transfer_mode(v);
                    true
                }
                Err(_) => false,
            },
            "opIdxToAccount" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_op_idx_to_account(v);
                    true
                }
                Err(_) => false,
            },
            "accIdxCurrency" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_acc_idx_currency(v);
                    true
                }
                Err(_) => false,
            },
            "accIdxParent" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_acc_idx_parent(v);
                    true
                }
                Err(_) => false,
            },
            "curSelected" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_cur_selected(v);
                    true
                }
                Err(_) => false,
            },
            "curName" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_cur_name(v);
                    true
                }
                Err(_) => false,
            },
            "curIso" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_cur_iso(v);
                    true
                }
                Err(_) => false,
            },
            "curDigits" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_cur_digits(v);
                    true
                }
                Err(_) => false,
            },
            "curNational" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_cur_national(v);
                    true
                }
                Err(_) => false,
            },
            "rates" => match serde_json::from_value::<ModelRc<RateDraft>>(value.clone()) {
                Ok(v) => {
                    self.set_rates(v);
                    true
                }
                Err(_) => false,
            },
            "filterIdxAccount" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_filter_idx_account(v);
                    true
                }
                Err(_) => false,
            },
            "filterIdxCategory" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_filter_idx_category(v);
                    true
                }
                Err(_) => false,
            },
            "filterIdxDestination" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_filter_idx_destination(v);
                    true
                }
                Err(_) => false,
            },
            "filterIdxAddress" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_filter_idx_address(v);
                    true
                }
                Err(_) => false,
            },
            "filterIdxFlag" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_filter_idx_flag(v);
                    true
                }
                Err(_) => false,
            },
            "filterIdxDirection" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_filter_idx_direction(v);
                    true
                }
                Err(_) => false,
            },
            "bookmarkSelectedIdx" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_bookmark_selected_idx(v);
                    true
                }
                Err(_) => false,
            },
            "reportIdxType" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_report_idx_type(v);
                    true
                }
                Err(_) => false,
            },
            "reportIdxPeriod" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_report_idx_period(v);
                    true
                }
                Err(_) => false,
            },
            "reportIdxCurrency" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_report_idx_currency(v);
                    true
                }
                Err(_) => false,
            },
            "reportIdxAccount" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_report_idx_account(v);
                    true
                }
                Err(_) => false,
            },
            "reportIdxCategory" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_report_idx_category(v);
                    true
                }
                Err(_) => false,
            },
            "reportIdxDestination" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_report_idx_destination(v);
                    true
                }
                Err(_) => false,
            },
            "reportIdxAddress" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_report_idx_address(v);
                    true
                }
                Err(_) => false,
            },
            "reportIdxFlag" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_report_idx_flag(v);
                    true
                }
                Err(_) => false,
            },
            "reportIdxTemplate" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_report_idx_template(v);
                    true
                }
                Err(_) => false,
            },
            "reportFilterType" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_report_filter_type(v);
                    true
                }
                Err(_) => false,
            },
            "reportFilterItems" => match serde_json::from_value::<ModelRc<ComboItem>>(value.clone()) {
                Ok(v) => {
                    self.set_report_filter_items(v);
                    true
                }
                Err(_) => false,
            },
            "reportFilterChecked" => match serde_json::from_value::<ModelRc<bool>>(value.clone()) {
                Ok(v) => {
                    self.set_report_filter_checked(v);
                    true
                }
                Err(_) => false,
            },
            "reportTitle" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_report_title(v);
                    true
                }
                Err(_) => false,
            },
            "reportTab" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_report_tab(v);
                    true
                }
                Err(_) => false,
            },
            "reportRows" => match serde_json::from_value::<ModelRc<ReportRow>>(value.clone()) {
                Ok(v) => {
                    self.set_report_rows(v);
                    true
                }
                Err(_) => false,
            },
            "reportMaxValue" => match serde_json::from_value::<f32>(value.clone()) {
                Ok(v) => {
                    self.set_report_max_value(v);
                    true
                }
                Err(_) => false,
            },
            "reportBars" => match serde_json::from_value::<ModelRc<ChartBar>>(value.clone()) {
                Ok(v) => {
                    self.set_report_bars(v);
                    true
                }
                Err(_) => false,
            },
            "reportSlices" => match serde_json::from_value::<ModelRc<ChartSlice>>(value.clone()) {
                Ok(v) => {
                    self.set_report_slices(v);
                    true
                }
                Err(_) => false,
            },
            "opEditRow" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_op_edit_row(v);
                    true
                }
                Err(_) => false,
            },
            "opEditCol" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_op_edit_col(v);
                    true
                }
                Err(_) => false,
            },
            "opSelectedRow" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_op_selected_row(v);
                    true
                }
                Err(_) => false,
            },
            "opEnsureRow" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_op_ensure_row(v);
                    true
                }
                Err(_) => false,
            },
            "tcalYear" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_tcal_year(v);
                    true
                }
                Err(_) => false,
            },
            "tcalMonth" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_tcal_month(v);
                    true
                }
                Err(_) => false,
            },
            "tcalCells" => match serde_json::from_value::<ModelRc<SharedString>>(value.clone()) {
                Ok(v) => {
                    self.set_tcal_cells(v);
                    true
                }
                Err(_) => false,
            },
            "tcalToday" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_tcal_today(v);
                    true
                }
                Err(_) => false,
            },
            "tcalVisible" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_tcal_visible(v);
                    true
                }
                Err(_) => false,
            },
            "tcalcExpr" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_tcalc_expr(v);
                    true
                }
                Err(_) => false,
            },
            "opCalYear" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_op_cal_year(v);
                    true
                }
                Err(_) => false,
            },
            "opCalMonth" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_op_cal_month(v);
                    true
                }
                Err(_) => false,
            },
            "opCalCells" => match serde_json::from_value::<ModelRc<SharedString>>(value.clone()) {
                Ok(v) => {
                    self.set_op_cal_cells(v);
                    true
                }
                Err(_) => false,
            },
            "opCalToday" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_op_cal_today(v);
                    true
                }
                Err(_) => false,
            },
            "accCalYear" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_acc_cal_year(v);
                    true
                }
                Err(_) => false,
            },
            "accCalMonth" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_acc_cal_month(v);
                    true
                }
                Err(_) => false,
            },
            "accCalCells" => match serde_json::from_value::<ModelRc<SharedString>>(value.clone()) {
                Ok(v) => {
                    self.set_acc_cal_cells(v);
                    true
                }
                Err(_) => false,
            },
            "accCalToday" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_acc_cal_today(v);
                    true
                }
                Err(_) => false,
            },
            "filterCalYear" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_filter_cal_year(v);
                    true
                }
                Err(_) => false,
            },
            "filterCalMonth" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_filter_cal_month(v);
                    true
                }
                Err(_) => false,
            },
            "filterCalCells" => match serde_json::from_value::<ModelRc<SharedString>>(value.clone()) {
                Ok(v) => {
                    self.set_filter_cal_cells(v);
                    true
                }
                Err(_) => false,
            },
            "filterCalToday" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_filter_cal_today(v);
                    true
                }
                Err(_) => false,
            },
            "reportCalYear" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_report_cal_year(v);
                    true
                }
                Err(_) => false,
            },
            "reportCalMonth" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_report_cal_month(v);
                    true
                }
                Err(_) => false,
            },
            "reportCalCells" => match serde_json::from_value::<ModelRc<SharedString>>(value.clone()) {
                Ok(v) => {
                    self.set_report_cal_cells(v);
                    true
                }
                Err(_) => false,
            },
            "reportCalToday" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_report_cal_today(v);
                    true
                }
                Err(_) => false,
            },
            "fsCalYear" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_fs_cal_year(v);
                    true
                }
                Err(_) => false,
            },
            "fsCalMonth" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_fs_cal_month(v);
                    true
                }
                Err(_) => false,
            },
            "fsCalCells" => match serde_json::from_value::<ModelRc<SharedString>>(value.clone()) {
                Ok(v) => {
                    self.set_fs_cal_cells(v);
                    true
                }
                Err(_) => false,
            },
            "fsCalToday" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_fs_cal_today(v);
                    true
                }
                Err(_) => false,
            },
            "tipsVisible" => match serde_json::from_value::<bool>(value.clone()) {
                Ok(v) => {
                    self.set_tips_visible(v);
                    true
                }
                Err(_) => false,
            },
            "tipsText" => match serde_json::from_value::<SharedString>(value.clone()) {
                Ok(v) => {
                    self.set_tips_text(v);
                    true
                }
                Err(_) => false,
            },
            "tipsIndex" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_tips_index(v);
                    true
                }
                Err(_) => false,
            },
            "tipsTotal" => match serde_json::from_value::<i32>(value.clone()) {
                Ok(v) => {
                    self.set_tips_total(v);
                    true
                }
                Err(_) => false,
            },
            _ => false,
        }
    }

    /// Текущие версии моделей-списков.
    fn model_versions(&self) -> Vec<(&'static str, u64)> {
        vec![
            ("menuActions", self.get_menu_actions().version()),
            ("menuAll", self.get_menu_all().version()),
            ("tabs", self.get_tabs().version()),
            ("groupItems", self.get_group_items().version()),
            ("ops", self.get_ops().version()),
            ("sortArrows", self.get_sort_arrows().version()),
            ("accounts", self.get_accounts().version()),
            ("categories", self.get_categories().version()),
            ("destinations", self.get_destinations().version()),
            ("addresses", self.get_addresses().version()),
            ("currencies", self.get_currencies().version()),
            ("flags", self.get_flags().version()),
            ("flagItems", self.get_flag_items().version()),
            ("parents", self.get_parents().version()),
            ("templates", self.get_templates().version()),
            ("opPropsFlagsChecked", self.get_op_props_flags_checked().version()),
            ("filterCategoryIds", self.get_filter_category_ids().version()),
            ("opFlagsChecked", self.get_op_flags_checked().version()),
            ("opTableFlagsChecked", self.get_op_table_flags_checked().version()),
            ("refList", self.get_ref_list().version()),
            ("refParents", self.get_ref_parents().version()),
            ("submenuActions", self.get_submenu_actions().version()),
            ("settingsBookmarks", self.get_settings_bookmarks().version()),
            ("settingsBookmarkCols", self.get_settings_bookmark_cols().version()),
            ("settingsBookmarkColChecked", self.get_settings_bookmark_col_checked().version()),
            ("settingsSections", self.get_settings_sections().version()),
            ("settingsAccs", self.get_settings_accs().version()),
            ("asCalCells", self.get_as_cal_cells().version()),
            ("settingsCats", self.get_settings_cats().version()),
            ("settingsDests", self.get_settings_dests().version()),
            ("settingsAddrs", self.get_settings_addrs().version()),
            ("settingsCurList", self.get_settings_cur_list().version()),
            ("settingsCurRates", self.get_settings_cur_rates().version()),
            ("settingsFlags", self.get_settings_flags().version()),
            ("filterTemplates", self.get_filter_templates().version()),
            ("filterCurrencies", self.get_filter_currencies().version()),
            ("filterList", self.get_filter_list().version()),
            ("filterChecked", self.get_filter_checked().version()),
            ("rates", self.get_rates().version()),
            ("reportFilterItems", self.get_report_filter_items().version()),
            ("reportFilterChecked", self.get_report_filter_checked().version()),
            ("reportRows", self.get_report_rows().version()),
            ("reportBars", self.get_report_bars().version()),
            ("reportSlices", self.get_report_slices().version()),
            ("tcalCells", self.get_tcal_cells().version()),
            ("opCalCells", self.get_op_cal_cells().version()),
            ("accCalCells", self.get_acc_cal_cells().version()),
            ("filterCalCells", self.get_filter_cal_cells().version()),
            ("reportCalCells", self.get_report_cal_cells().version()),
            ("fsCalCells", self.get_fs_cal_cells().version()),
        ]
    }

    /// Полное состояние окна (первая загрузка фронтенда).
    pub fn full_state(&self) -> Value {
        let mut map = Map::new();
        for key in PROP_KEYS {
            if let Some(value) = self.serialize_prop(key) {
                map.insert((*key).to_string(), value);
            }
        }
        self.remember_models();
        Value::Object(map)
    }

    /// Изменившиеся с прошлого вызова свойства.
    pub fn take_patches(&self) -> Value {
        let mut map = Map::new();
        let keys: Vec<&'static str> = {
            let mut dirty = self.dirty.lock().unwrap_or_else(|e| e.into_inner());
            dirty.drain().collect()
        };
        for key in keys {
            if let Some(value) = self.serialize_prop(key) {
                map.insert(key.to_string(), value);
            }
        }
        for (key, version) in self.model_versions() {
            let changed = {
                let last = self.last_models.lock().unwrap_or_else(|e| e.into_inner());
                !last.iter().any(|(k, v)| *k == key && *v == version)
            };
            if changed {
                if let Some(value) = self.serialize_prop(key) {
                    map.insert(key.to_string(), value);
                }
            }
        }
        self.remember_models();
        Value::Object(map)
    }

    fn remember_models(&self) {
        let current = self.model_versions();
        let mut last = self.last_models.lock().unwrap_or_else(|e| e.into_inner());
        *last = current;
    }
}

/// Ключи всех свойств в порядке объявления во фронтенде.
pub const PROP_KEYS: &[&str] = &[
    "menuActions",
    "menuAll",
    "menuHeight",
    "submenuHeight",
    "menuOpenId",
    "menuSubmenuActive",
    "menuDropX",
    "menuDropY",
    "tabs",
    "activeBookmarkGroup",
    "groupDialogVisible",
    "groupItems",
    "groupName",
    "groupTabTitle",
    "groupTabIdx",
    "ops",
    "sortArrows",
    "status",
    "dbTitle",
    "accounts",
    "categories",
    "destinations",
    "addresses",
    "currencies",
    "flags",
    "flagItems",
    "parents",
    "templates",
    "opDraft",
    "opPropsDraft",
    "opPropsVisible",
    "opPropsOnlyTab",
    "opPropsActiveTab",
    "opPropsInfoDate",
    "opPropsInfoCategory",
    "opPropsInfoAddress",
    "opPropsInfoDestination",
    "opPropsFlagsChecked",
    "opPropsPeriodIndex",
    "opPropsSeqIndex",
    "accountDraft",
    "refDraft",
    "rateDraft",
    "filterDraft",
    "filterCategoryIds",
    "bookmarkDraft",
    "reportDraft",
    "opFlagsChecked",
    "opTableFlagsChecked",
    "calcExpr",
    "declarationDraft",
    "declarationSourcesText",
    "opDialogVisible",
    "accountDialogVisible",
    "refDialogVisible",
    "currencyDialogVisible",
    "filterDialogVisible",
    "bookmarkDialogVisible",
    "bookmarkAddVisible",
    "bookmarkAddKind",
    "reportDialogVisible",
    "reportViewerVisible",
    "declarationDialogVisible",
    "messageVisible",
    "messageTitle",
    "messageText",
    "refKind",
    "refList",
    "refParents",
    "refSelectedIdx",
    "refIdxParent",
    "viewTabsTop",
    "viewTabIcons",
    "viewToolbar",
    "viewInfo",
    "viewTooltips",
    "viewBigButtons",
    "viewBwButtons",
    "viewStripes",
    "submenuActions",
    "settingsVisible",
    "settingsTab",
    "settingsOnlyTab",
    "bmSortOp",
    "settingsRates",
    "generalSettingsVisible",
    "generalSettingsTab",
    "genShowStart",
    "genStartKind",
    "genStriped",
    "genColorA",
    "genColorB",
    "genSortWithinDay",
    "genThousandSep",
    "genUseDebts",
    "genBackupData",
    "genAutosaveData",
    "genAutosaveIdx",
    "genLangIdx",
    "genPwdEnabled",
    "genPwdOld",
    "genPwdNew",
    "genPwdConfirm",
    "genConfirmDelOp",
    "genConfirmDelList",
    "genConfirmAddBookmark",
    "genConfirmExit",
    "genConfirmSaveExit",
    "genMsgPeriodic",
    "genMsgAccrual",
    "genMsgDebtDue",
    "genMsgMarkAccrual",
    "genMsgMarkIdx",
    "settingsBookmarks",
    "settingsBookmarkSelect",
    "settingsBookmarkAdding",
    "settingsBookmarkDraft",
    "settingsBookmarkCols",
    "settingsBookmarkColChecked",
    "settingsSections",
    "settingsSectionSelect",
    "settingsSectionAdding",
    "settingsSectionDraft",
    "settingsAccs",
    "settingsAccSelect",
    "settingsAccAdding",
    "settingsAccDraft",
    "settingsAccIdxCurrency",
    "settingsAccIdxOwner",
    "asCalYear",
    "asCalMonth",
    "asCalCells",
    "asCalToday",
    "settingsCats",
    "settingsCatSelect",
    "settingsCatAdding",
    "settingsCatDraft",
    "settingsDests",
    "settingsDestSelect",
    "settingsDestAdding",
    "settingsDestDraft",
    "settingsAddrs",
    "settingsAddrSelect",
    "settingsAddrAdding",
    "settingsAddrReq",
    "settingsAddrDraft",
    "settingsCurList",
    "settingsCurSelect",
    "settingsCurAdding",
    "settingsCurDraft",
    "settingsCurRates",
    "settingsCurRateSelect",
    "settingsCurRateLoading",
    "settingsCurStatus",
    "settingsFlags",
    "settingsFlagSelect",
    "settingsFlagAdding",
    "settingsFlagDraft",
    "filterSettingsVisible",
    "filterSettings",
    "filterTemplates",
    "filterTemplateIdx",
    "filterCurrencies",
    "filterCurrencyIdx",
    "filterPeriodIdx",
    "filterList",
    "filterChecked",
    "tableColDate",
    "tableColCategory",
    "tableColContents",
    "tableColAddress",
    "tableColDestination",
    "tableColExpense",
    "tableColIncome",
    "tableColBalance",
    "tableColCurrency",
    "tableColRub",
    "tableColFlags",
    "tableColNotes",
    "tableColAccount",
    "opIdxAccount",
    "opIdxCategory",
    "opIdxDestination",
    "opIdxAddress",
    "opIdxCurrency",
    "opIdxPeriod",
    "opTransferMode",
    "opIdxToAccount",
    "accIdxCurrency",
    "accIdxParent",
    "curSelected",
    "curName",
    "curIso",
    "curDigits",
    "curNational",
    "rates",
    "filterIdxAccount",
    "filterIdxCategory",
    "filterIdxDestination",
    "filterIdxAddress",
    "filterIdxFlag",
    "filterIdxDirection",
    "bookmarkSelectedIdx",
    "reportIdxType",
    "reportIdxPeriod",
    "reportIdxCurrency",
    "reportIdxAccount",
    "reportIdxCategory",
    "reportIdxDestination",
    "reportIdxAddress",
    "reportIdxFlag",
    "reportIdxTemplate",
    "reportFilterType",
    "reportFilterItems",
    "reportFilterChecked",
    "reportTitle",
    "reportTab",
    "reportRows",
    "reportMaxValue",
    "reportBars",
    "reportSlices",
    "opEditRow",
    "opEditCol",
    "opSelectedRow",
    "opEnsureRow",
    "tcalYear",
    "tcalMonth",
    "tcalCells",
    "tcalToday",
    "tcalVisible",
    "tcalcExpr",
    "opCalYear",
    "opCalMonth",
    "opCalCells",
    "opCalToday",
    "accCalYear",
    "accCalMonth",
    "accCalCells",
    "accCalToday",
    "filterCalYear",
    "filterCalMonth",
    "filterCalCells",
    "filterCalToday",
    "reportCalYear",
    "reportCalMonth",
    "reportCalCells",
    "reportCalToday",
    "fsCalYear",
    "fsCalMonth",
    "fsCalCells",
    "fsCalToday",
    "tipsVisible",
    "tipsText",
    "tipsIndex",
    "tipsTotal",
];
