//! Состояние окна программы: свойства интерфейса и доставка изменений во фронтенд.
//!
//! Свойства перечислены один раз — в таблице `ui_state!` в конце файла;
//! геттеры, сеттеры, сериализация в JSON и приём патчей строятся макросом.
//! Доменный код читает и пишет свойства через `get_*`/`set_*`, слой Tauri
//! забирает изменившееся (`take_patches`) и отправляет во фронтенд.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard};

use serde_json::{Map, Value};

use crate::ui_model::ListModel;
use crate::state_types::*;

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
    fn lock(&self) -> MutexGuard<'_, Data> {
        self.data.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn mark(&self, key: &'static str) {
        self.dirty.lock().unwrap_or_else(|e| e.into_inner()).insert(key);
    }

    /// Полное состояние окна (первая загрузка фронтенда).
    pub(crate) fn full_state(&self) -> Value {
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
    pub(crate) fn take_patches(&self) -> Value {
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

/// Строит модель свойств окна по таблице объявлений.
///
/// Свойства сгруппированы по доменам: `домен СостояниеДомена { values { ... } models { ... } }`.
/// Формат записи: `"ключФронтенда" поле, get_поле, set_поле: Тип = значение;`.
/// Данные каждого домена лежат в отдельной структуре, а временные геттеры и
/// сеттеры на `MainWindow` обращаются к ней. Свойства-списки (`models`)
/// дополнительно версионируются: фронтенд получает их, когда содержимое
/// модели изменилось.
macro_rules! ui_state {
    (
        $(
            $domain:ident $data:ident $trait:ident {
                values { $( $vk:literal $vf:ident, $vg:ident, $vs:ident: $vt:ty = $vd:expr; )* }
                models { $( $mk:literal $mf:ident, $mg:ident, $ms:ident: $mt:ty = $md:expr; )* }
            }
        )*
    ) => {
        /// Ключи всех свойств окна.
        pub const PROP_KEYS: &[&str] = &[ $( $( $vk, )* $( $mk, )* )* ];

        $(
            /// Значения домена.
            struct $data {
                $( $vf: $vt, )*
                $( $mf: $mt, )*
            }
        )*

        /// Значения свойств окна по доменам.
        struct Data {
            $( $domain: $data, )*
        }

        impl MainWindow {
            /// Создаёт окно со значениями по умолчанию.
            pub(crate) fn new() -> Self {
                let data = Data {
                    $(
                        $domain: $data {
                            $( $vf: $vd, )*
                            $( $mf: $md, )*
                        },
                    )*
                };
                Self {
                    data: Arc::new(Mutex::new(data)),
                    dirty: Arc::new(Mutex::new(HashSet::new())),
                    last_models: Arc::new(Mutex::new(Vec::new())),
                }
            }

            $(
                $(
                    #[doc = concat!("Свойство `", $vk, "`.")]
                    pub(crate) fn $vg(&self) -> $vt {
                        self.lock().$domain.$vf.clone()
                    }

                    #[doc = concat!("Свойство `", $vk, "`.")]
                    pub(crate) fn $vs(&self, value: $vt) {
                        {
                            let mut data = self.lock();
                            let slot = &mut data.$domain.$vf;
                            if *slot == value {
                                return;
                            }
                            *slot = value;
                        }
                        self.mark($vk);
                    }
                )*
                $(
                    #[doc = concat!("Свойство `", $mk, "`.")]
                    pub(crate) fn $mg(&self) -> $mt {
                        self.lock().$domain.$mf.clone()
                    }

                    #[doc = concat!("Свойство `", $mk, "`.")]
                    pub(crate) fn $ms(&self, value: $mt) {
                        {
                            let mut data = self.lock();
                            let slot = &mut data.$domain.$mf;
                            if *slot == value {
                                return;
                            }
                            *slot = value;
                        }
                        self.mark($mk);
                    }
                )*
            )*

            /// JSON-значение одного свойства по ключу фронтенда.
            fn serialize_prop(&self, key: &str) -> Option<Value> {
                match key {
                    $(
                        $( $vk => serde_json::to_value(self.$vg()).ok(), )*
                        $( $mk => serde_json::to_value(self.$mg()).ok(), )*
                    )*
                    _ => None,
                }
            }

            /// Записывает свойство из JSON-патча фронтенда (черновики диалогов,
            /// индексы комбобоксов, параметры вида). Возвращает true при успехе.
            pub(crate) fn apply_patch(&self, key: &str, value: &Value) -> bool {
                match key {
                    $(
                        $(
                            $vk => match serde_json::from_value::<$vt>(value.clone()) {
                                Ok(v) => {
                                    self.$vs(v);
                                    true
                                }
                                Err(_) => false,
                            },
                        )*
                        $(
                            $mk => match serde_json::from_value::<$mt>(value.clone()) {
                                Ok(v) => {
                                    self.$ms(v);
                                    true
                                }
                                Err(_) => false,
                            },
                        )*
                    )*
                    _ => false,
                }
            }

            /// Текущие версии моделей-списков.
            fn model_versions(&self) -> Vec<(&'static str, u64)> {
                vec![
                    $( $( ($mk, self.$mg().version()), )* )*
                ]
            }
        }

        $(
            #[doc = concat!("Узкий срез свойств домена `", stringify!($domain), "`: только его геттеры и сеттеры.")]
            pub trait $trait {
                $( fn $vf(&self) -> $vt; fn $vs(&self, value: $vt); )*
                $( fn $mf(&self) -> $mt; fn $ms(&self, value: $mt); )*
            }

            impl $trait for MainWindow {
                $( fn $vf(&self) -> $vt { MainWindow::$vg(self) } fn $vs(&self, value: $vt) { MainWindow::$vs(self, value) } )*
                $( fn $mf(&self) -> $mt { MainWindow::$mg(self) } fn $ms(&self, value: $mt) { MainWindow::$ms(self, value) } )*
            }
        )*
    };
}

ui_state! {
    // Меню, подменю и панель инструментов.
    menu MenuState MenuUi {
        values {
            "menuHeight" menu_height, get_menu_height, set_menu_height: f32 = 0.0;
            "submenuHeight" submenu_height, get_submenu_height, set_submenu_height: f32 = 0.0;
            "menuOpenId" menu_open_id, get_menu_open_id, set_menu_open_id: String = String::new();
            "menuSubmenuActive" menu_submenu_active, get_menu_submenu_active, set_menu_submenu_active: bool = false;
            "menuDropX" menu_drop_x, get_menu_drop_x, set_menu_drop_x: f32 = 0.0;
            "menuDropY" menu_drop_y, get_menu_drop_y, set_menu_drop_y: f32 = 0.0;
        }
        models {
            "menuActions" menu_actions, get_menu_actions, set_menu_actions: ListModel<MenuAction> = ListModel::empty();
            "menuAll" menu_all, get_menu_all, set_menu_all: ListModel<MenuAction> = ListModel::empty();
            "submenuActions" submenu_actions, get_submenu_actions, set_submenu_actions: ListModel<MenuAction> = ListModel::empty();
        }
    }
    // Закладки и группы закладок.
    tabs TabsState TabsUi {
        values {
            "activeBookmarkGroup" active_bookmark_group, get_active_bookmark_group, set_active_bookmark_group: i32 = 0;
            "groupDialogVisible" group_dialog_visible, get_group_dialog_visible, set_group_dialog_visible: bool = false;
            "groupName" group_name, get_group_name, set_group_name: String = String::new();
            "groupTabTitle" group_tab_title, get_group_tab_title, set_group_tab_title: String = String::new();
            "groupTabIdx" group_tab_idx, get_group_tab_idx, set_group_tab_idx: i32 = -1;
        }
        models {
            "tabs" tabs, get_tabs, set_tabs: ListModel<TabInfo> = ListModel::empty();
            "groupItems" group_items, get_group_items, set_group_items: ListModel<ComboItem> = ListModel::empty();
        }
    }
    // Строка состояния и заголовок окна.
    status StatusState StatusUi {
        values {
            "status" status, get_status, set_status: StatusInfo = StatusInfo { currency: String::new(), balance: String::new(), op_count: String::new(), filter: String::new() };
            "dbTitle" db_title, get_db_title, set_db_title: String = String::new();
        }
        models {
        }
    }
    // Диалог операции, свойства и отметки.
    ops OpsState OpsUi {
        values {
            "opDraft" op_draft, get_op_draft, set_op_draft: OpDraft = OpDraft { id: 0, account_id: 0, date: String::new(), sum: String::new(), currency_id: 0, category_id: 0, destination_id: 0, address_id: 0, contents: String::new(), notes: String::new(), periodicity: String::new(), interval: 0, is_income: false, to_account_id: Default::default(), rate: Default::default() };
            "opPropsDraft" op_props_draft, get_op_props_draft, set_op_props_draft: OpPropsDraft = OpPropsDraft { id: 0, periodic: false, period_index: -1, interval: String::new(), mark_seq: false, seq_flag_id: 0, seq_end: false };
            "opPropsVisible" op_props_visible, get_op_props_visible, set_op_props_visible: bool = false;
            "opPropsOnlyTab" op_props_only_tab, get_op_props_only_tab, set_op_props_only_tab: i32 = -1;
            "opPropsActiveTab" op_props_active_tab, get_op_props_active_tab, set_op_props_active_tab: i32 = 0;
            "opPropsInfoDate" op_props_info_date, get_op_props_info_date, set_op_props_info_date: String = String::new();
            "opPropsInfoCategory" op_props_info_category, get_op_props_info_category, set_op_props_info_category: String = String::new();
            "opPropsInfoAddress" op_props_info_address, get_op_props_info_address, set_op_props_info_address: String = String::new();
            "opPropsInfoDestination" op_props_info_destination, get_op_props_info_destination, set_op_props_info_destination: String = String::new();
            "opPropsPeriodIndex" op_props_period_index, get_op_props_period_index, set_op_props_period_index: i32 = -1;
            "opPropsSeqIndex" op_props_seq_index, get_op_props_seq_index, set_op_props_seq_index: i32 = -1;
            "opDialogVisible" op_dialog_visible, get_op_dialog_visible, set_op_dialog_visible: bool = false;
            "opIdxAccount" op_idx_account, get_op_idx_account, set_op_idx_account: i32 = 0;
            "opIdxCategory" op_idx_category, get_op_idx_category, set_op_idx_category: i32 = 0;
            "opIdxDestination" op_idx_destination, get_op_idx_destination, set_op_idx_destination: i32 = 0;
            "opIdxAddress" op_idx_address, get_op_idx_address, set_op_idx_address: i32 = 0;
            "opIdxCurrency" op_idx_currency, get_op_idx_currency, set_op_idx_currency: i32 = 0;
            "opIdxPeriod" op_idx_period, get_op_idx_period, set_op_idx_period: i32 = 0;
            "opTransferMode" op_transfer_mode, get_op_transfer_mode, set_op_transfer_mode: bool = false;
            "opIdxToAccount" op_idx_to_account, get_op_idx_to_account, set_op_idx_to_account: i32 = -1;
        }
        models {
            "opPropsFlagsChecked" op_props_flags_checked, get_op_props_flags_checked, set_op_props_flags_checked: ListModel<bool> = ListModel::empty();
            "opFlagsChecked" op_flags_checked, get_op_flags_checked, set_op_flags_checked: ListModel<bool> = ListModel::empty();
            "opTableFlagsChecked" op_table_flags_checked, get_op_table_flags_checked, set_op_table_flags_checked: ListModel<bool> = ListModel::empty();
        }
    }
    // Справочники: счета, категории, контрагенты, валюты, метки.
    refs RefState RefUi {
        values {
            "accountDraft" account_draft, get_account_draft, set_account_draft: AccountDraft = AccountDraft { id: 0, name: String::new(), currency_id: 0, open_date: String::new(), open_sum: String::new(), parent_id: 0 };
            "refDraft" ref_draft, get_ref_draft, set_ref_draft: RefDraft = RefDraft { id: 0, name: String::new(), parent_id: 0, direction: 0 };
            "rateDraft" rate_draft, get_rate_draft, set_rate_draft: RateDraft = RateDraft { id: 0, date: String::new(), national: String::new(), foreign: String::new() };
            "refDialogVisible" ref_dialog_visible, get_ref_dialog_visible, set_ref_dialog_visible: bool = false;
            "accountDialogVisible" account_dialog_visible, get_account_dialog_visible, set_account_dialog_visible: bool = false;
            "currencyDialogVisible" currency_dialog_visible, get_currency_dialog_visible, set_currency_dialog_visible: bool = false;
            "refKind" ref_kind, get_ref_kind, set_ref_kind: String = "category".to_string();
            "refSelectedIdx" ref_selected_idx, get_ref_selected_idx, set_ref_selected_idx: i32 = 0;
            "refIdxParent" ref_idx_parent, get_ref_idx_parent, set_ref_idx_parent: i32 = 0;
            "accIdxCurrency" acc_idx_currency, get_acc_idx_currency, set_acc_idx_currency: i32 = 0;
            "accIdxParent" acc_idx_parent, get_acc_idx_parent, set_acc_idx_parent: i32 = 0;
            "curSelected" cur_selected, get_cur_selected, set_cur_selected: i32 = 0;
            "curName" cur_name, get_cur_name, set_cur_name: String = String::new();
            "curIso" cur_iso, get_cur_iso, set_cur_iso: i32 = 0;
            "curDigits" cur_digits, get_cur_digits, set_cur_digits: i32 = 0;
            "curNational" cur_national, get_cur_national, set_cur_national: bool = false;
        }
        models {
            "accounts" accounts, get_accounts, set_accounts: ListModel<ComboItem> = ListModel::empty();
            "categories" categories, get_categories, set_categories: ListModel<ComboItem> = ListModel::empty();
            "destinations" destinations, get_destinations, set_destinations: ListModel<ComboItem> = ListModel::empty();
            "addresses" addresses, get_addresses, set_addresses: ListModel<ComboItem> = ListModel::empty();
            "currencies" currencies, get_currencies, set_currencies: ListModel<ComboItem> = ListModel::empty();
            "flags" flags, get_flags, set_flags: ListModel<ComboItem> = ListModel::empty();
            "flagItems" flag_items, get_flag_items, set_flag_items: ListModel<FlagItem> = ListModel::empty();
            "parents" parents, get_parents, set_parents: ListModel<ComboItem> = ListModel::empty();
            "refList" ref_list, get_ref_list, set_ref_list: ListModel<RefRow> = ListModel::empty();
            "refParents" ref_parents, get_ref_parents, set_ref_parents: ListModel<ComboItem> = ListModel::empty();
            "rates" rates, get_rates, set_rates: ListModel<RateDraft> = ListModel::empty();
        }
    }
    // Фильтр и настройки фильтра закладки.
    filter FilterState FilterUi {
        values {
            "filterDraft" filter_draft, get_filter_draft, set_filter_draft: FilterDraft = FilterDraft { from: String::new(), to: String::new(), account_id: 0, category_id: 0, destination_id: 0, address_id: 0, flag_id: 0, direction: 0, contents: String::new() };
            "filterDialogVisible" filter_dialog_visible, get_filter_dialog_visible, set_filter_dialog_visible: bool = false;
            "bookmarkDraft" bookmark_draft, get_bookmark_draft, set_bookmark_draft: BookmarkDraft = BookmarkDraft { id: 0, name: String::new(), visible: false, sort_mode: 0, apply_filter: false, cols: "11111111111".to_string(), btype: 0 };
            "bookmarkDialogVisible" bookmark_dialog_visible, get_bookmark_dialog_visible, set_bookmark_dialog_visible: bool = false;
            "bookmarkAddVisible" bookmark_add_visible, get_bookmark_add_visible, set_bookmark_add_visible: bool = false;
            "bookmarkAddKind" bookmark_add_kind, get_bookmark_add_kind, set_bookmark_add_kind: i32 = 0;
            "bookmarkSelectedIdx" bookmark_selected_idx, get_bookmark_selected_idx, set_bookmark_selected_idx: i32 = 0;
            "filterSettingsVisible" filter_settings_visible, get_filter_settings_visible, set_filter_settings_visible: bool = false;
            "filterSettings" filter_settings, get_filter_settings, set_filter_settings: FilterSettings = FilterSettings { period: 0, from: String::new(), to: String::new(), direction: 0, currency_id: 0, currency_idx: 0, sum_enabled: false, sum_from: String::new(), sum_to: String::new(), list_type: 0, include_accounts: true, include_categories: true, include_destinations: true, include_addresses: true, include_flags: true, exclude_all: false, add_new_accounts: false, sel: String::new() };
            "filterTemplateIdx" filter_template_idx, get_filter_template_idx, set_filter_template_idx: i32 = -1;
            "filterCurrencyIdx" filter_currency_idx, get_filter_currency_idx, set_filter_currency_idx: i32 = 0;
            "filterPeriodIdx" filter_period_idx, get_filter_period_idx, set_filter_period_idx: i32 = 0;
            "filterIdxAccount" filter_idx_account, get_filter_idx_account, set_filter_idx_account: i32 = 0;
            "filterIdxCategory" filter_idx_category, get_filter_idx_category, set_filter_idx_category: i32 = 0;
            "filterIdxDestination" filter_idx_destination, get_filter_idx_destination, set_filter_idx_destination: i32 = 0;
            "filterIdxAddress" filter_idx_address, get_filter_idx_address, set_filter_idx_address: i32 = 0;
            "filterIdxFlag" filter_idx_flag, get_filter_idx_flag, set_filter_idx_flag: i32 = 0;
            "filterIdxDirection" filter_idx_direction, get_filter_idx_direction, set_filter_idx_direction: i32 = 0;
        }
        models {
            "filterCategoryIds" filter_category_ids, get_filter_category_ids, set_filter_category_ids: ListModel<i32> = ListModel::empty();
            "filterTemplates" filter_templates, get_filter_templates, set_filter_templates: ListModel<ComboItem> = ListModel::empty();
            "filterCurrencies" filter_currencies, get_filter_currencies, set_filter_currencies: ListModel<ComboItem> = ListModel::empty();
            "filterList" filter_list, get_filter_list, set_filter_list: ListModel<ComboItem> = ListModel::empty();
            "filterChecked" filter_checked, get_filter_checked, set_filter_checked: ListModel<bool> = ListModel::empty();
        }
    }
    // Отчёты и декларация.
    reports ReportState ReportUi {
        values {
            "reportDraft" report_draft, get_report_draft, set_report_draft: ReportSettingsDraft = ReportSettingsDraft { report_type: 0, period: 0, from: String::new(), to: String::new(), currency_id: 0, include_unconfirmed: false, account_id: 0, category_id: 0, destination_id: 0, address_id: 0, flag_id: 0, direction: Default::default(), sum_from: Default::default(), sum_to: Default::default(), accounts: Default::default(), categories: Default::default(), destinations: Default::default(), addresses: Default::default(), flags: Default::default(), add_new_accounts: Default::default(), layout_split: Default::default(), layout_interval: Default::default(), layout_count: Default::default(), layout_step: Default::default(), chart_dim: Default::default(), chart_period: Default::default() };
            "reportDialogVisible" report_dialog_visible, get_report_dialog_visible, set_report_dialog_visible: bool = false;
            "reportViewerVisible" report_viewer_visible, get_report_viewer_visible, set_report_viewer_visible: bool = false;
            "declarationDraft" declaration_draft, get_declaration_draft, set_declaration_draft: DeclarationDraft = DeclarationDraft { period: String::new(), adjust: 0, tax_code: String::new(), oktmo: String::new(), kbk: String::new(), category: String::new(), status: String::new(), lastname: String::new(), firstname: String::new(), middlename: String::new(), inn: String::new(), birth_date: String::new(), doc_code: "21".to_string(), doc_series: String::new(), doc_number: String::new(), doc_date: String::new(), country: "643".to_string(), phone: String::new(), income_sum: String::new(), non_taxable: String::new(), deduction: String::new(), tax_refund: false, return_bik: String::new(), return_account: String::new() };
            "declarationSourcesText" declaration_sources_text, get_declaration_sources_text, set_declaration_sources_text: String = String::new();
            "declarationDialogVisible" declaration_dialog_visible, get_declaration_dialog_visible, set_declaration_dialog_visible: bool = false;
            "declSectionsSetup" decl_sections_setup, get_decl_sections_setup, set_decl_sections_setup: bool = false;
            "reportIdxType" report_idx_type, get_report_idx_type, set_report_idx_type: i32 = 0;
            "reportIdxPeriod" report_idx_period, get_report_idx_period, set_report_idx_period: i32 = 0;
            "reportIdxCurrency" report_idx_currency, get_report_idx_currency, set_report_idx_currency: i32 = 0;
            "reportIdxAccount" report_idx_account, get_report_idx_account, set_report_idx_account: i32 = 0;
            "reportIdxCategory" report_idx_category, get_report_idx_category, set_report_idx_category: i32 = 0;
            "reportIdxDestination" report_idx_destination, get_report_idx_destination, set_report_idx_destination: i32 = 0;
            "reportIdxAddress" report_idx_address, get_report_idx_address, set_report_idx_address: i32 = 0;
            "reportIdxFlag" report_idx_flag, get_report_idx_flag, set_report_idx_flag: i32 = 0;
            "reportIdxTemplate" report_idx_template, get_report_idx_template, set_report_idx_template: i32 = 0;
            "reportFilterType" report_filter_type, get_report_filter_type, set_report_filter_type: i32 = 0;
            "reportTitle" report_title, get_report_title, set_report_title: String = String::new();
            "reportTab" report_tab, get_report_tab, set_report_tab: i32 = 0;
            "reportMaxValue" report_max_value, get_report_max_value, set_report_max_value: f32 = 100.0;
        }
        models {
            "templates" templates, get_templates, set_templates: ListModel<ComboItem> = ListModel::empty();
            "reportFilterItems" report_filter_items, get_report_filter_items, set_report_filter_items: ListModel<ComboItem> = ListModel::empty();
            "reportFilterChecked" report_filter_checked, get_report_filter_checked, set_report_filter_checked: ListModel<bool> = ListModel::empty();
            "reportRows" report_rows, get_report_rows, set_report_rows: ListModel<ReportRow> = ListModel::empty();
            "reportBars" report_bars, get_report_bars, set_report_bars: ListModel<ChartBar> = ListModel::empty();
            "reportSlices" report_slices, get_report_slices, set_report_slices: ListModel<ChartSlice> = ListModel::empty();
        }
    }
    // Калькулятор суммы.
    calc CalcState CalcUi {
        values {
            "calcExpr" calc_expr, get_calc_expr, set_calc_expr: String = String::new();
        }
        models {
        }
    }
    // Сообщения и советы дня.
    message MessageState MessageUi {
        values {
            "messageVisible" message_visible, get_message_visible, set_message_visible: bool = false;
            "messageTitle" message_title, get_message_title, set_message_title: String = String::new();
            "messageText" message_text, get_message_text, set_message_text: String = String::new();
            "tipsVisible" tips_visible, get_tips_visible, set_tips_visible: bool = false;
            "tipsText" tips_text, get_tips_text, set_tips_text: String = String::new();
            "tipsIndex" tips_index, get_tips_index, set_tips_index: i32 = 0;
            "tipsTotal" tips_total, get_tips_total, set_tips_total: i32 = 1;
        }
        models {
        }
    }
    // Вид окна и общие настройки программы.
    view ViewState ViewUi {
        values {
            "viewTabsTop" view_tabs_top, get_view_tabs_top, set_view_tabs_top: bool = true;
            "viewTabIcons" view_tab_icons, get_view_tab_icons, set_view_tab_icons: bool = true;
            "viewToolbar" view_toolbar, get_view_toolbar, set_view_toolbar: bool = true;
            "viewInfo" view_info, get_view_info, set_view_info: bool = true;
            "viewTooltips" view_tooltips, get_view_tooltips, set_view_tooltips: bool = true;
            "viewBigButtons" view_big_buttons, get_view_big_buttons, set_view_big_buttons: bool = false;
            "viewBwButtons" view_bw_buttons, get_view_bw_buttons, set_view_bw_buttons: bool = false;
            "viewStripes" view_stripes, get_view_stripes, set_view_stripes: bool = true;
            "settingsVisible" settings_visible, get_settings_visible, set_settings_visible: bool = false;
            "settingsTab" settings_tab, get_settings_tab, set_settings_tab: i32 = 0;
            "settingsOnlyTab" settings_only_tab, get_settings_only_tab, set_settings_only_tab: i32 = -1;
            "bmSortOp" bm_sort_op, get_bm_sort_op, set_bm_sort_op: i32 = -1;
            "settingsRates" settings_rates, get_settings_rates, set_settings_rates: bool = false;
            "generalSettingsVisible" general_settings_visible, get_general_settings_visible, set_general_settings_visible: bool = false;
            "generalSettingsTab" general_settings_tab, get_general_settings_tab, set_general_settings_tab: i32 = 0;
            "genShowStart" gen_show_start, get_gen_show_start, set_gen_show_start: bool = true;
            "genStartKind" gen_start_kind, get_gen_start_kind, set_gen_start_kind: i32 = 0;
            "genStriped" gen_striped, get_gen_striped, set_gen_striped: bool = true;
            "genColorA" gen_color_a, get_gen_color_a, set_gen_color_a: i32 = 1;
            "genColorB" gen_color_b, get_gen_color_b, set_gen_color_b: i32 = 2;
            "genSortWithinDay" gen_sort_within_day, get_gen_sort_within_day, set_gen_sort_within_day: bool = false;
            "genSortAsc" gen_sort_asc, get_gen_sort_asc, set_gen_sort_asc: bool = false;
            "genThousandSep" gen_thousand_sep, get_gen_thousand_sep, set_gen_thousand_sep: bool = true;
            "genUseDebts" gen_use_debts, get_gen_use_debts, set_gen_use_debts: bool = false;
            "genBackupData" gen_backup_data, get_gen_backup_data, set_gen_backup_data: bool = false;
            "genAutosaveData" gen_autosave_data, get_gen_autosave_data, set_gen_autosave_data: bool = false;
            "genAutosaveIdx" gen_autosave_idx, get_gen_autosave_idx, set_gen_autosave_idx: i32 = 2;
            "genLangIdx" gen_lang_idx, get_gen_lang_idx, set_gen_lang_idx: i32 = 0;
            "genPwdEnabled" gen_pwd_enabled, get_gen_pwd_enabled, set_gen_pwd_enabled: bool = false;
            "genPwdOld" gen_pwd_old, get_gen_pwd_old, set_gen_pwd_old: String = String::new();
            "genPwdNew" gen_pwd_new, get_gen_pwd_new, set_gen_pwd_new: String = String::new();
            "genPwdConfirm" gen_pwd_confirm, get_gen_pwd_confirm, set_gen_pwd_confirm: String = String::new();
            "genConfirmDelOp" gen_confirm_del_op, get_gen_confirm_del_op, set_gen_confirm_del_op: bool = false;
            "genConfirmDelList" gen_confirm_del_list, get_gen_confirm_del_list, set_gen_confirm_del_list: bool = false;
            "genConfirmAddBookmark" gen_confirm_add_bookmark, get_gen_confirm_add_bookmark, set_gen_confirm_add_bookmark: bool = false;
            "genConfirmExit" gen_confirm_exit, get_gen_confirm_exit, set_gen_confirm_exit: bool = false;
            "genConfirmSaveExit" gen_confirm_save_exit, get_gen_confirm_save_exit, set_gen_confirm_save_exit: bool = false;
            "genMsgPeriodic" gen_msg_periodic, get_gen_msg_periodic, set_gen_msg_periodic: bool = false;
            "genMsgAccrual" gen_msg_accrual, get_gen_msg_accrual, set_gen_msg_accrual: bool = false;
            "genMsgDebtDue" gen_msg_debt_due, get_gen_msg_debt_due, set_gen_msg_debt_due: bool = false;
            "genMsgMarkAccrual" gen_msg_mark_accrual, get_gen_msg_mark_accrual, set_gen_msg_mark_accrual: bool = false;
            "genMsgMarkIdx" gen_msg_mark_idx, get_gen_msg_mark_idx, set_gen_msg_mark_idx: i32 = -1;
        }
        models {
        }
    }
    // Настройки справочников (вкладки, черновики, календари).
    settings SettingsState SettingsUi {
        values {
            "settingsBookmarkSelect" settings_bookmark_select, get_settings_bookmark_select, set_settings_bookmark_select: i32 = -1;
            "settingsBookmarkAdding" settings_bookmark_adding, get_settings_bookmark_adding, set_settings_bookmark_adding: bool = false;
            "settingsBookmarkDraft" settings_bookmark_draft, get_settings_bookmark_draft, set_settings_bookmark_draft: BookmarkDraft = BookmarkDraft { id: 0, name: String::new(), visible: true, sort_mode: 0, apply_filter: false, cols: "11111111111".to_string(), btype: 0 };
            "settingsSectionSelect" settings_section_select, get_settings_section_select, set_settings_section_select: i32 = -1;
            "settingsSectionAdding" settings_section_adding, get_settings_section_adding, set_settings_section_adding: bool = false;
            "settingsSectionDraft" settings_section_draft, get_settings_section_draft, set_settings_section_draft: SectionDraft = SectionDraft { id: 0, name: String::new() };
            "settingsAccSelect" settings_acc_select, get_settings_acc_select, set_settings_acc_select: i32 = -1;
            "settingsAccAdding" settings_acc_adding, get_settings_acc_adding, set_settings_acc_adding: bool = false;
            "settingsAccDraft" settings_acc_draft, get_settings_acc_draft, set_settings_acc_draft: AccSettingsDraft = AccSettingsDraft { id: 0, name: String::new(), open_date: String::new(), open_sum: String::new(), currency_id: 0, is_card: false, belongs_to: String::new(), notes: String::new(), number: String::new(), bik: String::new(), korr: String::new(), bank: String::new(), accrue: false, rate: String::new(), rate_period: 0, accrue_num: String::new(), accrue_period: 0, accrue_from: String::new(), accrue_to: String::new() };
            "settingsAccIdxCurrency" settings_acc_idx_currency, get_settings_acc_idx_currency, set_settings_acc_idx_currency: i32 = -1;
            "settingsAccIdxOwner" settings_acc_idx_owner, get_settings_acc_idx_owner, set_settings_acc_idx_owner: i32 = -1;
            "asCalYear" as_cal_year, get_as_cal_year, set_as_cal_year: i32 = 0;
            "asCalMonth" as_cal_month, get_as_cal_month, set_as_cal_month: i32 = 0;
            "asCalToday" as_cal_today, get_as_cal_today, set_as_cal_today: i32 = 0;
            "settingsCatSelect" settings_cat_select, get_settings_cat_select, set_settings_cat_select: i32 = -1;
            "settingsCatAdding" settings_cat_adding, get_settings_cat_adding, set_settings_cat_adding: bool = false;
            "settingsCatDraft" settings_cat_draft, get_settings_cat_draft, set_settings_cat_draft: CatSettingsDraft = CatSettingsDraft { id: 0, name: String::new(), sublevel: false, belongs_to: String::new(), notes: String::new(), direction: 0 };
            "settingsDestSelect" settings_dest_select, get_settings_dest_select, set_settings_dest_select: i32 = -1;
            "settingsDestAdding" settings_dest_adding, get_settings_dest_adding, set_settings_dest_adding: bool = false;
            "settingsDestDraft" settings_dest_draft, get_settings_dest_draft, set_settings_dest_draft: DestSettingsDraft = DestSettingsDraft { id: 0, name: String::new(), sublevel: false, belongs_to: String::new(), notes: String::new() };
            "settingsAddrSelect" settings_addr_select, get_settings_addr_select, set_settings_addr_select: i32 = -1;
            "settingsAddrAdding" settings_addr_adding, get_settings_addr_adding, set_settings_addr_adding: bool = false;
            "settingsAddrReq" settings_addr_req, get_settings_addr_req, set_settings_addr_req: bool = false;
            "settingsAddrDraft" settings_addr_draft, get_settings_addr_draft, set_settings_addr_draft: AddrSettingsDraft = AddrSettingsDraft { id: 0, name: String::new(), sublevel: false, belongs_to: String::new(), notes: String::new(), full_name: String::new(), number: String::new(), inn: String::new(), korr: String::new(), bik: String::new(), bank: String::new(), okonh: String::new(), okpo: String::new(), legal_address: String::new(), phone: String::new(), fax: String::new() };
            "settingsCurSelect" settings_cur_select, get_settings_cur_select, set_settings_cur_select: i32 = -1;
            "settingsCurAdding" settings_cur_adding, get_settings_cur_adding, set_settings_cur_adding: bool = false;
            "settingsCurDraft" settings_cur_draft, get_settings_cur_draft, set_settings_cur_draft: CurrencyDraft = CurrencyDraft { id: 0, name: String::new(), iso: String::new(), digits: String::new(), is_national: false, disabled: false, denominate: false, symbol: String::new(), notes: String::new() };
            "settingsCurRateSelect" settings_cur_rate_select, get_settings_cur_rate_select, set_settings_cur_rate_select: i32 = -1;
            "settingsCurRateLoading" settings_cur_rate_loading, get_settings_cur_rate_loading, set_settings_cur_rate_loading: bool = false;
            "settingsCurStatus" settings_cur_status, get_settings_cur_status, set_settings_cur_status: String = String::new();
            "settingsFlagSelect" settings_flag_select, get_settings_flag_select, set_settings_flag_select: i32 = -1;
            "settingsFlagAdding" settings_flag_adding, get_settings_flag_adding, set_settings_flag_adding: bool = false;
            "settingsFlagDraft" settings_flag_draft, get_settings_flag_draft, set_settings_flag_draft: FlagSettingsDraft = FlagSettingsDraft { id: 0, name: String::new(), icon: 0, color: 0, notes: String::new() };
        }
        models {
            "settingsBookmarks" settings_bookmarks, get_settings_bookmarks, set_settings_bookmarks: ListModel<ComboItem> = ListModel::empty();
            "settingsBookmarkCols" settings_bookmark_cols, get_settings_bookmark_cols, set_settings_bookmark_cols: ListModel<String> = ListModel::from(crate::helpers::COL_TITLES.iter().map(|s| s.to_string()).collect::<Vec<String>>());
            "settingsBookmarkColChecked" settings_bookmark_col_checked, get_settings_bookmark_col_checked, set_settings_bookmark_col_checked: ListModel<bool> = ListModel::from(crate::helpers::cols_from_str(crate::helpers::DEFAULT_COLS));
            "settingsSections" settings_sections, get_settings_sections, set_settings_sections: ListModel<ComboItem> = ListModel::empty();
            "settingsAccs" settings_accs, get_settings_accs, set_settings_accs: ListModel<ComboItem> = ListModel::empty();
            "asCalCells" as_cal_cells, get_as_cal_cells, set_as_cal_cells: ListModel<String> = ListModel::empty();
            "settingsCats" settings_cats, get_settings_cats, set_settings_cats: ListModel<ComboItem> = ListModel::empty();
            "settingsDests" settings_dests, get_settings_dests, set_settings_dests: ListModel<ComboItem> = ListModel::empty();
            "settingsAddrs" settings_addrs, get_settings_addrs, set_settings_addrs: ListModel<ComboItem> = ListModel::empty();
            "settingsCurList" settings_cur_list, get_settings_cur_list, set_settings_cur_list: ListModel<ComboItem> = ListModel::empty();
            "settingsCurRates" settings_cur_rates, get_settings_cur_rates, set_settings_cur_rates: ListModel<CurRateRow> = ListModel::empty();
            "settingsFlags" settings_flags, get_settings_flags, set_settings_flags: ListModel<ComboItem> = ListModel::empty();
        }
    }
    // Таблица операций, редактирование ячеек, календари.
    table TableState TableUi {
        values {
            "tableColDate" table_col_date, get_table_col_date, set_table_col_date: bool = true;
            "tableColCategory" table_col_category, get_table_col_category, set_table_col_category: bool = true;
            "tableColContents" table_col_contents, get_table_col_contents, set_table_col_contents: bool = true;
            "tableColAddress" table_col_address, get_table_col_address, set_table_col_address: bool = true;
            "tableColDestination" table_col_destination, get_table_col_destination, set_table_col_destination: bool = true;
            "tableColExpense" table_col_expense, get_table_col_expense, set_table_col_expense: bool = true;
            "tableColIncome" table_col_income, get_table_col_income, set_table_col_income: bool = true;
            "tableColBalance" table_col_balance, get_table_col_balance, set_table_col_balance: bool = false;
            "tableColRemainPct" table_col_remain_pct, get_table_col_remain_pct, set_table_col_remain_pct: bool = false;
            "tableColCurrency" table_col_currency, get_table_col_currency, set_table_col_currency: bool = true;
            "tableColRub" table_col_rub, get_table_col_rub, set_table_col_rub: bool = true;
            "tableColFlags" table_col_flags, get_table_col_flags, set_table_col_flags: bool = true;
            "tableColNotes" table_col_notes, get_table_col_notes, set_table_col_notes: bool = true;
            "tableColAccount" table_col_account, get_table_col_account, set_table_col_account: bool = true;
            "opEditRow" op_edit_row, get_op_edit_row, set_op_edit_row: i32 = -1;
            "opEditCol" op_edit_col, get_op_edit_col, set_op_edit_col: i32 = -1;
            "opSelectedRow" op_selected_row, get_op_selected_row, set_op_selected_row: i32 = -1;
            "opEnsureRow" op_ensure_row, get_op_ensure_row, set_op_ensure_row: i32 = -1;
            "tcalYear" tcal_year, get_tcal_year, set_tcal_year: i32 = 0;
            "tcalMonth" tcal_month, get_tcal_month, set_tcal_month: i32 = 0;
            "tcalToday" tcal_today, get_tcal_today, set_tcal_today: i32 = -1;
            "tcalVisible" tcal_visible, get_tcal_visible, set_tcal_visible: bool = false;
            "tcalcExpr" tcalc_expr, get_tcalc_expr, set_tcalc_expr: String = String::new();
            "opCalYear" op_cal_year, get_op_cal_year, set_op_cal_year: i32 = 0;
            "opCalMonth" op_cal_month, get_op_cal_month, set_op_cal_month: i32 = 0;
            "opCalToday" op_cal_today, get_op_cal_today, set_op_cal_today: i32 = 0;
            "accCalYear" acc_cal_year, get_acc_cal_year, set_acc_cal_year: i32 = 0;
            "accCalMonth" acc_cal_month, get_acc_cal_month, set_acc_cal_month: i32 = 0;
            "accCalToday" acc_cal_today, get_acc_cal_today, set_acc_cal_today: i32 = 0;
            "filterCalYear" filter_cal_year, get_filter_cal_year, set_filter_cal_year: i32 = 0;
            "filterCalMonth" filter_cal_month, get_filter_cal_month, set_filter_cal_month: i32 = 0;
            "filterCalToday" filter_cal_today, get_filter_cal_today, set_filter_cal_today: i32 = 0;
            "reportCalYear" report_cal_year, get_report_cal_year, set_report_cal_year: i32 = 0;
            "reportCalMonth" report_cal_month, get_report_cal_month, set_report_cal_month: i32 = 0;
            "reportCalToday" report_cal_today, get_report_cal_today, set_report_cal_today: i32 = 0;
            "fsCalYear" fs_cal_year, get_fs_cal_year, set_fs_cal_year: i32 = 0;
            "fsCalMonth" fs_cal_month, get_fs_cal_month, set_fs_cal_month: i32 = 0;
            "fsCalToday" fs_cal_today, get_fs_cal_today, set_fs_cal_today: i32 = 0;
        }
        models {
            "ops" ops, get_ops, set_ops: ListModel<OperationRow> = ListModel::empty();
            "sortArrows" sort_arrows, get_sort_arrows, set_sort_arrows: ListModel<String> = ListModel::from(vec![String::new(); crate::helpers::COL_COUNT]);
            "tcalCells" tcal_cells, get_tcal_cells, set_tcal_cells: ListModel<String> = ListModel::empty();
            "opCalCells" op_cal_cells, get_op_cal_cells, set_op_cal_cells: ListModel<String> = ListModel::empty();
            "accCalCells" acc_cal_cells, get_acc_cal_cells, set_acc_cal_cells: ListModel<String> = ListModel::empty();
            "filterCalCells" filter_cal_cells, get_filter_cal_cells, set_filter_cal_cells: ListModel<String> = ListModel::empty();
            "reportCalCells" report_cal_cells, get_report_cal_cells, set_report_cal_cells: ListModel<String> = ListModel::empty();
            "fsCalCells" fs_cal_cells, get_fs_cal_cells, set_fs_cal_cells: ListModel<String> = ListModel::empty();
        }
    }
}
