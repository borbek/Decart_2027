//! Типы данных интерфейса: структуры, которыми бэкенд и фронтенд обмениваются
//! через модель окна. Должны совпадать с `src/lib/generated/types.ts`.

use crate::ui_model::{Color, ListModel};

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TabInfo {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `title` из описания интерфейса.
    pub title: String,
    /// Поле `subtitle` из описания интерфейса.
    pub subtitle: String,
    /// Поле `is-selected` из описания интерфейса.
    pub is_selected: bool,
    /// Поле `is-bookmark` из описания интерфейса.
    pub is_bookmark: bool,
    /// Поле `is-group` из описания интерфейса.
    pub is_group: bool,
    /// Поле `group-id` из описания интерфейса.
    pub group_id: i32,
    /// Поле `visible` из описания интерфейса.
    pub visible: bool,
    /// Поле `icon` из описания интерфейса.
    pub icon: i32,
    /// Поле `marked` из описания интерфейса.
    pub marked: bool,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FlagItem {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: String,
    /// Поле `icon` из описания интерфейса.
    pub icon: i32,
    /// Поле `color` из описания интерфейса.
    pub color: i32,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OperationRow {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `date` из описания интерфейса.
    pub date: String,
    /// Поле `contents` из описания интерфейса.
    pub contents: String,
    /// Поле `notes` из описания интерфейса.
    pub notes: String,
    /// Поле `amount` из описания интерфейса.
    pub amount: String,
    /// Поле `expense` из описания интерфейса.
    pub expense: String,
    /// Поле `income` из описания интерфейса.
    pub income: String,
    /// Поле `balance` из описания интерфейса.
    pub balance: String,
    /// Поле `remain` из описания интерфейса (остаток долга/ссуды).
    pub remain: String,
    /// Поле `remain-pct` из описания интерфейса (начисленные проценты).
    pub remain_pct: String,
    /// Поле `category` из описания интерфейса.
    pub category: String,
    /// Поле `destination` из описания интерфейса.
    pub destination: String,
    /// Поле `address` из описания интерфейса.
    pub address: String,
    /// Поле `account` из описания интерфейса.
    pub account: String,
    /// Поле `flags` из описания интерфейса.
    pub flags: String,
    /// Поле `flags-list` из описания интерфейса.
    pub flags_list: ListModel<FlagItem>,
    /// Поле `currency` из описания интерфейса.
    pub currency: String,
    /// Поле `rub` из описания интерфейса.
    pub rub: String,
    /// Поле `is-selected` из описания интерфейса.
    pub is_selected: bool,
    /// Поле `is-checked` из описания интерфейса.
    pub is_checked: bool,
    /// Поле `is-income` из описания интерфейса.
    pub is_income: bool,
    /// Поле `is-unconfirmed` из описания интерфейса.
    pub is_unconfirmed: bool,
    /// Поле `is-expanded` из описания интерфейса.
    pub is_expanded: bool,
    /// Поле `detail-role` из описания интерфейса.
    pub detail_role: i32,
    /// Поле `group-id` из описания интерфейса.
    pub group_id: i32,
    /// Поле `child-count` из описания интерфейса.
    pub child_count: i32,
    /// Операция периодическая (`periodicity <> ''`).
    pub is_periodic: bool,
    /// Автоматически созданная операция (перевод-пара, начисление %, возврат).
    pub is_auto: bool,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MenuAction {
    /// Поле `title` из описания интерфейса.
    pub title: String,
    /// Поле `id` из описания интерфейса.
    pub id: String,
    /// Поле `checked` из описания интерфейса.
    pub checked: bool,
    /// Поле `menu` из описания интерфейса.
    pub menu: String,
    /// Поле `separator` из описания интерфейса.
    pub separator: bool,
    /// Поле `submenu` из описания интерфейса.
    pub submenu: String,
    /// Поле `visible` из описания интерфейса.
    pub visible: bool,
    /// Поле `enabled` из описания интерфейса.
    pub enabled: bool,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ComboItem {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `text` из описания интерфейса.
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OpDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `account-id` из описания интерфейса.
    pub account_id: i32,
    /// Поле `date` из описания интерфейса.
    pub date: String,
    /// Поле `sum` из описания интерфейса.
    pub sum: String,
    /// Поле `currency-id` из описания интерфейса.
    pub currency_id: i32,
    /// Поле `category-id` из описания интерфейса.
    pub category_id: i32,
    /// Поле `destination-id` из описания интерфейса.
    pub destination_id: i32,
    /// Поле `address-id` из описания интерфейса.
    pub address_id: i32,
    /// Поле `contents` из описания интерфейса.
    pub contents: String,
    /// Поле `notes` из описания интерфейса.
    pub notes: String,
    /// Поле `periodicity` из описания интерфейса.
    pub periodicity: String,
    /// Поле `interval` из описания интерфейса.
    pub interval: i32,
    /// Поле `is-income` из описания интерфейса.
    pub is_income: bool,
    /// Поле `to-account-id` из описания интерфейса.
    pub to_account_id: i32,
    /// Поле `rate` из описания интерфейса.
    pub rate: String,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OpPropsDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `periodic` из описания интерфейса.
    pub periodic: bool,
    /// Поле `period-index` из описания интерфейса.
    pub period_index: i32,
    /// Поле `interval` из описания интерфейса.
    pub interval: String,
    /// Поле `mark-seq` из описания интерфейса.
    pub mark_seq: bool,
    /// Поле `seq-flag-id` из описания интерфейса.
    pub seq_flag_id: i32,
    /// Поле `seq-end` из описания интерфейса.
    pub seq_end: bool,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AccountDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: String,
    /// Поле `currency-id` из описания интерфейса.
    pub currency_id: i32,
    /// Поле `open-date` из описания интерфейса.
    pub open_date: String,
    /// Поле `open-sum` из описания интерфейса.
    pub open_sum: String,
    /// Поле `parent-id` из описания интерфейса.
    pub parent_id: i32,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RefRow {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: String,
    /// Поле `parent` из описания интерфейса.
    pub parent: String,
    /// Поле `direction` из описания интерфейса.
    pub direction: i32,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RefDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: String,
    /// Поле `parent-id` из описания интерфейса.
    pub parent_id: i32,
    /// Поле `direction` из описания интерфейса.
    pub direction: i32,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RateDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `date` из описания интерфейса.
    pub date: String,
    /// Поле `national` из описания интерфейса.
    pub national: String,
    /// Поле `foreign` из описания интерфейса.
    pub foreign: String,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CurrencyDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: String,
    /// Поле `iso` из описания интерфейса.
    pub iso: String,
    /// Поле `digits` из описания интерфейса.
    pub digits: String,
    /// Поле `is-national` из описания интерфейса.
    pub is_national: bool,
    /// Поле `disabled` из описания интерфейса.
    pub disabled: bool,
    /// Поле `denominate` из описания интерфейса.
    pub denominate: bool,
    /// Поле `symbol` из описания интерфейса.
    pub symbol: String,
    /// Поле `notes` из описания интерфейса.
    pub notes: String,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CurRateRow {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `date` из описания интерфейса.
    pub date: String,
    /// Поле `nominal` из описания интерфейса.
    pub nominal: String,
    /// Поле `rub` из описания интерфейса.
    pub rub: String,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FlagSettingsDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: String,
    /// Поле `icon` из описания интерфейса.
    pub icon: i32,
    /// Поле `color` из описания интерфейса.
    pub color: i32,
    /// Поле `notes` из описания интерфейса.
    pub notes: String,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FilterDraft {
    /// Поле `from` из описания интерфейса.
    pub from: String,
    /// Поле `to` из описания интерфейса.
    pub to: String,
    /// Поле `account-id` из описания интерфейса.
    pub account_id: i32,
    /// Поле `category-id` из описания интерфейса.
    pub category_id: i32,
    /// Поле `destination-id` из описания интерфейса.
    pub destination_id: i32,
    /// Поле `address-id` из описания интерфейса.
    pub address_id: i32,
    /// Поле `flag-id` из описания интерфейса.
    pub flag_id: i32,
    /// Поле `direction` из описания интерфейса.
    pub direction: i32,
    /// Поле `contents` из описания интерфейса.
    pub contents: String,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FilterSettings {
    /// Поле `period` из описания интерфейса.
    pub period: i32,
    /// Поле `from` из описания интерфейса.
    pub from: String,
    /// Поле `to` из описания интерфейса.
    pub to: String,
    /// Поле `direction` из описания интерфейса.
    pub direction: i32,
    /// Поле `currency-id` из описания интерфейса.
    pub currency_id: i32,
    /// Поле `currency-idx` из описания интерфейса.
    pub currency_idx: i32,
    /// Поле `sum-enabled` из описания интерфейса.
    pub sum_enabled: bool,
    /// Поле `sum-from` из описания интерфейса.
    pub sum_from: String,
    /// Поле `sum-to` из описания интерфейса.
    pub sum_to: String,
    /// Поле `list-type` из описания интерфейса.
    pub list_type: i32,
    /// Поле `include-accounts` из описания интерфейса.
    pub include_accounts: bool,
    /// Поле `include-categories` из описания интерфейса.
    pub include_categories: bool,
    /// Поле `include-destinations` из описания интерфейса.
    pub include_destinations: bool,
    /// Поле `include-addresses` из описания интерфейса.
    pub include_addresses: bool,
    /// Поле `include-flags` из описания интерфейса.
    pub include_flags: bool,
    /// Поле `exclude-all` из описания интерфейса.
    pub exclude_all: bool,
    /// Поле `add-new-accounts` из описания интерфейса.
    pub add_new_accounts: bool,
    /// Поле `sel` из описания интерфейса.
    pub sel: String,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BookmarkDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: String,
    /// Поле `visible` из описания интерфейса.
    pub visible: bool,
    /// Поле `sort-mode` из описания интерфейса.
    pub sort_mode: i32,
    /// Поле `apply-filter` из описания интерфейса.
    pub apply_filter: bool,
    /// Поле `cols` из описания интерфейса.
    pub cols: String,
    /// Поле `btype` из описания интерфейса.
    pub btype: i32,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SectionDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AccSettingsDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: String,
    /// Поле `open-date` из описания интерфейса.
    pub open_date: String,
    /// Поле `open-sum` из описания интерфейса.
    pub open_sum: String,
    /// Поле `currency-id` из описания интерфейса.
    pub currency_id: i32,
    /// Поле `is-card` из описания интерфейса.
    pub is_card: bool,
    /// Поле `belongs-to` из описания интерфейса.
    pub belongs_to: String,
    /// Поле `notes` из описания интерфейса.
    pub notes: String,
    /// Поле `number` из описания интерфейса.
    pub number: String,
    /// Поле `bik` из описания интерфейса.
    pub bik: String,
    /// Поле `korr` из описания интерфейса.
    pub korr: String,
    /// Поле `bank` из описания интерфейса.
    pub bank: String,
    /// Поле `accrue` из описания интерфейса.
    pub accrue: bool,
    /// Поле `rate` из описания интерфейса.
    pub rate: String,
    /// Поле `rate-period` из описания интерфейса.
    pub rate_period: i32,
    /// Поле `accrue-num` из описания интерфейса.
    pub accrue_num: String,
    /// Поле `accrue-period` из описания интерфейса.
    pub accrue_period: i32,
    /// Поле `accrue-from` из описания интерфейса.
    pub accrue_from: String,
    /// Поле `accrue-to` из описания интерфейса.
    pub accrue_to: String,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CatSettingsDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: String,
    /// Поле `sublevel` из описания интерфейса.
    pub sublevel: bool,
    /// Поле `belongs-to` из описания интерфейса.
    pub belongs_to: String,
    /// Поле `notes` из описания интерфейса.
    pub notes: String,
    /// Поле `direction` из описания интерфейса.
    pub direction: i32,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DestSettingsDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: String,
    /// Поле `sublevel` из описания интерфейса.
    pub sublevel: bool,
    /// Поле `belongs-to` из описания интерфейса.
    pub belongs_to: String,
    /// Поле `notes` из описания интерфейса.
    pub notes: String,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AddrSettingsDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: String,
    /// Поле `sublevel` из описания интерфейса.
    pub sublevel: bool,
    /// Поле `belongs-to` из описания интерфейса.
    pub belongs_to: String,
    /// Поле `notes` из описания интерфейса.
    pub notes: String,
    /// Поле `full-name` из описания интерфейса.
    pub full_name: String,
    /// Поле `number` из описания интерфейса.
    pub number: String,
    /// Поле `inn` из описания интерфейса.
    pub inn: String,
    /// Поле `korr` из описания интерфейса.
    pub korr: String,
    /// Поле `bik` из описания интерфейса.
    pub bik: String,
    /// Поле `bank` из описания интерфейса.
    pub bank: String,
    /// Поле `okonh` из описания интерфейса.
    pub okonh: String,
    /// Поле `okpo` из описания интерфейса.
    pub okpo: String,
    /// Поле `legal-address` из описания интерфейса.
    pub legal_address: String,
    /// Поле `phone` из описания интерфейса.
    pub phone: String,
    /// Поле `fax` из описания интерфейса.
    pub fax: String,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ReportSettingsDraft {
    /// Поле `report-type` из описания интерфейса.
    pub report_type: i32,
    /// Поле `period` из описания интерфейса.
    pub period: i32,
    /// Поле `from` из описания интерфейса.
    pub from: String,
    /// Поле `to` из описания интерфейса.
    pub to: String,
    /// Поле `currency-id` из описания интерфейса.
    pub currency_id: i32,
    /// Поле `include-unconfirmed` из описания интерфейса.
    pub include_unconfirmed: bool,
    /// Поле `account-id` из описания интерфейса.
    pub account_id: i32,
    /// Поле `category-id` из описания интерфейса.
    pub category_id: i32,
    /// Поле `destination-id` из описания интерфейса.
    pub destination_id: i32,
    /// Поле `address-id` из описания интерфейса.
    pub address_id: i32,
    /// Поле `flag-id` из описания интерфейса.
    pub flag_id: i32,
    /// Поле `direction` из описания интерфейса.
    pub direction: i32,
    /// Поле `sum-from` из описания интерфейса.
    pub sum_from: String,
    /// Поле `sum-to` из описания интерфейса.
    pub sum_to: String,
    /// Поле `accounts` из описания интерфейса.
    pub accounts: String,
    /// Поле `categories` из описания интерфейса.
    pub categories: String,
    /// Поле `destinations` из описания интерфейса.
    pub destinations: String,
    /// Поле `addresses` из описания интерфейса.
    pub addresses: String,
    /// Поле `flags` из описания интерфейса.
    pub flags: String,
    /// Поле `add-new-accounts` из описания интерфейса.
    pub add_new_accounts: bool,
    /// Поле `layout-split` из описания интерфейса.
    pub layout_split: i32,
    /// Поле `layout-interval` из описания интерфейса.
    pub layout_interval: i32,
    /// Поле `layout-count` из описания интерфейса.
    pub layout_count: i32,
    /// Поле `layout-step` из описания интерфейса.
    pub layout_step: String,
    /// Поле `chart-dim` из описания интерфейса.
    pub chart_dim: i32,
    /// Поле `chart-period` из описания интерфейса.
    pub chart_period: i32,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ReportRow {
    /// Поле `c1` из описания интерфейса.
    pub c1: String,
    /// Поле `c2` из описания интерфейса.
    pub c2: String,
    /// Поле `c3` из описания интерфейса.
    pub c3: String,
    /// Поле `c4` из описания интерфейса.
    pub c4: String,
    /// Поле `c5` из описания интерфейса.
    pub c5: String,
    /// Поле `c6` из описания интерфейса.
    pub c6: String,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ChartBar {
    /// Поле `label` из описания интерфейса.
    pub label: String,
    /// Поле `value` из описания интерфейса.
    pub value: f32,
    /// Поле `color` из описания интерфейса.
    pub color: Color,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ChartSlice {
    /// Поле `label` из описания интерфейса.
    pub label: String,
    /// Поле `value` из описания интерфейса.
    pub value: f32,
    /// Поле `color` из описания интерфейса.
    pub color: Color,
    /// Поле `x1` из описания интерфейса.
    pub x1: f32,
    /// Поле `y1` из описания интерфейса.
    pub y1: f32,
    /// Поле `x2` из описания интерфейса.
    pub x2: f32,
    /// Поле `y2` из описания интерфейса.
    pub y2: f32,
    /// Поле `large` из описания интерфейса.
    pub large: bool,
    /// Поле `sweep` из описания интерфейса.
    pub sweep: bool,
    /// Поле `show` из описания интерфейса.
    pub show: bool,
    /// Поле `text` из описания интерфейса.
    pub text: String,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct StatusInfo {
    /// Поле `currency` из описания интерфейса.
    pub currency: String,
    /// Поле `balance` из описания интерфейса.
    pub balance: String,
    /// Поле `op-count` из описания интерфейса.
    pub op_count: String,
    /// Поле `filter` из описания интерфейса.
    pub filter: String,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DeclarationDraft {
    /// Поле `period` из описания интерфейса.
    pub period: String,
    /// Поле `adjust` из описания интерфейса.
    pub adjust: i32,
    /// Поле `tax-code` из описания интерфейса.
    pub tax_code: String,
    /// Поле `oktmo` из описания интерфейса.
    pub oktmo: String,
    /// Поле `kbk` из описания интерфейса.
    pub kbk: String,
    /// Поле `category` из описания интерфейса.
    pub category: String,
    /// Поле `status` из описания интерфейса.
    pub status: String,
    /// Поле `lastname` из описания интерфейса.
    pub lastname: String,
    /// Поле `firstname` из описания интерфейса.
    pub firstname: String,
    /// Поле `middlename` из описания интерфейса.
    pub middlename: String,
    /// Поле `inn` из описания интерфейса.
    pub inn: String,
    /// Поле `birth-date` из описания интерфейса.
    pub birth_date: String,
    /// Поле `doc-code` из описания интерфейса.
    pub doc_code: String,
    /// Поле `doc-series` из описания интерфейса.
    pub doc_series: String,
    /// Поле `doc-number` из описания интерфейса.
    pub doc_number: String,
    /// Поле `doc-date` из описания интерфейса.
    pub doc_date: String,
    /// Поле `country` из описания интерфейса.
    pub country: String,
    /// Поле `phone` из описания интерфейса.
    pub phone: String,
    /// Поле `income-sum` из описания интерфейса.
    pub income_sum: String,
    /// Поле `non-taxable` из описания интерфейса.
    pub non_taxable: String,
    /// Поле `deduction` из описания интерфейса.
    pub deduction: String,
    /// Поле `tax-refund` из описания интерфейса.
    pub tax_refund: bool,
    /// Поле `return-bik` из описания интерфейса.
    pub return_bik: String,
    /// Поле `return-account` из описания интерфейса.
    pub return_account: String,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DeclSourceRow {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: String,
    /// Поле `inn` из описания интерфейса.
    pub inn: String,
    /// Поле `kind` из описания интерфейса.
    pub kind: i32,
    /// Поле `code` из описания интерфейса.
    pub code: String,
    /// Поле `sum` из описания интерфейса.
    pub sum: String,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DebtRow {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `kind` из описания интерфейса.
    pub kind: i32,
    /// Поле `name` из описания интерфейса.
    pub name: String,
    /// Поле `who` из описания интерфейса.
    pub who: String,
    /// Поле `sum` из описания интерфейса.
    pub sum: String,
    /// Поле `date-from` из описания интерфейса.
    pub date_from: String,
    /// Поле `date-to` из описания интерфейса.
    pub date_to: String,
    /// Поле `rate` из описания интерфейса.
    pub rate: String,
    /// Поле `paid` из описания интерфейса.
    pub paid: String,
    /// Поле `remaining` из описания интерфейса.
    pub remaining: String,
    /// Поле `interest` из описания интерфейса.
    pub interest: String,
    /// Поле `closed` из описания интерфейса.
    pub closed: bool,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DebtDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `kind` из описания интерфейса.
    pub kind: i32,
    /// Поле `name` из описания интерфейса.
    pub name: String,
    /// Поле `address-id` из описания интерфейса.
    pub address_id: i32,
    /// Поле `account-id` из описания интерфейса.
    pub account_id: i32,
    /// Поле `currency-id` из описания интерфейса.
    pub currency_id: i32,
    /// Поле `sum` из описания интерфейса.
    pub sum: String,
    /// Поле `date-from` из описания интерфейса.
    pub date_from: String,
    /// Поле `date-to` из описания интерфейса.
    pub date_to: String,
    /// Поле `rate` из описания интерфейса.
    pub rate: String,
    /// Поле `rate-period` из описания интерфейса.
    pub rate_period: i32,
    /// Поле `warn` из описания интерфейса.
    pub warn: bool,
    /// Поле `warn-days` из описания интерфейса.
    pub warn_days: String,
    /// Поле `notes` из описания интерфейса.
    pub notes: String,
}
