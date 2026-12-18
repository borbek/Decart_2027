// Окно «Настройка»: справочники, валюты, метки и общие параметры.

import type { ComboItem, Patches } from '../generated/types';
import { money } from '../format';
import { msg } from './util';
import { mock, nextId } from './state';

export function openSettings(tab = 0): Patches {
	const s = mock.state;
	s.settingsVisible = true;
	s.settingsTab = tab;
	refreshSettings();
	return { settingsVisible: true, settingsTab: tab, ...settingsListsPatch() };
}

function settingsListsPatch(): Patches {
	const s = mock.state;
	return {
		settingsBookmarks: [...s.settingsBookmarks],
		settingsSections: [...s.settingsSections],
		settingsAccs: [...s.settingsAccs],
		settingsCats: [...s.settingsCats],
		settingsDests: [...s.settingsDests],
		settingsAddrs: [...s.settingsAddrs],
		settingsCurList: [...s.settingsCurList],
		settingsFlags: [...s.settingsFlags],
		settingsBookmarkDraft: s.settingsBookmarkDraft,
		settingsSectionDraft: s.settingsSectionDraft,
		settingsAccDraft: s.settingsAccDraft,
		settingsCatDraft: s.settingsCatDraft,
		settingsDestDraft: s.settingsDestDraft,
		settingsAddrDraft: s.settingsAddrDraft,
		settingsCurDraft: s.settingsCurDraft,
		settingsFlagDraft: s.settingsFlagDraft,
		settingsBookmarkCols: [...s.settingsBookmarkCols],
		settingsBookmarkColChecked: [...s.settingsBookmarkColChecked],
		settingsCurRates: [...s.settingsCurRates],
	};
}

/** Синхронизирует списки настроек с основными справочниками. */
export function refreshSettings() {
	const s = mock.state;
	s.settingsAccs = [...s.accounts];
	s.settingsCats = [...s.categories];
	s.settingsDests = [...s.destinations];
	s.settingsAddrs = [...s.addresses];
	s.settingsCurList = [...s.currencies];
	s.settingsFlags = [...s.flags];
}

export function settingsTabSelected(idx: number): Patches {
	mock.state.settingsTab = idx;
	refreshSettings();
	return { settingsTab: idx, ...settingsListsPatch() };
}

export function settingsClose(save: boolean): Patches {
	const s = mock.state;
	if (save) refreshSettings();
	s.settingsVisible = false;
	return { settingsVisible: false, ...settingsListsPatch() };
}

export function settingsHelp(): Patches {
	return msg(
		'Настройка',
		'Справочники задают счета, категории, адресаты, назначения, валюты и метки. Изменения вступают в силу после нажатия «Да».',
	);
}

export function ratesToggled(v: boolean): Patches {
	mock.state.settingsRates = v;
	return { settingsRates: v };
}

/* ---------- Закладки ---------- */

const bookmarkDraft = (c: ComboItem) => ({
	id: c.id,
	name: c.text,
	visible: true,
	sortMode: 0,
	applyFilter: false,
	cols: '11111110111110',
	btype: 0,
});

export function bookmarkSelected(i: number): Patches {
	const s = mock.state;
	const c = s.settingsBookmarks[i];
	if (!c) return {};
	s.settingsBookmarkSelect = i;
	s.settingsBookmarkDraft = bookmarkDraft(c);
	return { settingsBookmarkSelect: i, settingsBookmarkDraft: s.settingsBookmarkDraft };
}

export function bookmarkAdd(): Patches {
	const s = mock.state;
	s.settingsBookmarkAdding = true;
	s.settingsBookmarkDraft = { ...s.settingsBookmarkDraft, id: 0, name: 'Новая закладка' };
	return { settingsBookmarkAdding: true, settingsBookmarkDraft: s.settingsBookmarkDraft };
}

export function bookmarkSave(): Patches {
	const s = mock.state;
	const d = s.settingsBookmarkDraft;
	const name = d.name.trim() || 'Новая закладка';
	if (!d.id) {
		const id = nextId();
		s.settingsBookmarks.push({ id, text: name });
		s.settingsBookmarkSelect = s.settingsBookmarks.length - 1;
		s.settingsBookmarkDraft = { ...d, id };
	} else {
		const item = s.settingsBookmarks.find((c) => c.id === d.id);
		if (item) item.text = name;
	}
	s.settingsBookmarkAdding = false;
	return {
		settingsBookmarks: [...s.settingsBookmarks],
		settingsBookmarkDraft: s.settingsBookmarkDraft,
		settingsBookmarkAdding: false,
		settingsBookmarkSelect: s.settingsBookmarkSelect,
	};
}

export function bookmarkDelete(): Patches {
	const s = mock.state;
	const i = s.settingsBookmarkSelect;
	if (i < 0 || i >= s.settingsBookmarks.length) return msg('Закладки', 'Выберите закладку для удаления.');
	if (s.settingsBookmarks.length <= 1) return msg('Закладки', 'Нельзя удалить единственную закладку.');
	s.settingsBookmarks.splice(i, 1);
	s.settingsBookmarkSelect = Math.max(0, i - 1);
	const c = s.settingsBookmarks[s.settingsBookmarkSelect];
	if (c) s.settingsBookmarkDraft = bookmarkDraft(c);
	return {
		settingsBookmarks: [...s.settingsBookmarks],
		settingsBookmarkSelect: s.settingsBookmarkSelect,
		settingsBookmarkDraft: s.settingsBookmarkDraft,
	};
}

export function bookmarkCancel(): Patches {
	mock.state.settingsBookmarkAdding = false;
	return { settingsBookmarkAdding: false };
}

export function bookmarkColToggled(i: number, c: boolean): Patches {
	const s = mock.state;
	s.settingsBookmarkColChecked[i] = c;
	return { settingsBookmarkColChecked: [...s.settingsBookmarkColChecked] };
}

/* ---------- Разделы ---------- */

export function sectionSelected(i: number): Patches {
	const s = mock.state;
	const c = s.settingsSections[i];
	if (!c) return {};
	s.settingsSectionSelect = i;
	s.settingsSectionDraft = { id: c.id, name: c.text };
	return { settingsSectionSelect: i, settingsSectionDraft: s.settingsSectionDraft };
}

export function sectionAdd(): Patches {
	const s = mock.state;
	s.settingsSectionAdding = true;
	s.settingsSectionDraft = { id: 0, name: 'Новый раздел' };
	return { settingsSectionAdding: true, settingsSectionDraft: s.settingsSectionDraft };
}

export function sectionSave(): Patches {
	const s = mock.state;
	const d = s.settingsSectionDraft;
	const name = d.name.trim() || 'Новый раздел';
	if (!d.id) {
		const id = nextId();
		s.settingsSections.push({ id, text: name });
		s.settingsSectionSelect = s.settingsSections.length - 1;
		s.settingsSectionDraft = { id, name };
	} else {
		const item = s.settingsSections.find((c) => c.id === d.id);
		if (item) item.text = name;
	}
	s.settingsSectionAdding = false;
	return {
		settingsSections: [...s.settingsSections],
		settingsSectionDraft: s.settingsSectionDraft,
		settingsSectionAdding: false,
		settingsSectionSelect: s.settingsSectionSelect,
	};
}

export function sectionDelete(): Patches {
	const s = mock.state;
	const i = s.settingsSectionSelect;
	if (i < 0 || i >= s.settingsSections.length) return msg('Разделы', 'Выберите раздел для удаления.');
	s.settingsSections.splice(i, 1);
	s.settingsSectionSelect = Math.max(0, i - 1);
	return { settingsSections: [...s.settingsSections], settingsSectionSelect: s.settingsSectionSelect };
}

export function sectionCancel(): Patches {
	mock.state.settingsSectionAdding = false;
	return { settingsSectionAdding: false };
}

/* ---------- Счета ---------- */

export function accSelected(i: number): Patches {
	const s = mock.state;
	const c = s.settingsAccs[i];
	if (!c) return {};
	s.settingsAccSelect = i;
	s.settingsAccDraft = {
		...s.settingsAccDraft,
		id: c.id,
		name: c.text,
		openDate: '01.01.2026',
		openSum: '0,00',
		currencyId: s.currencies[0]?.id ?? 0,
	};
	return { settingsAccSelect: i, settingsAccDraft: s.settingsAccDraft, settingsAccIdxCurrency: 0, settingsAccIdxOwner: 0 };
}

export function accAdd(): Patches {
	const s = mock.state;
	s.settingsAccAdding = true;
	s.settingsAccDraft = {
		...s.settingsAccDraft,
		id: 0,
		name: 'Новый счёт',
		openDate: '01.01.2026',
		openSum: '0,00',
		notes: '',
	};
	return { settingsAccAdding: true, settingsAccDraft: s.settingsAccDraft };
}

export function accSave(): Patches {
	const s = mock.state;
	const d = s.settingsAccDraft;
	const name = d.name.trim() || 'Новый счёт';
	if (!d.id) {
		const id = nextId();
		s.accounts.push({ id, text: name });
		s.parents.push({ id, text: name });
		s.settingsAccs = [...s.accounts];
		s.settingsAccDraft = { ...d, id };
		s.settingsAccSelect = s.settingsAccs.length - 1;
	} else {
		const item = s.accounts.find((c) => c.id === d.id);
		if (item) item.text = name;
		s.settingsAccs = [...s.accounts];
	}
	s.settingsAccAdding = false;
	return {
		accounts: [...s.accounts],
		parents: [...s.parents],
		settingsAccs: [...s.settingsAccs],
		settingsAccDraft: s.settingsAccDraft,
		settingsAccAdding: false,
		settingsAccSelect: s.settingsAccSelect,
	};
}

export function accDelete(): Patches {
	const s = mock.state;
	const i = s.settingsAccSelect;
	const c = s.settingsAccs[i];
	if (!c) return msg('Счета', 'Выберите счёт для удаления.');
	const used = s.ops.some((o) => o.account === c.text);
	if (used) return msg('Счета', 'По счёту есть операции. Удаление запрещено.');
	s.accounts = s.accounts.filter((a) => a.id !== c.id);
	s.parents = s.parents.filter((a) => a.id !== c.id);
	s.settingsAccs = [...s.accounts];
	s.settingsAccSelect = Math.max(0, i - 1);
	return { accounts: [...s.accounts], parents: [...s.parents], settingsAccs: [...s.settingsAccs], settingsAccSelect: s.settingsAccSelect };
}

export function accCancel(): Patches {
	mock.state.settingsAccAdding = false;
	return { settingsAccAdding: false };
}

/* ---------- Категории ---------- */

export function catSelected(i: number): Patches {
	const s = mock.state;
	const c = s.settingsCats[i];
	if (!c) return {};
	s.settingsCatSelect = i;
	s.settingsCatDraft = {
		...s.settingsCatDraft,
		id: c.id,
		name: c.text,
		belongsTo: '',
		notes: '',
		direction: 1,
	};
	return { settingsCatSelect: i, settingsCatDraft: s.settingsCatDraft };
}

export function catAdd(): Patches {
	const s = mock.state;
	s.settingsCatAdding = true;
	s.settingsCatDraft = { ...s.settingsCatDraft, id: 0, name: 'Новая категория', direction: 0 };
	return { settingsCatAdding: true, settingsCatDraft: s.settingsCatDraft };
}

export function catSave(): Patches {
	const s = mock.state;
	const d = s.settingsCatDraft;
	const name = d.name.trim() || 'Новая категория';
	if (!d.id) {
		const id = nextId();
		s.categories.push({ id, text: name });
		s.settingsCats = [...s.categories];
		s.settingsCatDraft = { ...d, id };
		s.settingsCatSelect = s.settingsCats.length - 1;
	} else {
		const item = s.categories.find((c) => c.id === d.id);
		if (item) item.text = name;
		s.settingsCats = [...s.categories];
	}
	s.settingsCatAdding = false;
	return {
		categories: [...s.categories],
		settingsCats: [...s.settingsCats],
		settingsCatDraft: s.settingsCatDraft,
		settingsCatAdding: false,
		settingsCatSelect: s.settingsCatSelect,
	};
}

export function catDelete(): Patches {
	const s = mock.state;
	const i = s.settingsCatSelect;
	const c = s.settingsCats[i];
	if (!c) return msg('Категории', 'Выберите категорию для удаления.');
	const used = s.ops.some((o) => o.category === c.text);
	if (used) return msg('Категории', 'По категории есть операции. Удаление запрещено.');
	s.categories = s.categories.filter((x) => x.id !== c.id);
	s.settingsCats = [...s.categories];
	s.settingsCatSelect = Math.max(0, i - 1);
	return { categories: [...s.categories], settingsCats: [...s.settingsCats], settingsCatSelect: s.settingsCatSelect };
}

export function catCancel(): Patches {
	mock.state.settingsCatAdding = false;
	return { settingsCatAdding: false };
}

export function catDirection(d: number): Patches {
	mock.state.settingsCatDraft = { ...mock.state.settingsCatDraft, direction: d };
	return { settingsCatDraft: mock.state.settingsCatDraft };
}

/* ---------- Назначения ---------- */

export function destSelected(i: number): Patches {
	const s = mock.state;
	const c = s.settingsDests[i];
	if (!c) return {};
	s.settingsDestSelect = i;
	s.settingsDestDraft = { ...s.settingsDestDraft, id: c.id, name: c.text, belongsTo: '', notes: '' };
	return { settingsDestSelect: i, settingsDestDraft: s.settingsDestDraft };
}

export function destAdd(): Patches {
	const s = mock.state;
	s.settingsDestAdding = true;
	s.settingsDestDraft = { ...s.settingsDestDraft, id: 0, name: 'Новое назначение' };
	return { settingsDestAdding: true, settingsDestDraft: s.settingsDestDraft };
}

export function destSave(): Patches {
	const s = mock.state;
	const d = s.settingsDestDraft;
	const name = d.name.trim() || 'Новое назначение';
	if (!d.id) {
		const id = nextId();
		s.destinations.push({ id, text: name });
		s.settingsDests = [...s.destinations];
		s.settingsDestDraft = { ...d, id };
		s.settingsDestSelect = s.settingsDests.length - 1;
	} else {
		const item = s.destinations.find((c) => c.id === d.id);
		if (item) item.text = name;
		s.settingsDests = [...s.destinations];
	}
	s.settingsDestAdding = false;
	return {
		destinations: [...s.destinations],
		settingsDests: [...s.settingsDests],
		settingsDestDraft: s.settingsDestDraft,
		settingsDestAdding: false,
		settingsDestSelect: s.settingsDestSelect,
	};
}

export function destDelete(): Patches {
	const s = mock.state;
	const i = s.settingsDestSelect;
	const c = s.settingsDests[i];
	if (!c) return msg('Назначения', 'Выберите назначение для удаления.');
	s.destinations = s.destinations.filter((x) => x.id !== c.id);
	s.settingsDests = [...s.destinations];
	s.settingsDestSelect = Math.max(0, i - 1);
	return { destinations: [...s.destinations], settingsDests: [...s.settingsDests], settingsDestSelect: s.settingsDestSelect };
}

export function destCancel(): Patches {
	mock.state.settingsDestAdding = false;
	return { settingsDestAdding: false };
}

/* ---------- Адресаты ---------- */

export function addrSelected(i: number): Patches {
	const s = mock.state;
	const c = s.settingsAddrs[i];
	if (!c) return {};
	s.settingsAddrSelect = i;
	s.settingsAddrDraft = { ...s.settingsAddrDraft, id: c.id, name: c.text };
	return { settingsAddrSelect: i, settingsAddrDraft: s.settingsAddrDraft };
}

export function addrAdd(): Patches {
	const s = mock.state;
	s.settingsAddrAdding = true;
	s.settingsAddrDraft = { ...s.settingsAddrDraft, id: 0, name: 'Новый адресат' };
	return { settingsAddrAdding: true, settingsAddrDraft: s.settingsAddrDraft };
}

export function addrSave(): Patches {
	const s = mock.state;
	const d = s.settingsAddrDraft;
	const name = d.name.trim() || 'Новый адресат';
	if (!d.id) {
		const id = nextId();
		s.addresses.push({ id, text: name });
		s.settingsAddrs = [...s.addresses];
		s.settingsAddrDraft = { ...d, id };
		s.settingsAddrSelect = s.settingsAddrs.length - 1;
	} else {
		const item = s.addresses.find((c) => c.id === d.id);
		if (item) item.text = name;
		s.settingsAddrs = [...s.addresses];
	}
	s.settingsAddrAdding = false;
	return {
		addresses: [...s.addresses],
		settingsAddrs: [...s.settingsAddrs],
		settingsAddrDraft: s.settingsAddrDraft,
		settingsAddrAdding: false,
		settingsAddrSelect: s.settingsAddrSelect,
	};
}

export function addrDelete(): Patches {
	const s = mock.state;
	const i = s.settingsAddrSelect;
	const c = s.settingsAddrs[i];
	if (!c) return msg('Адресаты', 'Выберите адресата для удаления.');
	s.addresses = s.addresses.filter((x) => x.id !== c.id);
	s.settingsAddrs = [...s.addresses];
	s.settingsAddrSelect = Math.max(0, i - 1);
	return { addresses: [...s.addresses], settingsAddrs: [...s.settingsAddrs], settingsAddrSelect: s.settingsAddrSelect };
}

export function addrCancel(): Patches {
	mock.state.settingsAddrAdding = false;
	return { settingsAddrAdding: false };
}

/* ---------- Валюты ---------- */

export function curSelected(i: number): Patches {
	const s = mock.state;
	const c = s.settingsCurList[i];
	if (!c) return {};
	s.settingsCurSelect = i;
	s.settingsCurDraft = {
		...s.settingsCurDraft,
		id: c.id,
		name: c.text,
		iso: c.id === 1 ? '643' : c.id === 2 ? '840' : '978',
		symbol: c.id === 1 ? '₽' : c.id === 2 ? '$' : '€',
	};
	return { settingsCurSelect: i, settingsCurDraft: s.settingsCurDraft };
}

export function curAdd(): Patches {
	const s = mock.state;
	s.settingsCurAdding = true;
	s.settingsCurDraft = { ...s.settingsCurDraft, id: 0, name: 'Новая валюта', iso: '', symbol: '', digits: '2' };
	return { settingsCurAdding: true, settingsCurDraft: s.settingsCurDraft };
}

export function curSave(): Patches {
	const s = mock.state;
	const d = s.settingsCurDraft;
	const name = d.name.trim() || 'Новая валюта';
	if (!d.id) {
		const id = nextId();
		s.currencies.push({ id, text: name });
		s.settingsCurList = [...s.currencies];
		s.settingsCurDraft = { ...d, id };
		s.settingsCurSelect = s.settingsCurList.length - 1;
	} else {
		const item = s.currencies.find((c) => c.id === d.id);
		if (item) item.text = name;
		s.settingsCurList = [...s.currencies];
	}
	s.settingsCurAdding = false;
	return {
		currencies: [...s.currencies],
		settingsCurList: [...s.settingsCurList],
		settingsCurDraft: s.settingsCurDraft,
		settingsCurAdding: false,
		settingsCurSelect: s.settingsCurSelect,
	};
}

export function curDelete(): Patches {
	const s = mock.state;
	const i = s.settingsCurSelect;
	const c = s.settingsCurList[i];
	if (!c) return msg('Валюты', 'Выберите валюту для удаления.');
	if (s.settingsCurList.length <= 1) return msg('Валюты', 'Нельзя удалить единственную валюту.');
	s.currencies = s.currencies.filter((x) => x.id !== c.id);
	s.settingsCurList = [...s.currencies];
	s.settingsCurSelect = Math.max(0, i - 1);
	return { currencies: [...s.currencies], settingsCurList: [...s.settingsCurList], settingsCurSelect: s.settingsCurSelect };
}

export function curCancel(): Patches {
	mock.state.settingsCurAdding = false;
	return { settingsCurAdding: false };
}

export function curRateAdd(): Patches {
	const s = mock.state;
	s.settingsCurRates.push({ id: nextId(), date: new Date().toLocaleDateString('ru-RU'), nominal: '1', rub: '' });
	return { settingsCurRates: [...s.settingsCurRates] };
}

export function curRateDelete(): Patches {
	const s = mock.state;
	const i = s.settingsCurRateSelect;
	if (i < 0 || i >= s.settingsCurRates.length) return msg('Курсы', 'Выберите строку курса для удаления.');
	s.settingsCurRates.splice(i, 1);
	s.settingsCurRateSelect = Math.max(0, i - 1);
	return { settingsCurRates: [...s.settingsCurRates], settingsCurRateSelect: s.settingsCurRateSelect };
}

export function curRateCell(row: number, col: number, val: string): Patches {
	const s = mock.state;
	const r = s.settingsCurRates[row];
	if (!r) return {};
	if (col === 0) r.date = val;
	if (col === 1) r.nominal = val;
	if (col === 2) r.rub = val;
	return { settingsCurRates: [...s.settingsCurRates] };
}

export function curRateLoad(): Patches {
	const s = mock.state;
	s.settingsCurStatus = 'Курсы ЦБ РФ загружены (демо).';
	return msg('Загрузка курсов', 'Демонстрационный режим: курсы валют уже заполнены.');
}

export function curRateSelected(i: number): Patches {
	mock.state.settingsCurRateSelect = i;
	return { settingsCurRateSelect: i };
}

/* ---------- Метки ---------- */

export function flagSelected(i: number): Patches {
	const s = mock.state;
	const c = s.settingsFlags[i];
	if (!c) return {};
	const f = s.flagItems.find((x) => x.id === c.id);
	s.settingsFlagSelect = i;
	s.settingsFlagDraft = { ...s.settingsFlagDraft, id: c.id, name: c.text, icon: f?.icon ?? 0, color: f?.color ?? 0 };
	return { settingsFlagSelect: i, settingsFlagDraft: s.settingsFlagDraft };
}

export function flagAdd(): Patches {
	const s = mock.state;
	s.settingsFlagAdding = true;
	s.settingsFlagDraft = { ...s.settingsFlagDraft, id: 0, name: 'Новая метка', icon: 0, color: 0, notes: '' };
	return { settingsFlagAdding: true, settingsFlagDraft: s.settingsFlagDraft };
}

export function flagSave(): Patches {
	const s = mock.state;
	const d = s.settingsFlagDraft;
	const name = d.name.trim() || 'Новая метка';
	if (!d.id) {
		const id = nextId();
		s.flagItems.push({ id, name, icon: d.icon, color: d.color });
		s.flags.push({ id, text: name });
		s.settingsFlags = [...s.flags];
		s.settingsFlagDraft = { ...d, id };
		s.settingsFlagSelect = s.settingsFlags.length - 1;
	} else {
		const item = s.flags.find((c) => c.id === d.id);
		if (item) item.text = name;
		const fi = s.flagItems.find((f) => f.id === d.id);
		if (fi) {
			fi.name = name;
			fi.icon = d.icon;
			fi.color = d.color;
		}
		s.settingsFlags = [...s.flags];
	}
	s.settingsFlagAdding = false;
	return {
		flags: [...s.flags],
		flagItems: [...s.flagItems],
		settingsFlags: [...s.settingsFlags],
		settingsFlagDraft: s.settingsFlagDraft,
		settingsFlagAdding: false,
		settingsFlagSelect: s.settingsFlagSelect,
		ops: [...s.ops],
	};
}

export function flagDelete(): Patches {
	const s = mock.state;
	const i = s.settingsFlagSelect;
	const c = s.settingsFlags[i];
	if (!c) return msg('Метки', 'Выберите метку для удаления.');
	s.flags = s.flags.filter((x) => x.id !== c.id);
	s.flagItems = s.flagItems.filter((x) => x.id !== c.id);
	s.settingsFlags = [...s.flags];
	s.settingsFlagSelect = Math.max(0, i - 1);
	return { flags: [...s.flags], flagItems: [...s.flagItems], settingsFlags: [...s.settingsFlags], settingsFlagSelect: s.settingsFlagSelect, ops: [...s.ops] };
}

export function flagCancel(): Patches {
	mock.state.settingsFlagAdding = false;
	return { settingsFlagAdding: false };
}

/* ---------- Общие параметры ---------- */

export function generalTab(idx: number): Patches {
	mock.state.generalSettingsTab = idx;
	return { generalSettingsTab: idx };
}

export function generalClose(accept: boolean): Patches {
	const s = mock.state;
	if (accept) {
		s.viewStripes = s.genStriped;
	}
	s.generalSettingsVisible = false;
	return { generalSettingsVisible: false, viewStripes: s.viewStripes };
}
