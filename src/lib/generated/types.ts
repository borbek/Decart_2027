// Типы интерфейса Decart 2027.
// Должны совпадать с `src-tauri/src/state_types.rs` и `PROP_KEYS`.

export interface TabInfo {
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
}

export interface FlagItem {
  id: number;
  name: string;
  icon: number;
  color: number;
}

export interface OperationRow {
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
  flagsList: FlagItem[];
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
}

export interface MenuAction {
  title: string;
  id: string;
  checked: boolean;
  menu: string;
  separator: boolean;
  submenu: string;
  visible: boolean;
  enabled: boolean;
}

export interface ComboItem {
  id: number;
  text: string;
}

export interface OpDraft {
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
}

export interface OpPropsDraft {
  id: number;
  periodic: boolean;
  periodIndex: number;
  interval: string;
  markSeq: boolean;
  seqFlagId: number;
  seqEnd: boolean;
}

export interface AccountDraft {
  id: number;
  name: string;
  currencyId: number;
  openDate: string;
  openSum: string;
  parentId: number;
}

export interface RefRow {
  id: number;
  name: string;
  parent: string;
  direction: number;
}

export interface RefDraft {
  id: number;
  name: string;
  parentId: number;
  direction: number;
}

export interface RateDraft {
  id: number;
  date: string;
  national: string;
  foreign: string;
}

export interface CurrencyDraft {
  id: number;
  name: string;
  iso: string;
  digits: string;
  isNational: boolean;
  disabled: boolean;
  denominate: boolean;
  symbol: string;
  notes: string;
}

export interface CurRateRow {
  id: number;
  date: string;
  nominal: string;
  rub: string;
}

export interface FlagSettingsDraft {
  id: number;
  name: string;
  icon: number;
  color: number;
  notes: string;
}

export interface FilterDraft {
  from: string;
  to: string;
  accountId: number;
  categoryId: number;
  destinationId: number;
  addressId: number;
  flagId: number;
  direction: number;
  contents: string;
}

export interface FilterSettings {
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
}

export interface BookmarkDraft {
  id: number;
  name: string;
  visible: boolean;
  sortMode: number;
  applyFilter: boolean;
  cols: string;
  btype: number;
}

export interface SectionDraft {
  id: number;
  name: string;
}

export interface AccSettingsDraft {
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
}

export interface CatSettingsDraft {
  id: number;
  name: string;
  sublevel: boolean;
  belongsTo: string;
  notes: string;
  direction: number;
}

export interface DestSettingsDraft {
  id: number;
  name: string;
  sublevel: boolean;
  belongsTo: string;
  notes: string;
}

export interface AddrSettingsDraft {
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
}

export interface ReportSettingsDraft {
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
}

export interface ReportRow {
  c1: string;
  c2: string;
  c3: string;
  c4: string;
  c5: string;
  c6: string;
}

export interface ChartBar {
  label: string;
  value: number;
  color: string;
}

export interface ChartSlice {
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
}

export interface StatusInfo {
  currency: string;
  balance: string;
  opCount: string;
  filter: string;
}

export interface DeclarationDraft {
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
}

export interface DeclSourceRow {
  id: number;
  name: string;
  inn: string;
  kind: number;
  code: string;
  sum: string;
}

export interface DebtRow {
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
}

export interface DebtDraft {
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
}

export interface AppState {
  menuActions: MenuAction[];
  menuAll: MenuAction[];
  menuHeight: number;
  submenuHeight: number;
  menuOpenId: string;
  menuSubmenuActive: boolean;
  menuDropX: number;
  menuDropY: number;
  tabs: TabInfo[];
  activeBookmarkGroup: number;
  groupDialogVisible: boolean;
  groupItems: ComboItem[];
  groupName: string;
  groupTabTitle: string;
  groupTabIdx: number;
  ops: OperationRow[];
  sortArrows: string[];
  status: StatusInfo;
  dbTitle: string;
  accounts: ComboItem[];
  categories: ComboItem[];
  destinations: ComboItem[];
  addresses: ComboItem[];
  currencies: ComboItem[];
  flags: ComboItem[];
  flagItems: FlagItem[];
  parents: ComboItem[];
  templates: ComboItem[];
  opDraft: OpDraft;
  opPropsDraft: OpPropsDraft;
  opPropsVisible: boolean;
  opPropsOnlyTab: number;
  opPropsActiveTab: number;
  opPropsInfoDate: string;
  opPropsInfoCategory: string;
  opPropsInfoAddress: string;
  opPropsInfoDestination: string;
  opPropsFlagsChecked: boolean[];
  opPropsPeriodIndex: number;
  opPropsSeqIndex: number;
  accountDraft: AccountDraft;
  refDraft: RefDraft;
  rateDraft: RateDraft;
  filterDraft: FilterDraft;
  filterCategoryIds: number[];
  bookmarkDraft: BookmarkDraft;
  reportDraft: ReportSettingsDraft;
  opFlagsChecked: boolean[];
  opTableFlagsChecked: boolean[];
  calcExpr: string;
  declarationDraft: DeclarationDraft;
  declarationSourcesText: string;
  opDialogVisible: boolean;
  accountDialogVisible: boolean;
  refDialogVisible: boolean;
  currencyDialogVisible: boolean;
  filterDialogVisible: boolean;
  bookmarkDialogVisible: boolean;
  bookmarkAddVisible: boolean;
  bookmarkAddKind: number;
  reportDialogVisible: boolean;
  reportViewerVisible: boolean;
  declarationDialogVisible: boolean;
  declSectionsSetup: boolean;
  messageVisible: boolean;
  messageTitle: string;
  messageText: string;
  refKind: string;
  refList: RefRow[];
  refParents: ComboItem[];
  refSelectedIdx: number;
  refIdxParent: number;
  viewTabsTop: boolean;
  viewTabIcons: boolean;
  viewToolbar: boolean;
  viewInfo: boolean;
  viewTooltips: boolean;
  viewBigButtons: boolean;
  viewBwButtons: boolean;
  viewStripes: boolean;
  submenuActions: MenuAction[];
  settingsVisible: boolean;
  settingsTab: number;
  settingsOnlyTab: number;
  bmSortOp: number;
  settingsRates: boolean;
  generalSettingsVisible: boolean;
  generalSettingsTab: number;
  genShowStart: boolean;
  genStartKind: number;
  genStriped: boolean;
  genColorA: number;
  genColorB: number;
  genSortWithinDay: boolean;
  genSortAsc: boolean;
  genThousandSep: boolean;
  genUseDebts: boolean;
  genBackupData: boolean;
  genAutosaveData: boolean;
  genAutosaveIdx: number;
  genLangIdx: number;
  genPwdEnabled: boolean;
  genPwdOld: string;
  genPwdNew: string;
  genPwdConfirm: string;
  genConfirmDelOp: boolean;
  genConfirmDelList: boolean;
  genConfirmAddBookmark: boolean;
  genConfirmExit: boolean;
  genConfirmSaveExit: boolean;
  genMsgPeriodic: boolean;
  genMsgAccrual: boolean;
  genMsgDebtDue: boolean;
  genMsgMarkAccrual: boolean;
  genMsgMarkIdx: number;
  settingsBookmarks: ComboItem[];
  settingsBookmarkSelect: number;
  settingsBookmarkAdding: boolean;
  settingsBookmarkDraft: BookmarkDraft;
  settingsBookmarkCols: string[];
  settingsBookmarkColChecked: boolean[];
  settingsSections: ComboItem[];
  settingsSectionSelect: number;
  settingsSectionAdding: boolean;
  settingsSectionDraft: SectionDraft;
  settingsAccs: ComboItem[];
  settingsAccSelect: number;
  settingsAccAdding: boolean;
  settingsAccDraft: AccSettingsDraft;
  settingsAccIdxCurrency: number;
  settingsAccIdxOwner: number;
  asCalYear: number;
  asCalMonth: number;
  asCalCells: string[];
  asCalToday: number;
  settingsCats: ComboItem[];
  settingsCatSelect: number;
  settingsCatAdding: boolean;
  settingsCatDraft: CatSettingsDraft;
  settingsDests: ComboItem[];
  settingsDestSelect: number;
  settingsDestAdding: boolean;
  settingsDestDraft: DestSettingsDraft;
  settingsAddrs: ComboItem[];
  settingsAddrSelect: number;
  settingsAddrAdding: boolean;
  settingsAddrReq: boolean;
  settingsAddrDraft: AddrSettingsDraft;
  settingsCurList: ComboItem[];
  settingsCurSelect: number;
  settingsCurAdding: boolean;
  settingsCurDraft: CurrencyDraft;
  settingsCurRates: CurRateRow[];
  settingsCurRateSelect: number;
  settingsCurRateLoading: boolean;
  settingsCurStatus: string;
  settingsFlags: ComboItem[];
  settingsFlagSelect: number;
  settingsFlagAdding: boolean;
  settingsFlagDraft: FlagSettingsDraft;
  filterSettingsVisible: boolean;
  filterSettings: FilterSettings;
  filterTemplates: ComboItem[];
  filterTemplateIdx: number;
  filterCurrencies: ComboItem[];
  filterCurrencyIdx: number;
  filterPeriodIdx: number;
  filterList: ComboItem[];
  filterChecked: boolean[];
  tableColDate: boolean;
  tableColCategory: boolean;
  tableColContents: boolean;
  tableColAddress: boolean;
  tableColDestination: boolean;
  tableColExpense: boolean;
  tableColIncome: boolean;
  tableColBalance: boolean;
  tableColRemainPct: boolean;
  tableColCurrency: boolean;
  tableColRub: boolean;
  tableColFlags: boolean;
  tableColNotes: boolean;
  tableColAccount: boolean;
  opIdxAccount: number;
  opIdxCategory: number;
  opIdxDestination: number;
  opIdxAddress: number;
  opIdxCurrency: number;
  opIdxPeriod: number;
  opTransferMode: boolean;
  opIdxToAccount: number;
  accIdxCurrency: number;
  accIdxParent: number;
  curSelected: number;
  curName: string;
  curIso: number;
  curDigits: number;
  curNational: boolean;
  rates: RateDraft[];
  filterIdxAccount: number;
  filterIdxCategory: number;
  filterIdxDestination: number;
  filterIdxAddress: number;
  filterIdxFlag: number;
  filterIdxDirection: number;
  bookmarkSelectedIdx: number;
  reportIdxType: number;
  reportIdxPeriod: number;
  reportIdxCurrency: number;
  reportIdxAccount: number;
  reportIdxCategory: number;
  reportIdxDestination: number;
  reportIdxAddress: number;
  reportIdxFlag: number;
  reportIdxTemplate: number;
  reportFilterType: number;
  reportFilterItems: ComboItem[];
  reportFilterChecked: boolean[];
  reportTitle: string;
  reportTab: number;
  reportRows: ReportRow[];
  reportMaxValue: number;
  reportBars: ChartBar[];
  reportSlices: ChartSlice[];
  opEditRow: number;
  opEditCol: number;
  opSelectedRow: number;
  opEnsureRow: number;
  tcalYear: number;
  tcalMonth: number;
  tcalCells: string[];
  tcalToday: number;
  tcalVisible: boolean;
  tcalcExpr: string;
  opCalYear: number;
  opCalMonth: number;
  opCalCells: string[];
  opCalToday: number;
  accCalYear: number;
  accCalMonth: number;
  accCalCells: string[];
  accCalToday: number;
  filterCalYear: number;
  filterCalMonth: number;
  filterCalCells: string[];
  filterCalToday: number;
  reportCalYear: number;
  reportCalMonth: number;
  reportCalCells: string[];
  reportCalToday: number;
  fsCalYear: number;
  fsCalMonth: number;
  fsCalCells: string[];
  fsCalToday: number;
  tipsVisible: boolean;
  tipsText: string;
  tipsIndex: number;
  tipsTotal: number;
}

export type Patches = Partial<AppState>;
