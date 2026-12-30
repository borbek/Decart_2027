// Сгенерировано из `src-tauri/src/state_types.rs` (ts-rs).
// Не редактировать вручную: перегенерировать командой
//   TS_RS_WRITE=1 cargo test --release --lib ts_export

export type TabInfo = {
  id: number;
  title: string;
  subtitle: string;
  isSelected: boolean;
  isBookmark: boolean;
  isGroup: boolean;
  groupId: number;
  visible: boolean;
  icon: number;
  marked: boolean;
};

export type FlagItem = {
  id: number;
  name: string;
  icon: number;
  color: number;
};

export type OperationRow = {
  id: number;
  date: string;
  contents: string;
  notes: string;
  amount: string;
  expense: string;
  income: string;
  balance: string;
  remain: string;
  remainPct: string;
  category: string;
  destination: string;
  address: string;
  account: string;
  flags: string;
  flagsList: Array<FlagItem>;
  currency: string;
  rub: string;
  isSelected: boolean;
  isChecked: boolean;
  isIncome: boolean;
  isUnconfirmed: boolean;
  isExpanded: boolean;
  detailRole: number;
  groupId: number;
  childCount: number;
  isPeriodic: boolean;
  isAuto: boolean;
};

export type MenuAction = {
  title: string;
  id: string;
  checked: boolean;
  menu: string;
  separator: boolean;
  submenu: string;
  visible: boolean;
  enabled: boolean;
};

export type ComboItem = {
  id: number;
  text: string;
};

export type OpDraft = {
  id: number;
  accountId: number;
  date: string;
  sum: string;
  currencyId: number;
  categoryId: number;
  destinationId: number;
  addressId: number;
  contents: string;
  notes: string;
  periodicity: string;
  interval: number;
  isIncome: boolean;
  toAccountId: number;
  rate: string;
};

export type OpPropsDraft = {
  id: number;
  periodic: boolean;
  periodIndex: number;
  interval: string;
  markSeq: boolean;
  seqFlagId: number;
  seqEnd: boolean;
};

export type AccountDraft = {
  id: number;
  name: string;
  currencyId: number;
  openDate: string;
  openSum: string;
  parentId: number;
};

export type RefRow = {
  id: number;
  name: string;
  parent: string;
  direction: number;
};

export type RefDraft = {
  id: number;
  name: string;
  parentId: number;
  direction: number;
};

export type RateDraft = {
  id: number;
  date: string;
  national: string;
  foreign: string;
};

export type CurrencyDraft = {
  id: number;
  name: string;
  iso: string;
  digits: string;
  isNational: boolean;
  disabled: boolean;
  denominate: boolean;
  symbol: string;
  notes: string;
};

export type CurRateRow = {
  id: number;
  date: string;
  nominal: string;
  rub: string;
};

export type FlagSettingsDraft = {
  id: number;
  name: string;
  icon: number;
  color: number;
  notes: string;
};

export type FilterDraft = {
  from: string;
  to: string;
  accountId: number;
  categoryId: number;
  destinationId: number;
  addressId: number;
  flagId: number;
  direction: number;
  contents: string;
};

export type FilterSettings = {
  period: number;
  from: string;
  to: string;
  direction: number;
  currencyId: number;
  currencyIdx: number;
  sumEnabled: boolean;
  sumFrom: string;
  sumTo: string;
  listType: number;
  includeAccounts: boolean;
  includeCategories: boolean;
  includeDestinations: boolean;
  includeAddresses: boolean;
  includeFlags: boolean;
  excludeAll: boolean;
  addNewAccounts: boolean;
  sel: string;
};

export type BookmarkDraft = {
  id: number;
  name: string;
  visible: boolean;
  sortMode: number;
  applyFilter: boolean;
  cols: string;
  btype: number;
};

export type SectionDraft = {
  id: number;
  name: string;
};

export type AccSettingsDraft = {
  id: number;
  name: string;
  openDate: string;
  openSum: string;
  currencyId: number;
  isCard: boolean;
  belongsTo: string;
  notes: string;
  number: string;
  bik: string;
  korr: string;
  bank: string;
  accrue: boolean;
  rate: string;
  ratePeriod: number;
  accrueNum: string;
  accruePeriod: number;
  accrueFrom: string;
  accrueTo: string;
};

export type CatSettingsDraft = {
  id: number;
  name: string;
  sublevel: boolean;
  belongsTo: string;
  notes: string;
  direction: number;
};

export type DestSettingsDraft = {
  id: number;
  name: string;
  sublevel: boolean;
  belongsTo: string;
  notes: string;
};

export type AddrSettingsDraft = {
  id: number;
  name: string;
  sublevel: boolean;
  belongsTo: string;
  notes: string;
  fullName: string;
  number: string;
  inn: string;
  korr: string;
  bik: string;
  bank: string;
  okonh: string;
  okpo: string;
  legalAddress: string;
  phone: string;
  fax: string;
};

export type ReportSettingsDraft = {
  reportType: number;
  period: number;
  from: string;
  to: string;
  currencyId: number;
  includeUnconfirmed: boolean;
  accountId: number;
  categoryId: number;
  destinationId: number;
  addressId: number;
  flagId: number;
  direction: number;
  sumFrom: string;
  sumTo: string;
  accounts: string;
  categories: string;
  destinations: string;
  addresses: string;
  flags: string;
  addNewAccounts: boolean;
  layoutSplit: number;
  layoutInterval: number;
  layoutCount: number;
  layoutStep: string;
  chartDim: number;
  chartPeriod: number;
};

export type ReportRow = {
  c1: string;
  c2: string;
  c3: string;
  c4: string;
  c5: string;
  c6: string;
};

export type ChartBar = {
  label: string;
  value: number;
  color: string;
};

export type ChartSlice = {
  label: string;
  value: number;
  color: string;
  x1: number;
  y1: number;
  x2: number;
  y2: number;
  large: boolean;
  sweep: boolean;
  show: boolean;
  text: string;
};

export type StatusInfo = {
  currency: string;
  balance: string;
  opCount: string;
  filter: string;
};

export type DeclarationDraft = {
  period: string;
  adjust: number;
  taxCode: string;
  oktmo: string;
  kbk: string;
  category: string;
  status: string;
  lastname: string;
  firstname: string;
  middlename: string;
  inn: string;
  birthDate: string;
  docCode: string;
  docSeries: string;
  docNumber: string;
  docDate: string;
  country: string;
  phone: string;
  incomeSum: string;
  nonTaxable: string;
  deduction: string;
  taxRefund: boolean;
  returnBik: string;
  returnAccount: string;
};

export type DeclSourceRow = {
  id: number;
  name: string;
  inn: string;
  kind: number;
  code: string;
  sum: string;
};

export type DebtRow = {
  id: number;
  kind: number;
  name: string;
  who: string;
  sum: string;
  dateFrom: string;
  dateTo: string;
  rate: string;
  paid: string;
  remaining: string;
  interest: string;
  closed: boolean;
};

export type DebtDraft = {
  id: number;
  kind: number;
  name: string;
  addressId: number;
  accountId: number;
  currencyId: number;
  sum: string;
  dateFrom: string;
  dateTo: string;
  rate: string;
  ratePeriod: number;
  warn: boolean;
  warnDays: string;
  notes: string;
};

export type ReportViewData = {
  title: string;
  rows: Array<ReportRow>;
  bars: Array<ChartBar>;
  slices: Array<ChartSlice>;
  maxValue: number;
};
