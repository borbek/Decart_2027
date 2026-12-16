//! Типы данных интерфейса. Файл создан генератором tools/gen-state.mjs
//! из объявлений ui/types.slint и ui/main.slint.

use crate::compat::{Color, ModelRc, SharedString};

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TabInfo {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `title` из описания интерфейса.
    pub title: SharedString,
    /// Поле `subtitle` из описания интерфейса.
    pub subtitle: SharedString,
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
    pub name: SharedString,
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
    pub date: SharedString,
    /// Поле `contents` из описания интерфейса.
    pub contents: SharedString,
    /// Поле `notes` из описания интерфейса.
    pub notes: SharedString,
    /// Поле `amount` из описания интерфейса.
    pub amount: SharedString,
    /// Поле `expense` из описания интерфейса.
    pub expense: SharedString,
    /// Поле `income` из описания интерфейса.
    pub income: SharedString,
    /// Поле `balance` из описания интерфейса.
    pub balance: SharedString,
    /// Поле `category` из описания интерфейса.
    pub category: SharedString,
    /// Поле `destination` из описания интерфейса.
    pub destination: SharedString,
    /// Поле `address` из описания интерфейса.
    pub address: SharedString,
    /// Поле `account` из описания интерфейса.
    pub account: SharedString,
    /// Поле `flags` из описания интерфейса.
    pub flags: SharedString,
    /// Поле `flags-list` из описания интерфейса.
    pub flags_list: ModelRc<FlagItem>,
    /// Поле `currency` из описания интерфейса.
    pub currency: SharedString,
    /// Поле `rub` из описания интерфейса.
    pub rub: SharedString,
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
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct MenuAction {
    /// Поле `title` из описания интерфейса.
    pub title: SharedString,
    /// Поле `id` из описания интерфейса.
    pub id: SharedString,
    /// Поле `checked` из описания интерфейса.
    pub checked: bool,
    /// Поле `menu` из описания интерфейса.
    pub menu: SharedString,
    /// Поле `separator` из описания интерфейса.
    pub separator: bool,
    /// Поле `submenu` из описания интерфейса.
    pub submenu: SharedString,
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
    pub text: SharedString,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OpDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `account-id` из описания интерфейса.
    pub account_id: i32,
    /// Поле `date` из описания интерфейса.
    pub date: SharedString,
    /// Поле `sum` из описания интерфейса.
    pub sum: SharedString,
    /// Поле `currency-id` из описания интерфейса.
    pub currency_id: i32,
    /// Поле `category-id` из описания интерфейса.
    pub category_id: i32,
    /// Поле `destination-id` из описания интерфейса.
    pub destination_id: i32,
    /// Поле `address-id` из описания интерфейса.
    pub address_id: i32,
    /// Поле `contents` из описания интерфейса.
    pub contents: SharedString,
    /// Поле `notes` из описания интерфейса.
    pub notes: SharedString,
    /// Поле `periodicity` из описания интерфейса.
    pub periodicity: SharedString,
    /// Поле `interval` из описания интерфейса.
    pub interval: i32,
    /// Поле `is-income` из описания интерфейса.
    pub is_income: bool,
    /// Поле `to-account-id` из описания интерфейса.
    pub to_account_id: i32,
    /// Поле `rate` из описания интерфейса.
    pub rate: SharedString,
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
    pub interval: SharedString,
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
    pub name: SharedString,
    /// Поле `currency-id` из описания интерфейса.
    pub currency_id: i32,
    /// Поле `open-date` из описания интерфейса.
    pub open_date: SharedString,
    /// Поле `open-sum` из описания интерфейса.
    pub open_sum: SharedString,
    /// Поле `parent-id` из описания интерфейса.
    pub parent_id: i32,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RefRow {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: SharedString,
    /// Поле `parent` из описания интерфейса.
    pub parent: SharedString,
    /// Поле `direction` из описания интерфейса.
    pub direction: i32,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RefDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: SharedString,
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
    pub date: SharedString,
    /// Поле `national` из описания интерфейса.
    pub national: SharedString,
    /// Поле `foreign` из описания интерфейса.
    pub foreign: SharedString,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CurrencyDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: SharedString,
    /// Поле `iso` из описания интерфейса.
    pub iso: SharedString,
    /// Поле `digits` из описания интерфейса.
    pub digits: SharedString,
    /// Поле `is-national` из описания интерфейса.
    pub is_national: bool,
    /// Поле `disabled` из описания интерфейса.
    pub disabled: bool,
    /// Поле `denominate` из описания интерфейса.
    pub denominate: bool,
    /// Поле `symbol` из описания интерфейса.
    pub symbol: SharedString,
    /// Поле `notes` из описания интерфейса.
    pub notes: SharedString,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CurRateRow {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `date` из описания интерфейса.
    pub date: SharedString,
    /// Поле `nominal` из описания интерфейса.
    pub nominal: SharedString,
    /// Поле `rub` из описания интерфейса.
    pub rub: SharedString,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FlagSettingsDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: SharedString,
    /// Поле `icon` из описания интерфейса.
    pub icon: i32,
    /// Поле `color` из описания интерфейса.
    pub color: i32,
    /// Поле `notes` из описания интерфейса.
    pub notes: SharedString,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FilterDraft {
    /// Поле `from` из описания интерфейса.
    pub from: SharedString,
    /// Поле `to` из описания интерфейса.
    pub to: SharedString,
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
    pub contents: SharedString,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FilterSettings {
    /// Поле `period` из описания интерфейса.
    pub period: i32,
    /// Поле `from` из описания интерфейса.
    pub from: SharedString,
    /// Поле `to` из описания интерфейса.
    pub to: SharedString,
    /// Поле `direction` из описания интерфейса.
    pub direction: i32,
    /// Поле `currency-id` из описания интерфейса.
    pub currency_id: i32,
    /// Поле `currency-idx` из описания интерфейса.
    pub currency_idx: i32,
    /// Поле `sum-enabled` из описания интерфейса.
    pub sum_enabled: bool,
    /// Поле `sum-from` из описания интерфейса.
    pub sum_from: SharedString,
    /// Поле `sum-to` из описания интерфейса.
    pub sum_to: SharedString,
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
    pub sel: SharedString,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BookmarkDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: SharedString,
    /// Поле `visible` из описания интерфейса.
    pub visible: bool,
    /// Поле `sort-mode` из описания интерфейса.
    pub sort_mode: i32,
    /// Поле `apply-filter` из описания интерфейса.
    pub apply_filter: bool,
    /// Поле `cols` из описания интерфейса.
    pub cols: SharedString,
    /// Поле `btype` из описания интерфейса.
    pub btype: i32,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SectionDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: SharedString,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AccSettingsDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: SharedString,
    /// Поле `open-date` из описания интерфейса.
    pub open_date: SharedString,
    /// Поле `open-sum` из описания интерфейса.
    pub open_sum: SharedString,
    /// Поле `currency-id` из описания интерфейса.
    pub currency_id: i32,
    /// Поле `is-card` из описания интерфейса.
    pub is_card: bool,
    /// Поле `belongs-to` из описания интерфейса.
    pub belongs_to: SharedString,
    /// Поле `notes` из описания интерфейса.
    pub notes: SharedString,
    /// Поле `number` из описания интерфейса.
    pub number: SharedString,
    /// Поле `bik` из описания интерфейса.
    pub bik: SharedString,
    /// Поле `korr` из описания интерфейса.
    pub korr: SharedString,
    /// Поле `bank` из описания интерфейса.
    pub bank: SharedString,
    /// Поле `accrue` из описания интерфейса.
    pub accrue: bool,
    /// Поле `rate` из описания интерфейса.
    pub rate: SharedString,
    /// Поле `rate-period` из описания интерфейса.
    pub rate_period: i32,
    /// Поле `accrue-num` из описания интерфейса.
    pub accrue_num: SharedString,
    /// Поле `accrue-period` из описания интерфейса.
    pub accrue_period: i32,
    /// Поле `accrue-from` из описания интерфейса.
    pub accrue_from: SharedString,
    /// Поле `accrue-to` из описания интерфейса.
    pub accrue_to: SharedString,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CatSettingsDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: SharedString,
    /// Поле `sublevel` из описания интерфейса.
    pub sublevel: bool,
    /// Поле `belongs-to` из описания интерфейса.
    pub belongs_to: SharedString,
    /// Поле `notes` из описания интерфейса.
    pub notes: SharedString,
    /// Поле `direction` из описания интерфейса.
    pub direction: i32,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DestSettingsDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: SharedString,
    /// Поле `sublevel` из описания интерфейса.
    pub sublevel: bool,
    /// Поле `belongs-to` из описания интерфейса.
    pub belongs_to: SharedString,
    /// Поле `notes` из описания интерфейса.
    pub notes: SharedString,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AddrSettingsDraft {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: SharedString,
    /// Поле `sublevel` из описания интерфейса.
    pub sublevel: bool,
    /// Поле `belongs-to` из описания интерфейса.
    pub belongs_to: SharedString,
    /// Поле `notes` из описания интерфейса.
    pub notes: SharedString,
    /// Поле `full-name` из описания интерфейса.
    pub full_name: SharedString,
    /// Поле `number` из описания интерфейса.
    pub number: SharedString,
    /// Поле `inn` из описания интерфейса.
    pub inn: SharedString,
    /// Поле `korr` из описания интерфейса.
    pub korr: SharedString,
    /// Поле `bik` из описания интерфейса.
    pub bik: SharedString,
    /// Поле `bank` из описания интерфейса.
    pub bank: SharedString,
    /// Поле `okonh` из описания интерфейса.
    pub okonh: SharedString,
    /// Поле `okpo` из описания интерфейса.
    pub okpo: SharedString,
    /// Поле `legal-address` из описания интерфейса.
    pub legal_address: SharedString,
    /// Поле `phone` из описания интерфейса.
    pub phone: SharedString,
    /// Поле `fax` из описания интерфейса.
    pub fax: SharedString,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ReportSettingsDraft {
    /// Поле `report-type` из описания интерфейса.
    pub report_type: i32,
    /// Поле `period` из описания интерфейса.
    pub period: i32,
    /// Поле `from` из описания интерфейса.
    pub from: SharedString,
    /// Поле `to` из описания интерфейса.
    pub to: SharedString,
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
    pub sum_from: SharedString,
    /// Поле `sum-to` из описания интерфейса.
    pub sum_to: SharedString,
    /// Поле `accounts` из описания интерфейса.
    pub accounts: SharedString,
    /// Поле `categories` из описания интерфейса.
    pub categories: SharedString,
    /// Поле `destinations` из описания интерфейса.
    pub destinations: SharedString,
    /// Поле `addresses` из описания интерфейса.
    pub addresses: SharedString,
    /// Поле `flags` из описания интерфейса.
    pub flags: SharedString,
    /// Поле `add-new-accounts` из описания интерфейса.
    pub add_new_accounts: bool,
    /// Поле `layout-split` из описания интерфейса.
    pub layout_split: i32,
    /// Поле `layout-interval` из описания интерфейса.
    pub layout_interval: i32,
    /// Поле `layout-count` из описания интерфейса.
    pub layout_count: i32,
    /// Поле `layout-step` из описания интерфейса.
    pub layout_step: SharedString,
    /// Поле `chart-dim` из описания интерфейса.
    pub chart_dim: i32,
    /// Поле `chart-period` из описания интерфейса.
    pub chart_period: i32,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ReportRow {
    /// Поле `c1` из описания интерфейса.
    pub c1: SharedString,
    /// Поле `c2` из описания интерфейса.
    pub c2: SharedString,
    /// Поле `c3` из описания интерфейса.
    pub c3: SharedString,
    /// Поле `c4` из описания интерфейса.
    pub c4: SharedString,
    /// Поле `c5` из описания интерфейса.
    pub c5: SharedString,
    /// Поле `c6` из описания интерфейса.
    pub c6: SharedString,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ChartBar {
    /// Поле `label` из описания интерфейса.
    pub label: SharedString,
    /// Поле `value` из описания интерфейса.
    pub value: f32,
    /// Поле `color` из описания интерфейса.
    pub color: Color,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ChartSlice {
    /// Поле `label` из описания интерфейса.
    pub label: SharedString,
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
    pub text: SharedString,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct StatusInfo {
    /// Поле `currency` из описания интерфейса.
    pub currency: SharedString,
    /// Поле `balance` из описания интерфейса.
    pub balance: SharedString,
    /// Поле `op-count` из описания интерфейса.
    pub op_count: SharedString,
    /// Поле `filter` из описания интерфейса.
    pub filter: SharedString,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DeclarationDraft {
    /// Поле `period` из описания интерфейса.
    pub period: SharedString,
    /// Поле `adjust` из описания интерфейса.
    pub adjust: i32,
    /// Поле `tax-code` из описания интерфейса.
    pub tax_code: SharedString,
    /// Поле `oktmo` из описания интерфейса.
    pub oktmo: SharedString,
    /// Поле `kbk` из описания интерфейса.
    pub kbk: SharedString,
    /// Поле `category` из описания интерфейса.
    pub category: SharedString,
    /// Поле `status` из описания интерфейса.
    pub status: SharedString,
    /// Поле `lastname` из описания интерфейса.
    pub lastname: SharedString,
    /// Поле `firstname` из описания интерфейса.
    pub firstname: SharedString,
    /// Поле `middlename` из описания интерфейса.
    pub middlename: SharedString,
    /// Поле `inn` из описания интерфейса.
    pub inn: SharedString,
    /// Поле `birth-date` из описания интерфейса.
    pub birth_date: SharedString,
    /// Поле `doc-code` из описания интерфейса.
    pub doc_code: SharedString,
    /// Поле `doc-series` из описания интерфейса.
    pub doc_series: SharedString,
    /// Поле `doc-number` из описания интерфейса.
    pub doc_number: SharedString,
    /// Поле `doc-date` из описания интерфейса.
    pub doc_date: SharedString,
    /// Поле `country` из описания интерфейса.
    pub country: SharedString,
    /// Поле `phone` из описания интерфейса.
    pub phone: SharedString,
    /// Поле `income-sum` из описания интерфейса.
    pub income_sum: SharedString,
    /// Поле `non-taxable` из описания интерфейса.
    pub non_taxable: SharedString,
    /// Поле `deduction` из описания интерфейса.
    pub deduction: SharedString,
    /// Поле `tax-refund` из описания интерфейса.
    pub tax_refund: bool,
    /// Поле `return-bik` из описания интерфейса.
    pub return_bik: SharedString,
    /// Поле `return-account` из описания интерфейса.
    pub return_account: SharedString,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DeclSourceRow {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `name` из описания интерфейса.
    pub name: SharedString,
    /// Поле `inn` из описания интерфейса.
    pub inn: SharedString,
    /// Поле `kind` из описания интерфейса.
    pub kind: i32,
    /// Поле `code` из описания интерфейса.
    pub code: SharedString,
    /// Поле `sum` из описания интерфейса.
    pub sum: SharedString,
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DebtRow {
    /// Поле `id` из описания интерфейса.
    pub id: i32,
    /// Поле `kind` из описания интерфейса.
    pub kind: i32,
    /// Поле `name` из описания интерфейса.
    pub name: SharedString,
    /// Поле `who` из описания интерфейса.
    pub who: SharedString,
    /// Поле `sum` из описания интерфейса.
    pub sum: SharedString,
    /// Поле `date-from` из описания интерфейса.
    pub date_from: SharedString,
    /// Поле `date-to` из описания интерфейса.
    pub date_to: SharedString,
    /// Поле `rate` из описания интерфейса.
    pub rate: SharedString,
    /// Поле `paid` из описания интерфейса.
    pub paid: SharedString,
    /// Поле `remaining` из описания интерфейса.
    pub remaining: SharedString,
    /// Поле `interest` из описания интерфейса.
    pub interest: SharedString,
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
    pub name: SharedString,
    /// Поле `address-id` из описания интерфейса.
    pub address_id: i32,
    /// Поле `account-id` из описания интерфейса.
    pub account_id: i32,
    /// Поле `currency-id` из описания интерфейса.
    pub currency_id: i32,
    /// Поле `sum` из описания интерфейса.
    pub sum: SharedString,
    /// Поле `date-from` из описания интерфейса.
    pub date_from: SharedString,
    /// Поле `date-to` из описания интерфейса.
    pub date_to: SharedString,
    /// Поле `rate` из описания интерфейса.
    pub rate: SharedString,
    /// Поле `rate-period` из описания интерфейса.
    pub rate_period: i32,
    /// Поле `warn` из описания интерфейса.
    pub warn: bool,
    /// Поле `warn-days` из описания интерфейса.
    pub warn_days: SharedString,
    /// Поле `notes` из описания интерфейса.
    pub notes: SharedString,
}
