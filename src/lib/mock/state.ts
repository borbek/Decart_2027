// Демонстрационные данные для запуска интерфейса в браузере.
//
// Состояние намеренно повторяет структуру настоящего бэкенда: те же поля,
// те же форматированные строки сумм и дат. Это позволяет сравнивать Svelte-
// интерфейс с React-версией без сборки Tauri.

import type {
	AccSettingsDraft,
	AddrSettingsDraft,
	AppState,
	CatSettingsDraft,
	ComboItem,
	CurrencyDraft,
	DestSettingsDraft,
	FlagItem,
	FlagSettingsDraft,
	OperationRow,
	TabInfo,
} from '../generated/types';
import { initialState } from '../generated/api';
import { formatDate, money } from '../format';

export interface MockData {
	state: AppState;
	/** Дочерние строки детализации: groupId → список. */
	detailChildren: Map<number, OperationRow[]>;
	/** Исходные суммы операций: id → число (для пересчёта баланса). */
	opValue: Map<number, number>;
	/** Рабочая копия настроек курсов. */
	rateSeq: number;
}

let seq = 1000;

export function nextId(): number {
	seq += 1;
	return seq;
}

const item = (id: number, text: string): ComboItem => ({ id, text });

export const FLAG_ROWS: FlagItem[] = [
	{ id: 1, name: 'Не включать в декларацию', icon: 10, color: 12 },
	{ id: 2, name: 'Операция не подтверждена', icon: 2, color: 4 },
	{ id: 3, name: 'Отказ банка', icon: 8, color: 9 },
	{ id: 4, name: 'Отказ пользователя', icon: 8, color: 10 },
	{ id: 5, name: 'Отправлена в банк', icon: 0, color: 3 },
	{ id: 6, name: 'Проведена банком', icon: 0, color: 6 },
];

const TAB_ICONS = [0, 1, 2, 0, 1, 2, -1];

function tab(
	id: number,
	title: string,
	isSelected: boolean,
	isBookmark: boolean,
	icon: number,
	extra: Partial<TabInfo> = {},
): TabInfo {
	return {
		id,
		title,
		subtitle: '',
		isSelected,
		isBookmark,
		isGroup: false,
		groupId: 0,
		visible: true,
		icon,
		marked: false,
		...extra,
	};
}

interface DraftOp {
	date: string;
	category: string;
	contents: string;
	address: string;
	destination: string;
	value: number; // > 0 — приход, < 0 — расход
	account: string;
	notes?: string;
	flags?: number[];
	unconfirmed?: boolean;
}

const RAW_OPS: DraftOp[] = [
	{ date: '01.07.2026', category: 'Зарплата', contents: 'Зарплата за июнь', address: 'Работодатель', destination: 'Работа', value: 92000, account: 'Зарплатная карта' },
	{ date: '02.07.2026', category: 'Жильё', contents: 'Аренда квартиры', address: 'Арендодатель', destination: 'Семья', value: -35000, account: 'Расходы', flags: [5] },
	{ date: '03.07.2026', category: 'Продукты', contents: 'Пятёрочка', address: 'Пятёрочка', destination: 'Семья', value: -2450.5, account: 'Зарплатная карта' },
	{ date: '04.07.2026', category: 'Транспорт', contents: 'Яндекс Такси', address: 'Яндекс Такси', destination: 'Личное', value: -640, account: 'Зарплатная карта' },
	{ date: '06.07.2026', category: 'Продукты', contents: 'Магнит', address: 'Магнит', destination: 'Семья', value: -1870.2, account: 'Наличные' },
	{ date: '08.07.2026', category: 'Развлечения', contents: 'Кино', address: 'Синема Парк', destination: 'Семья', value: -1200, account: 'Зарплатная карта' },
	{ date: '10.07.2026', category: 'Прочие доходы', contents: 'Возврат долга', address: 'Иванов И.', destination: 'Личное', value: 5000, account: 'Наличные' },
	{ date: '12.07.2026', category: 'Продукты', contents: 'Пятёрочка', address: 'Пятёрочка', destination: 'Семья', value: -3120.75, account: 'Зарплатная карта' },
	{ date: '14.07.2026', category: 'Одежда', contents: 'Летняя обувь', address: 'Sportmaster', destination: 'Личное', value: -5890, account: 'Зарплатная карта' },
	{ date: '16.07.2026', category: 'Кафе', contents: 'Кофейня', address: 'Шоколадница', destination: 'Личное', value: -540, account: 'Наличные', unconfirmed: true },
	{ date: '18.07.2026', category: 'Транспорт', contents: 'Бензин', address: 'Лукойл', destination: 'Личное', value: -3200, account: 'Зарплатная карта' },
	{ date: '20.07.2026', category: 'Жильё', contents: 'Коммунальные услуги', address: 'Мосэнерго', destination: 'Семья', value: -4700, account: 'Расходы' },
	{ date: '25.07.2026', category: 'Продукты', contents: 'Ашан', address: 'Ашан', destination: 'Семья', value: -5340.4, account: 'Зарплатная карта' },
	{ date: '01.08.2026', category: 'Зарплата', contents: 'Зарплата за июль', address: 'Работодатель', destination: 'Работа', value: 92000, account: 'Зарплатная карта' },
	{ date: '02.08.2026', category: 'Жильё', contents: 'Аренда квартиры', address: 'Арендодатель', destination: 'Семья', value: -35000, account: 'Расходы', flags: [5] },
	{ date: '03.08.2026', category: 'Продукты', contents: 'Пятёрочка', address: 'Пятёрочка', destination: 'Семья', value: -2680.1, account: 'Зарплатная карта' },
	{ date: '05.08.2026', category: 'Здоровье', contents: 'Аптека', address: 'Аптека 36,6', destination: 'Личное', value: -1450, account: 'Наличные' },
	{ date: '07.08.2026', category: 'Транспорт', contents: 'Метро', address: 'Метрополитен', destination: 'Личное', value: -620, account: 'Наличные' },
	{ date: '09.08.2026', category: 'Развлечения', contents: 'Концерт', address: 'КЗ Зарядье', destination: 'Семья', value: -4500, account: 'Зарплатная карта' },
	{ date: '11.08.2026', category: 'Продукты', contents: 'Магнит', address: 'Магнит', destination: 'Семья', value: -2130.6, account: 'Зарплатная карта' },
	{ date: '14.08.2026', category: 'Транспорт', contents: 'Яндекс Такси', address: 'Яндекс Такси', destination: 'Личное', value: -830, account: 'Зарплатная карта' },
	{ date: '18.08.2026', category: 'Продукты', contents: 'Ашан', address: 'Ашан', destination: 'Семья', value: -4890.35, account: 'Зарплатная карта' },
	{ date: '21.08.2026', category: 'Одежда', contents: 'Джинсы', address: 'Levi’s', destination: 'Личное', value: -7490, account: 'Зарплатная карта' },
	{ date: '24.08.2026', category: 'Кафе', contents: 'Обед', address: 'Столовая', destination: 'Работа', value: -450, account: 'Наличные' },
	{ date: '28.08.2026', category: 'Жильё', contents: 'Интернет', address: 'Ростелеком', destination: 'Семья', value: -900, account: 'Расходы' },
	{ date: '01.09.2026', category: 'Зарплата', contents: 'Зарплата за август', address: 'Работодатель', destination: 'Работа', value: 92000, account: 'Зарплатная карта' },
	{ date: '02.09.2026', category: 'Жильё', contents: 'Аренда квартиры', address: 'Арендодатель', destination: 'Семья', value: -35000, account: 'Расходы', flags: [5] },
	{ date: '03.09.2026', category: 'Продукты', contents: 'Пятёрочка', address: 'Пятёрочка', destination: 'Семья', value: -2990.8, account: 'Зарплатная карта' },
	{ date: '06.09.2026', category: 'Транспорт', contents: 'Бензин', address: 'Лукойл', destination: 'Личное', value: -3450, account: 'Зарплатная карта' },
	{ date: '09.09.2026', category: 'Развлечения', contents: 'Театр', address: 'МХТ им. Чехова', destination: 'Семья', value: -3600, account: 'Зарплатная карта' },
	{ date: '12.09.2026', category: 'Продукты', contents: 'Магнит', address: 'Магнит', destination: 'Семья', value: -2310.45, account: 'Наличные' },
	{ date: '15.09.2026', category: 'Здоровье', contents: 'Стоматология', address: 'Клиника', destination: 'Личное', value: -12400, account: 'Зарплатная карта' },
	{ date: '19.09.2026', category: 'Продукты', contents: 'Ашан', address: 'Ашан', destination: 'Семья', value: -5120, account: 'Зарплатная карта' },
	{ date: '22.09.2026', category: 'Кафе', contents: 'Ужин с друзьями', address: 'Чайхона', destination: 'Личное', value: -2890, account: 'Зарплатная карта' },
	{ date: '26.09.2026', category: 'Прочие доходы', contents: 'Кэшбэк', address: 'Банк', destination: 'Личное', value: 860.5, account: 'Зарплатная карта' },
	{ date: '01.10.2026', category: 'Зарплата', contents: 'Зарплата за сентябрь', address: 'Работодатель', destination: 'Работа', value: 96000, account: 'Зарплатная карта' },
	{ date: '02.10.2026', category: 'Жильё', contents: 'Аренда квартиры', address: 'Арендодатель', destination: 'Семья', value: -35000, account: 'Расходы', flags: [5] },
	{ date: '04.10.2026', category: 'Продукты', contents: 'Пятёрочка', address: 'Пятёрочка', destination: 'Семья', value: -2780.9, account: 'Зарплатная карта' },
	{ date: '07.10.2026', category: 'Транспорт', contents: 'Метро', address: 'Метрополитен', destination: 'Личное', value: -620, account: 'Наличные' },
	{ date: '10.10.2026', category: 'Одежда', contents: 'Куртка', address: 'Uniqlo', destination: 'Личное', value: -8990, account: 'Зарплатная карта' },
	{ date: '13.10.2026', category: 'Продукты', contents: 'Магнит', address: 'Магнит', destination: 'Семья', value: -2540.15, account: 'Зарплатная карта' },
	{ date: '17.10.2026', category: 'Развлечения', contents: 'Боулинг', address: 'Космик', destination: 'Семья', value: -2100, account: 'Наличные' },
	{ date: '20.10.2026', category: 'Жильё', contents: 'Коммунальные услуги', address: 'Мосэнерго', destination: 'Семья', value: -4980, account: 'Расходы' },
	{ date: '24.10.2026', category: 'Продукты', contents: 'Ашан', address: 'Ашан', destination: 'Семья', value: -5430.7, account: 'Зарплатная карта' },
	{ date: '28.10.2026', category: 'Кафе', contents: 'Кофейня', address: 'Шоколадница', destination: 'Личное', value: -610, account: 'Наличные' },
	{ date: '01.11.2026', category: 'Зарплата', contents: 'Зарплата за октябрь', address: 'Работодатель', destination: 'Работа', value: 96000, account: 'Зарплатная карта' },
	{ date: '02.11.2026', category: 'Жильё', contents: 'Аренда квартиры', address: 'Арендодатель', destination: 'Семья', value: -35000, account: 'Расходы', flags: [5] },
	{ date: '05.11.2026', category: 'Продукты', contents: 'Пятёрочка', address: 'Пятёрочка', destination: 'Семья', value: -3050.25, account: 'Зарплатная карта' },
	{ date: '09.11.2026', category: 'Транспорт', contents: 'Яндекс Такси', address: 'Яндекс Такси', destination: 'Личное', value: -720, account: 'Зарплатная карта' },
	{ date: '12.11.2026', category: 'Здоровье', contents: 'Анализы', address: 'Инвитро', destination: 'Личное', value: -3400, account: 'Зарплатная карта' },
	{ date: '16.11.2026', category: 'Продукты', contents: 'Магнит', address: 'Магнит', destination: 'Семья', value: -2180.4, account: 'Наличные' },
	{ date: '20.11.2026', category: 'Развлечения', contents: 'Кино', address: 'Октябрь', destination: 'Семья', value: -900, account: 'Зарплатная карта' },
	{ date: '25.11.2026', category: 'Продукты', contents: 'Ашан', address: 'Ашан', destination: 'Семья', value: -5890.6, account: 'Зарплатная карта' },
	{ date: '30.11.2026', category: 'Жильё', contents: 'Интернет', address: 'Ростелеком', destination: 'Семья', value: -900, account: 'Расходы' },
];

function buildOps(): { ops: OperationRow[]; values: Map<number, number>; balance: number } {
	let running = 50000;
	const ops: OperationRow[] = [];
	const values = new Map<number, number>();
	let id = 1;

	for (const raw of RAW_OPS) {
		running += raw.value;
		const flagsList = (raw.flags ?? []).map((fid) => FLAG_ROWS.find((f) => f.id === fid)!);
		ops.push({
			id,
			date: raw.date,
			contents: raw.contents,
			notes: raw.notes ?? '',
			amount: money(Math.abs(raw.value)),
			expense: raw.value < 0 ? money(Math.abs(raw.value)) : '',
			income: raw.value > 0 ? money(raw.value) : '',
			balance: money(running),
			remain: '',
			remainPct: '',
			category: raw.category,
			destination: raw.destination,
			address: raw.address,
			account: raw.account,
			flags: raw.flags?.map((f) => FLAG_ROWS.find((x) => x.id === f)?.name ?? '').join(', ') ?? '',
			flagsList,
			currency: '₽',
			rub: money(raw.value),
			isSelected: false,
			isChecked: false,
			isIncome: raw.value > 0,
			isUnconfirmed: !!raw.unconfirmed,
			isExpanded: false,
			detailRole: 0,
			groupId: 0,
			childCount: 0,
			isPeriodic: false,
			isAuto: false,
		});
		values.set(id, raw.value);
		id += 1;
	}

	return { ops, values, balance: running };
}

function fullState(): MockData {
	const { ops, values, balance } = buildOps();
	const s: AppState = structuredClone(initialState);

	const accounts = [item(1, 'Расходы'), item(2, 'Зарплатная карта'), item(3, 'Наличные')];
	const categories = [
		item(1, 'Зарплата'),
		item(2, 'Прочие доходы'),
		item(3, 'Продукты'),
		item(4, 'Транспорт'),
		item(5, 'Жильё'),
		item(6, 'Одежда'),
		item(7, 'Развлечения'),
		item(8, 'Кафе'),
		item(9, 'Здоровье'),
	];
	const destinations = [item(1, 'Семья'), item(2, 'Работа'), item(3, 'Личное')];
	const addresses = [
		item(1, 'Пятёрочка'),
		item(2, 'Магнит'),
		item(3, 'Ашан'),
		item(4, 'Яндекс Такси'),
		item(5, 'Работодатель'),
		item(6, 'Арендодатель'),
		item(7, 'Мосэнерго'),
	];
	const currencies = [item(1, 'Российский рубль'), item(2, 'Доллар США'), item(3, 'Евро')];
	const flags = FLAG_ROWS.map((f) => item(f.id, f.name));

	Object.assign(s, {
		dbTitle: 'decart_2027.db',
		accounts,
		categories,
		destinations,
		addresses,
		currencies,
		flags,
		flagItems: FLAG_ROWS,
		parents: [item(0, '— нет —'), ...accounts],
		templates: [item(1, 'Все операции'), item(2, 'Текущий месяц'), item(3, 'По категориям')],
		tabs: [
			tab(1, 'Расходы', true, true, 0, { marked: false }),
			tab(2, 'Продукты', false, true, 1),
			tab(3, 'Транспорт', false, true, 2),
			tab(4, 'Доходы', false, true, 0),
			tab(5, 'Итоги месяца', false, true, 1, { marked: true }),
		],
		activeBookmarkGroup: 0,
		ops,
		status: {
			currency: '₽',
			balance: money(balance),
			opCount: `${ops.length} операций`,
			filter: 'Фильтр не задан',
		},
		sortArrows: ['▼', '', '', '', '', '', '', '', '', '', '', '', '', ''],
		viewTabsTop: true,
		viewTabIcons: true,
		viewToolbar: true,
		viewInfo: true,
		viewTooltips: true,
		viewBigButtons: false,
		viewBwButtons: false,
		viewStripes: true,
		tableColDate: true,
		tableColCategory: true,
		tableColContents: true,
		tableColAddress: true,
		tableColDestination: true,
		tableColExpense: true,
		tableColIncome: true,
		tableColBalance: false,
		tableColRemainPct: false,
		tableColCurrency: true,
		tableColRub: true,
		tableColFlags: true,
		tableColNotes: true,
		tableColAccount: true,
		opIdxAccount: 0,
		opIdxCategory: 2,
		opIdxDestination: 0,
		opIdxAddress: 0,
		opIdxCurrency: 0,
		opIdxPeriod: 0,
		opTransferMode: false,
		opIdxToAccount: 0,
		accIdxCurrency: 0,
		accIdxParent: 0,
		curSelected: 0,
		curName: 'Российский рубль',
		curIso: 643,
		curDigits: 2,
		curNational: true,
		rates: [
			{ id: 1, date: '01.12.2026', national: '91,20', foreign: '1' },
			{ id: 2, date: '01.12.2026', national: '99,40', foreign: '1' },
		],
		filterIdxAccount: 0,
		filterIdxCategory: 0,
		filterIdxDestination: 0,
		filterIdxAddress: 0,
		filterIdxFlag: 0,
		filterIdxDirection: 0,
		bookmarkSelectedIdx: 0,
		reportIdxType: 0,
		reportIdxPeriod: 1,
		reportIdxCurrency: 0,
		reportIdxAccount: 0,
		reportIdxCategory: 0,
		reportIdxDestination: 0,
		reportIdxAddress: 0,
		reportIdxFlag: 0,
		reportIdxTemplate: 0,
		reportFilterType: 0,
		reportFilterItems: [...accounts],
		reportFilterChecked: accounts.map(() => true),
		opFlagsChecked: FLAG_ROWS.map(() => false),
		opTableFlagsChecked: FLAG_ROWS.map(() => false),
		opSelectedRow: -1,
		opEditRow: -1,
		opEditCol: -1,
		tcalcExpr: '',
		calcExpr: '',
		tcalVisible: false,
		filterCategoryIds: [],
		refKind: 'category',
		refList: [],
		refParents: [],
		refSelectedIdx: 0,
		refIdxParent: 0,
		settingsTab: 0,
		settingsOnlyTab: -1,
		settingsVisible: false,
		generalSettingsVisible: false,
		generalSettingsTab: 0,
		settingsRates: true,
	});

	// Настройки: списки и черновики.
	s.settingsBookmarks = [item(1, 'Расходы'), item(2, 'Продукты'), item(3, 'Транспорт'), item(4, 'Доходы'), item(5, 'Итоги месяца')];
	s.settingsBookmarkSelect = 0;
	s.settingsBookmarkDraft = { id: 1, name: 'Расходы', visible: true, sortMode: 0, applyFilter: false, cols: '11111110111110', btype: 0 };
	s.settingsBookmarkCols = [
		'Дата', 'Категория', 'Содержание', 'Адресат', 'Назначение', 'Расход', 'Приход',
		'Баланс', 'Метки', 'Примечание', 'Счет/Карта', 'Валюта', 'Рубли', 'Остаток%',
	];
	s.settingsBookmarkColChecked = [
		true, true, true, true, true, true, true, false, true, true, true, true, true, false,
	];

	s.settingsSections = [item(1, 'Личные финансы'), item(2, 'Работа'), item(3, 'Семья')];
	s.settingsSectionSelect = 0;
	s.settingsSectionDraft = { id: 1, name: 'Личные финансы' };

	s.settingsAccs = [...accounts];
	s.settingsAccSelect = 0;
	s.settingsAccDraft = {
		id: 1, name: 'Расходы', openDate: '01.01.2026', openSum: '0,00', currencyId: 1,
		isCard: false, belongsTo: '', notes: 'Основной счёт для текущих расходов', number: '',
		bik: '', korr: '', bank: '', accrue: false, rate: '', ratePeriod: 0, accrueNum: '',
		accruePeriod: 0, accrueFrom: '', accrueTo: '',
	};
	s.settingsAccIdxCurrency = 0;
	s.settingsAccIdxOwner = 0;

	s.settingsCats = [...categories];
	s.settingsCatSelect = 0;
	s.settingsCatDraft = { id: 1, name: 'Зарплата', sublevel: false, belongsTo: '', notes: '', direction: 1 };

	s.settingsDests = [...destinations];
	s.settingsDestSelect = 0;
	s.settingsDestDraft = { id: 1, name: 'Семья', sublevel: false, belongsTo: '', notes: '' };

	s.settingsAddrs = [...addresses];
	s.settingsAddrSelect = 0;
	s.settingsAddrDraft = {
		id: 1, name: 'Пятёрочка', sublevel: false, belongsTo: '', notes: '', fullName: 'АО «Пятёрочка»',
		number: '', inn: '7723514247', korr: '', bik: '', bank: '', okonh: '', okpo: '',
		legalAddress: 'Москва', phone: '', fax: '',
	};

	s.settingsCurList = [...currencies];
	s.settingsCurSelect = 0;
	s.settingsCurDraft = {
		id: 1, name: 'Российский рубль', iso: '643', digits: '2', isNational: true,
		disabled: false, denominate: false, symbol: '₽', notes: '',
	};
	s.settingsCurRates = [
		{ id: 1, date: '01.10.2026', nominal: '1', rub: '91,20' },
		{ id: 2, date: '01.11.2026', nominal: '1', rub: '92,10' },
		{ id: 3, date: '01.12.2026', nominal: '1', rub: '91,20' },
	];
	s.settingsCurRateSelect = 0;
	s.settingsCurStatus = 'Курсы ЦБ РФ загружены (демо).';

	s.settingsFlags = [...flags];
	s.settingsFlagSelect = 0;
	s.settingsFlagDraft = { id: 1, name: FLAG_ROWS[0].name, icon: FLAG_ROWS[0].icon, color: FLAG_ROWS[0].color, notes: '' };

	s.generalSettingsVisible = false;
	s.genShowStart = true;
	s.genStartKind = 0;
	s.genStriped = true;
	s.genColorA = 1;
	s.genColorB = 2;
	s.genSortWithinDay = false;
	s.genSortAsc = false;
	s.genThousandSep = true;
	s.genUseDebts = true;
	s.genBackupData = true;
	s.genAutosaveData = false;
	s.genAutosaveIdx = 1;
	s.genLangIdx = 0;
	s.genPwdEnabled = false;
	s.genConfirmDelOp = true;
	s.genConfirmDelList = true;
	s.genConfirmAddBookmark = true;
	s.genConfirmExit = true;
	s.genConfirmSaveExit = false;
	s.genMsgPeriodic = true;
	s.genMsgAccrual = true;
	s.genMsgDebtDue = true;
	s.genMsgMarkAccrual = false;
	s.genMsgMarkIdx = 0;

	s.filterSettings = {
		period: 0, from: '01.07.2026', to: '30.11.2026', direction: 0, currencyId: 1,
		currencyIdx: 0, sumEnabled: false, sumFrom: '', sumTo: '', listType: 0,
		includeAccounts: true, includeCategories: true, includeDestinations: true,
		includeAddresses: true, includeFlags: true, excludeAll: false, addNewAccounts: false, sel: '',
	};
	s.filterTemplates = [item(1, 'Все операции'), item(2, 'Лето 2026'), item(3, 'Расходы семьи')];
	s.filterTemplateIdx = 0;
	s.filterCurrencies = [...currencies];
	s.filterCurrencyIdx = 0;
	s.filterPeriodIdx = 0;
	s.filterList = [...accounts];
	s.filterChecked = accounts.map(() => true);
	s.filterSettingsVisible = false;

	s.reportDraft = {
		reportType: 0, period: 1, from: '01.11.2026', to: '30.11.2026', currencyId: 0,
		includeUnconfirmed: false, accountId: 0, categoryId: 0, destinationId: 0,
		addressId: 0, flagId: 0, direction: 0, sumFrom: '', sumTo: '', accounts: '',
		categories: '', destinations: '', addresses: '', flags: '', addNewAccounts: false,
		layoutSplit: 0, layoutInterval: 2, layoutCount: 2, layoutStep: '', chartDim: 0, chartPeriod: 0,
	};
	s.declarationDraft = {
		period: '2026', adjust: 0, taxCode: '7700', oktmo: '45908000', kbk: '18210102010011000110',
		category: '1', status: '1', lastname: 'Иванов', firstname: 'Иван', middlename: 'Иванович',
		inn: '770912345678', birthDate: '15.05.1985', docCode: '21', docSeries: '4510',
		docNumber: '123456', docDate: '20.05.2010', country: '643', phone: '+7 999 123-45-67',
		incomeSum: '184000', nonTaxable: '0', deduction: '0', taxRefund: false, returnBik: '',
		returnAccount: '',
	};
	s.declarationSourcesText =
		'АО «Работодатель»;7701234567;2000;184000;23920;\nООО «Дивиденды»;7709876543;1010;12000;1560;';

	s.groupItems = [item(1, 'Семья'), item(2, 'Работа'), item(3, 'Отпуск')];
	s.groupName = '';
	s.groupTabTitle = '';
	s.groupTabIdx = -1;

	s.tipsVisible = false;
	s.tipsText = 'Совет дня: двойной щелчок по строке открывает операцию, а клавиша «+» на клавиатуре добавляет новую.';
	s.tipsIndex = 0;
	s.tipsTotal = 7;

	const data: MockData = { state: s, detailChildren: new Map(), opValue: values, rateSeq: 3 };

	// Одна детализированная операция: «Ремонт» с тремя дочерними строками.
	const headId = nextId();
	const parent = ops.find((o) => o.contents === 'Коммунальные услуги');
	if (parent) {
		parent.detailRole = 1;
		parent.groupId = headId;
		parent.childCount = 3;
		parent.isExpanded = false;
		parent.contents = 'Ремонт и коммунальные услуги';
		const children: OperationRow[] = [
			{ date: parent.date, contents: 'Электричество', amount: '1 850,00', expense: '1 850,00', category: 'Жильё', flagsList: [] },
			{ date: parent.date, contents: 'Вода', amount: '1 230,00', expense: '1 230,00', category: 'Жильё', flagsList: [] },
			{ date: parent.date, contents: 'Отопление', amount: '1 900,00', expense: '1 900,00', category: 'Жильё', flagsList: [] },
		].map((c, i) => ({
			id: headId * 100 + i,
			date: c.date,
			contents: c.contents,
			notes: '',
			amount: c.amount,
			expense: c.expense,
			income: '',
			balance: '',
			remain: '',
			remainPct: '',
			category: c.category,
			destination: parent.destination,
			address: parent.address,
			account: parent.account,
			flags: '',
			flagsList: [],
			currency: '₽',
			rub: c.amount,
			isSelected: false,
			isChecked: false,
			isIncome: false,
			isUnconfirmed: false,
			isExpanded: false,
			detailRole: 2,
			groupId: headId,
			childCount: 0,
			isPeriodic: false,
			isAuto: false,
		}));
		data.detailChildren.set(headId, children);
	}

	return data;
}

export const mock: MockData = fullState();

/** Пересчитывает балансы и строку состояния после изменений. */
export function recompute() {
	const s = mock.state;
	let running = 50000;
	const accountsBalance = new Map<string, number>();
	for (const row of s.ops) {
		if (row.detailRole === 2) continue;
		const value = mock.opValue.get(row.id) ?? 0;
		running += value;
		row.balance = row.detailRole === 1 ? '' : money(running);
		row.amount = money(Math.abs(value));
		row.expense = value < 0 ? money(Math.abs(value)) : '';
		row.income = value > 0 ? money(value) : '';
		row.isIncome = value > 0;
		row.rub = money(value);
		accountsBalance.set(row.account, (accountsBalance.get(row.account) ?? 0) + value);
	}
	s.status = {
		...s.status,
		balance: money(running),
		opCount: `${s.ops.filter((o) => o.detailRole !== 2).length} операций`,
	};
}

/** Красивая дата «сегодня». */
export function today(): string {
	return formatDate(new Date());
}

/** Первое число текущего месяца. */
export function monthStart(): string {
	const d = new Date();
	return formatDate(new Date(d.getFullYear(), d.getMonth(), 1));
}
