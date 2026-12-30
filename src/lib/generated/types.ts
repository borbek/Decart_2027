// Типы интерфейса Decart 2027.
// DTO сгенерированы из `src-tauri/src/state_types.rs` в `dto.ts` (ts-rs);
// `AppState` и `Patches` поддерживаются вручную под стражем
// `src-tauri/tests/contract_sync.rs` (`PROP_KEYS`).

import type {
  TabInfo,
  FlagItem,
  OperationRow,
  MenuAction,
  ComboItem,
  OpDraft,
  OpPropsDraft,
  AccountDraft,
  RefRow,
  RefDraft,
  RateDraft,
  CurrencyDraft,
  CurRateRow,
  FlagSettingsDraft,
  FilterDraft,
  FilterSettings,
  BookmarkDraft,
  SectionDraft,
  AccSettingsDraft,
  CatSettingsDraft,
  DestSettingsDraft,
  AddrSettingsDraft,
  ReportSettingsDraft,
  ReportRow,
  ChartBar,
  ChartSlice,
  StatusInfo,
  DeclarationDraft,
  DeclSourceRow,
  DebtRow,
  DebtDraft,
} from './dto';

export type * from './dto';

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
