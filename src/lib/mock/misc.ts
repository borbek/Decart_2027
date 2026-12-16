// Вкладки, закладки, группы, фильтр, справочники, декларация и советы.

import type { ComboItem, FilterSettings, MenuAction, OperationRow, Patches } from '../generated/types';
import { formatDate, money, parseMoney } from '../format';
import { msg } from './util';
import { mock, nextId } from './state';
import { refreshSettings } from './settings';

/* ---------- Вкладки ---------- */

export function tabSelected(idx: number): Patches {
	const s = mock.state;
	s.tabs.forEach((t, i) => (t.isSelected = i === idx));
	s.activeBookmarkGroup = s.tabs[idx]?.groupId ?? 0;
	return { tabs: [...s.tabs], activeBookmarkGroup: s.activeBookmarkGroup };
}

export function tabClose(idx: number): Patches {
	const s = mock.state;
	if (idx < 0 || idx >= s.tabs.length) return {};
	s.tabs.splice(idx, 1);
	if (!s.tabs.length) s.tabs.push({ id: nextId(), title: 'Новая закладка', subtitle: '', isSelected: true, isBookmark: true, isGroup: false, groupId: 0, visible: true, icon: 0, marked: false });
	if (!s.tabs.some((t) => t.isSelected)) s.tabs[Math.max(0, idx - 1)].isSelected = true;
	return { tabs: [...s.tabs] };
}

export function tabAdd(): Patches {
	const s = mock.state;
	s.tabs.forEach((t) => (t.isSelected = false));
	s.tabs.push({ id: nextId(), title: 'Новая закладка', subtitle: '', isSelected: true, isBookmark: true, isGroup: false, groupId: 0, visible: true, icon: 0, marked: false });
	return { tabs: [...s.tabs] };
}

export function tabCtrlClicked(idx: number): Patches {
	const s = mock.state;
	const t = s.tabs[idx];
	if (t) t.marked = !t.marked;
	return { tabs: [...s.tabs] };
}

export function tabDragDrop(idx: number): Patches {
	const s = mock.state;
	if (idx < 0 || idx >= s.tabs.length) return {};
	const [t] = s.tabs.splice(idx, 1);
	s.tabs.push(t);
	return { tabs: [...s.tabs] };
}

export function tabContext(idx: number, action: string): Patches {
	const s = mock.state;
	const t = s.tabs[idx];
	if (!t) return {};
	switch (action) {
		case 'delete':
			return tabClose(idx);
		case 'add':
			return tabAdd();
		case 'group': {
			s.groupDialogVisible = true;
			s.groupTabIdx = idx;
			s.groupTabTitle = t.title;
			s.groupItems = [
				...new Set(s.tabs.filter((x) => x.isGroup).map((x) => x.title)),
			].map((name, i) => ({ id: i + 1, text: name }));
			return { groupDialogVisible: true, groupTabIdx: idx, groupTabTitle: t.title, groupItems: s.groupItems };
		}
		case 'delete-marked': {
			s.tabs = s.tabs.filter((x) => !x.marked);
			if (!s.tabs.some((x) => x.isSelected) && s.tabs.length) s.tabs[0].isSelected = true;
			return { tabs: [...s.tabs] };
		}
		case 'group-marked': {
			s.groupDialogVisible = true;
			s.groupTabIdx = -1;
			s.groupTabTitle = 'выделенные закладки';
			s.groupItems = s.tabs.filter((x) => x.isGroup).map((x) => ({ id: x.id, text: x.title }));
			return { groupDialogVisible: true, groupTabIdx: -1, groupTabTitle: s.groupTabTitle, groupItems: s.groupItems };
		}
		case 'toggle-debts':
			t.marked = !t.marked;
			return { tabs: [...s.tabs] };
		case 'toggle-visible':
			t.visible = !t.visible;
			return { tabs: [...s.tabs] };
		default:
			return {};
	}
}

export function groupPick(gid: number): Patches {
	const s = mock.state;
	const idx = s.groupTabIdx;
	if (idx >= 0 && s.tabs[idx]) {
		s.tabs[idx].groupId = gid;
	} else if (idx < 0) {
		s.tabs.forEach((t) => {
			if (t.marked) t.groupId = gid;
		});
	}
	s.groupDialogVisible = false;
	return { tabs: [...s.tabs], groupDialogVisible: false };
}

export function groupCreate(): Patches {
	const s = mock.state;
	const name = s.groupName.trim() || 'Новая группа';
	if (!s.groupItems.some((g) => g.text === name)) s.groupItems.push({ id: nextId(), text: name });
	s.groupName = '';
	return { groupItems: [...s.groupItems], groupName: '' };
}

export function groupClose(): Patches {
	mock.state.groupDialogVisible = false;
	return { groupDialogVisible: false };
}

/* ---------- Закладки ---------- */

export function bookmarkDialogSelect(i: number): Patches {
	const s = mock.state;
	const t = s.tabs.filter((x) => x.isBookmark)[i];
	if (!t) return {};
	s.bookmarkSelectedIdx = i;
	s.bookmarkDraft = {
		...s.bookmarkDraft,
		id: t.id,
		name: t.title,
		visible: t.visible,
	};
	s.refList = s.tabs.filter((x) => x.isBookmark).map((x) => ({ id: x.id, name: x.title, parent: '', direction: 0 }));
	return { bookmarkSelectedIdx: i, bookmarkDraft: s.bookmarkDraft, refList: s.refList };
}

export function bookmarkDialogAction(a: string): Patches {
	const s = mock.state;
	if (a === 'add') {
		const t = { id: nextId(), title: 'Новая закладка', subtitle: '', isSelected: false, isBookmark: true, isGroup: false, groupId: 0, visible: true, icon: 0, marked: false };
		s.tabs.push(t);
		s.refList = s.tabs.filter((x) => x.isBookmark).map((x) => ({ id: x.id, name: x.title, parent: '', direction: 0 }));
		s.bookmarkSelectedIdx = s.refList.length - 1;
		s.bookmarkDraft = { ...s.bookmarkDraft, id: t.id, name: t.title, visible: true };
		return { tabs: [...s.tabs], refList: s.refList, bookmarkSelectedIdx: s.bookmarkSelectedIdx, bookmarkDraft: s.bookmarkDraft };
	}
	if (a === 'delete') {
		const t = s.tabs.filter((x) => x.isBookmark)[s.bookmarkSelectedIdx];
		if (!t) return msg('Закладки', 'Выберите закладку для удаления.');
		s.tabs = s.tabs.filter((x) => x.id !== t.id);
		s.refList = s.tabs.filter((x) => x.isBookmark).map((x) => ({ id: x.id, name: x.title, parent: '', direction: 0 }));
		s.bookmarkSelectedIdx = Math.max(0, s.bookmarkSelectedIdx - 1);
		return { tabs: [...s.tabs], refList: s.refList, bookmarkSelectedIdx: s.bookmarkSelectedIdx };
	}
	return {};
}

export function bookmarkDialogSave(): Patches {
	const s = mock.state;
	const d = s.bookmarkDraft;
	const t = s.tabs.find((x) => x.id === d.id);
	if (t) {
		t.title = d.name || t.title;
		t.visible = d.visible;
	}
	s.bookmarkDialogVisible = false;
	return { tabs: [...s.tabs], bookmarkDialogVisible: false };
}

export function bookmarkDialogClose(): Patches {
	mock.state.bookmarkDialogVisible = false;
	return { bookmarkDialogVisible: false };
}

export function bookmarkAddKind(k: number): Patches {
	mock.state.bookmarkAddKind = k;
	return { bookmarkAddKind: k };
}

export function bookmarkAddOk(): Patches {
	const s = mock.state;
	s.bookmarkAddVisible = false;
	if (s.bookmarkAddKind === 1) {
		s.accountDialogVisible = true;
		s.accountDraft = { id: 0, name: '', currencyId: s.currencies[0]?.id ?? 0, openDate: '', openSum: '0,00', parentId: 0 };
		return { bookmarkAddVisible: false, accountDialogVisible: true, accountDraft: s.accountDraft };
	}
	return { bookmarkAddVisible: false, ...tabAdd() };
}

export function bookmarkAddCancel(): Patches {
	mock.state.bookmarkAddVisible = false;
	return { bookmarkAddVisible: false };
}

/* ---------- Фильтр (старый диалог) ---------- */

export function filterSave(): Patches {
	const s = mock.state;
	const d = s.filterDraft;
	const parts: string[] = [];
	if (d.from || d.to) parts.push(`период ${d.from || '…'} — ${d.to || '…'}`);
	if (d.accountId) parts.push(`счёт: ${s.accounts.find((a) => a.id === d.accountId)?.text ?? ''}`);
	if (d.categoryId) parts.push(`категория: ${s.categories.find((a) => a.id === d.categoryId)?.text ?? ''}`);
	if (d.destinationId) parts.push(`назначение: ${s.destinations.find((a) => a.id === d.destinationId)?.text ?? ''}`);
	if (d.addressId) parts.push(`адресат: ${s.addresses.find((a) => a.id === d.addressId)?.text ?? ''}`);
	if (d.flagId) parts.push(`метка: ${s.flags.find((a) => a.id === d.flagId)?.text ?? ''}`);
	if (d.contents) parts.push(`содержит «${d.contents}»`);
	const filter = parts.length ? parts.join('; ') : 'Фильтр не задан';
	s.status = { ...s.status, filter };
	s.filterDialogVisible = false;
	return { status: s.status, filterDialogVisible: false };
}

export function filterReset(): Patches {
	const s = mock.state;
	s.filterDraft = { from: '', to: '', accountId: 0, categoryId: 0, destinationId: 0, addressId: 0, flagId: 0, direction: 0, contents: '' };
	return { filterDraft: s.filterDraft };
}

export function filterCancel(): Patches {
	mock.state.filterDialogVisible = false;
	return { filterDialogVisible: false };
}

export function filterDialogOpen(): Patches {
	const s = mock.state;
	s.filterDialogVisible = true;
	s.filterIdxAccount = 0;
	s.filterIdxCategory = 0;
	s.filterIdxDestination = 0;
	s.filterIdxAddress = 0;
	s.filterIdxFlag = 0;
	return {
		filterDialogVisible: true,
		filterIdxAccount: 0,
		filterIdxCategory: 0,
		filterIdxDestination: 0,
		filterIdxAddress: 0,
		filterIdxFlag: 0,
	};
}

/* ---------- Справочники ---------- */

const REF_KINDS: Record<string, { list: keyof typeof mock.state; label: string }> = {
	category: { list: 'categories', label: 'Категории' },
	destination: { list: 'destinations', label: 'Назначения' },
	address: { list: 'addresses', label: 'Адресаты' },
	flag: { list: 'flags', label: 'Метки' },
};

export function openRef(kind: string): Patches {
	const s = mock.state;
	s.refKind = kind;
	const src = (s[REF_KINDS[kind]?.list ?? 'categories'] as ComboItem[]) ?? [];
	s.refList = src.map((c, i) => ({ id: c.id, name: c.text, parent: '', direction: 0 }));
	s.refSelectedIdx = 0;
	s.refParents = [{ id: 0, text: '— нет —' }, ...src];
	s.refIdxParent = 0;
	if (src[0]) s.refDraft = { id: src[0].id, name: src[0].text, parentId: 0, direction: 0 };
	s.refDialogVisible = true;
	return {
		refKind: kind,
		refList: s.refList,
		refSelectedIdx: 0,
		refParents: s.refParents,
		refIdxParent: 0,
		refDraft: s.refDraft,
		refDialogVisible: true,
	};
}

export function refSelect(i: number): Patches {
	const s = mock.state;
	const r = s.refList[i];
	if (!r) return {};
	s.refSelectedIdx = i;
	s.refDraft = { id: r.id, name: r.name, parentId: 0, direction: r.direction };
	return { refSelectedIdx: i, refDraft: s.refDraft };
}

export function refAction(a: string): Patches {
	const s = mock.state;
	if (a === 'add') {
		s.refDraft = { id: 0, name: 'Новый элемент', parentId: 0, direction: 0 };
		return { refDraft: s.refDraft };
	}
	if (a === 'delete') {
		const r = s.refList[s.refSelectedIdx];
		if (!r) return msg('Справочник', 'Выберите элемент для удаления.');
		s.refList.splice(s.refSelectedIdx, 1);
		s.refSelectedIdx = Math.max(0, s.refSelectedIdx - 1);
		return { refList: [...s.refList], refSelectedIdx: s.refSelectedIdx };
	}
	return {};
}

export function refSave(): Patches {
	const s = mock.state;
	const d = s.refDraft;
	const name = d.name.trim();
	if (!name) return msg('Справочник', 'Укажите название элемента.');
	const listKey = (REF_KINDS[s.refKind]?.list ?? 'categories') as 'categories' | 'destinations' | 'addresses' | 'flags';
	const list = s[listKey];
	if (d.id) {
		const item = list.find((c) => c.id === d.id);
		if (item) item.text = name;
	} else {
		const id = nextId();
		list.push({ id, text: name });
	}
	s.refDialogVisible = false;
	refreshSettings();
	return { [listKey]: [...list], refDialogVisible: false, settingsCats: [...s.settingsCats], settingsDests: [...s.settingsDests], settingsAddrs: [...s.settingsAddrs], settingsFlags: [...s.settingsFlags] } as Patches;
}

export function refCancel(): Patches {
	mock.state.refDialogVisible = false;
	return { refDialogVisible: false };
}

/* ---------- Валюты и курсы ---------- */

export function curDialogSelect(i: number): Patches {
	const s = mock.state;
	const c = s.currencies[i];
	if (!c) return {};
	s.curSelected = i;
	s.curName = c.text;
	s.curIso = i === 0 ? 643 : i === 1 ? 840 : 978;
	s.curDigits = 2;
	s.curNational = i === 0;
	return { curSelected: i, curName: s.curName, curIso: s.curIso, curDigits: s.curDigits, curNational: s.curNational };
}

export function curDialogAction(a: string): Patches {
	const s = mock.state;
	if (a === 'add') {
		s.currencies.push({ id: nextId(), text: s.curName || 'Новая валюта' });
		s.curSelected = s.currencies.length - 1;
		return { currencies: [...s.currencies], curSelected: s.curSelected };
	}
	if (a === 'save') {
		const c = s.currencies[s.curSelected];
		if (c) c.text = s.curName || c.text;
		refreshSettings();
		return { currencies: [...s.currencies], settingsCurList: [...s.settingsCurList] };
	}
	if (a === 'delete') {
		if (s.currencies.length <= 1) return msg('Валюты', 'Нельзя удалить единственную валюту.');
		s.currencies.splice(s.curSelected, 1);
		s.curSelected = Math.max(0, s.curSelected - 1);
		return { currencies: [...s.currencies], curSelected: s.curSelected };
	}
	return {};
}

export function rateAction(a: string): Patches {
	const s = mock.state;
	if (a === 'add') {
		s.rates.push({ id: nextId(), date: formatDate(new Date()), national: '', foreign: '' });
		return { rates: [...s.rates] };
	}
	if (a === 'save') {
		return { rates: [...s.rates] };
	}
	if (a === 'delete') {
		if (s.rates.length) s.rates.pop();
		return { rates: [...s.rates] };
	}
	return {};
}

export function curDialogClose(): Patches {
	mock.state.currencyDialogVisible = false;
	return { currencyDialogVisible: false };
}

/* ---------- Настройка фильтра закладки ---------- */

function periodDates(id: number): { from: string; to: string } {
	const now = new Date();
	const fmt = (d: Date) => formatDate(d);
	const y = now.getFullYear();
	const m = now.getMonth();
	switch (id) {
		case 1: return { from: '', to: '' };
		case 2: return { from: fmt(now), to: fmt(now) };
		case 3: {
			const d = new Date(now);
			d.setDate(d.getDate() - 1);
			return { from: fmt(d), to: fmt(d) };
		}
		case 4: {
			const day = (now.getDay() + 6) % 7;
			const from = new Date(now);
			from.setDate(now.getDate() - day);
			const to = new Date(from);
			to.setDate(from.getDate() + 6);
			return { from: fmt(from), to: fmt(to) };
		}
		case 5: {
			const day = (now.getDay() + 6) % 7;
			const from = new Date(now);
			from.setDate(now.getDate() - day - 7);
			const to = new Date(from);
			to.setDate(from.getDate() + 6);
			return { from: fmt(from), to: fmt(to) };
		}
		case 6: return { from: fmt(new Date(y, m, 1)), to: fmt(new Date(y, m + 1, 0)) };
		case 7: return { from: fmt(new Date(y, m - 1, 1)), to: fmt(new Date(y, m, 0)) };
		case 8: {
			const q = Math.floor(m / 3) * 3;
			return { from: fmt(new Date(y, q, 1)), to: fmt(new Date(y, q + 3, 0)) };
		}
		case 9: {
			const q = Math.floor(m / 3) * 3 - 3;
			return { from: fmt(new Date(y, q, 1)), to: fmt(new Date(y, q + 3, 0)) };
		}
		case 10: return { from: fmt(new Date(y, 0, 1)), to: fmt(new Date(y, 11, 31)) };
		case 11: return { from: fmt(new Date(y - 1, 0, 1)), to: fmt(new Date(y - 1, 11, 31)) };
		case 12: {
			const d = new Date(now);
			d.setDate(d.getDate() + 1);
			return { from: fmt(d), to: fmt(d) };
		}
		case 13: {
			const day = (now.getDay() + 6) % 7;
			const from = new Date(now);
			from.setDate(now.getDate() - day + 7);
			const to = new Date(from);
			to.setDate(from.getDate() + 6);
			return { from: fmt(from), to: fmt(to) };
		}
		case 14: return { from: fmt(new Date(y, m + 1, 1)), to: fmt(new Date(y, m + 2, 0)) };
		case 15: {
			const q = Math.floor(m / 3) * 3 + 3;
			return { from: fmt(new Date(y, q, 1)), to: fmt(new Date(y, q + 3, 0)) };
		}
		case 16: return { from: fmt(new Date(y + 1, 0, 1)), to: fmt(new Date(y + 1, 11, 31)) };
		case 17: return { from: '', to: fmt(now) };
		case 18: return { from: fmt(now), to: '' };
		default: return { from: '', to: '' };
	}
}

export function fsPeriodChanged(id: number): Patches {
	const s = mock.state;
	const { from, to } = periodDates(id);
	s.filterSettings = { ...s.filterSettings, period: id, from, to };
	return { filterSettings: s.filterSettings };
}

export function fsCurrencyChanged(i: number): Patches {
	const s = mock.state;
	const c = s.filterCurrencies[i];
	s.filterCurrencyIdx = i;
	s.filterSettings = { ...s.filterSettings, currencyId: c?.id ?? 0, currencyIdx: i };
	return { filterCurrencyIdx: i, filterSettings: s.filterSettings };
}

export function fsListType(t: number): Patches {
	const s = mock.state;
	const list = t === 1 ? s.categories : t === 2 ? s.destinations : t === 3 ? s.addresses : t === 4 ? s.flags : s.accounts;
	s.filterSettings = { ...s.filterSettings, listType: t };
	s.filterList = [...list];
	s.filterChecked = list.map(() => true);
	return { filterSettings: s.filterSettings, filterList: s.filterList, filterChecked: s.filterChecked };
}

export function fsCheck(i: number, c: boolean): Patches {
	const s = mock.state;
	if (!s.filterChecked) s.filterChecked = [];
	s.filterChecked[i] = c;
	return { filterChecked: [...s.filterChecked] };
}

export function fsSelectAll(c: boolean): Patches {
	const s = mock.state;
	s.filterChecked = (s.filterList ?? []).map(() => c);
	return { filterChecked: [...s.filterChecked] };
}

export function fsSave(): Patches {
	const s = mock.state;
	const f: FilterSettings = s.filterSettings;
	const parts: string[] = [];
	if (f.from || f.to) parts.push(`период ${f.from || '…'} — ${f.to || '…'}`);
	if (f.direction === 1) parts.push('расходы');
	if (f.direction === 2) parts.push('доходы');
	if (f.sumEnabled) parts.push(`сумма ${f.sumFrom || '…'} — ${f.sumTo || '…'}`);
	const selected = (s.filterList ?? []).filter((_, i) => s.filterChecked?.[i]).length;
	if (selected !== (s.filterList ?? []).length) parts.push(`выбрано ${selected} из ${(s.filterList ?? []).length}`);
	s.status = { ...s.status, filter: parts.length ? parts.join('; ') : 'Фильтр не задан' };
	s.filterSettingsVisible = false;
	return { status: s.status, filterSettingsVisible: false };
}

export function fsCancel(): Patches {
	mock.state.filterSettingsVisible = false;
	return { filterSettingsVisible: false };
}

export function fsTemplate(a: string): Patches {
	const s = mock.state;
	if (a === 'new') {
		const name = `Шаблон ${s.filterTemplates.length + 1}`;
		s.filterTemplates.push({ id: nextId(), text: name });
		s.filterTemplateIdx = s.filterTemplates.length - 1;
		return { filterTemplates: [...s.filterTemplates], filterTemplateIdx: s.filterTemplateIdx };
	}
	if (a === 'delete') {
		if (s.filterTemplates.length <= 1) return msg('Фильтр', 'Нельзя удалить единственный шаблон.');
		s.filterTemplates.splice(s.filterTemplateIdx, 1);
		s.filterTemplateIdx = Math.max(0, s.filterTemplateIdx - 1);
		return { filterTemplates: [...s.filterTemplates], filterTemplateIdx: s.filterTemplateIdx };
	}
	if (a === 'save') {
		return msg('Фильтр', 'Шаблон фильтра сохранён (демо).');
	}
	return {};
}

export function fsTemplateSelected(id: number): Patches {
	const s = mock.state;
	s.filterTemplateIdx = s.filterTemplates.findIndex((t) => t.id === id);
	return { filterTemplateIdx: s.filterTemplateIdx };
}

/* ---------- Декларация ---------- */

export function declarationFillIncome(): Patches {
	const s = mock.state;
	const year = s.declarationDraft.period || String(new Date().getFullYear());
	const total = s.ops.reduce((sum, o) => {
		if (o.detailRole === 2) return sum;
		if (!o.isIncome) return sum;
		if (!o.date.endsWith(year)) return sum;
		return sum + parseMoney(o.income);
	}, 0);
	s.declarationDraft = { ...s.declarationDraft, incomeSum: money(total).replace(/\s/g, '') };
	return { declarationDraft: s.declarationDraft };
}

export function declarationSave(kind: 'form' | 'xml'): Patches {
	if (kind === 'xml') {
		return msg('Декларация 3-НДФЛ', 'XML в формате 5.20 сформирован (демонстрационный режим, файл не сохраняется).');
	}
	return msg(
		'Декларация 3-НДФЛ',
		'Печатная форма сформирована: титульный лист, Раздел 1, Раздел 2, Приложение 1.\n\nДемонстрационный режим: файл не записывается на диск.',
	);
}

export function declarationCancel(): Patches {
	mock.state.declarationDialogVisible = false;
	return { declarationDialogVisible: false };
}

/* ---------- Советы и сообщения ---------- */

export function tipsNav(delta: number): Patches {
	const s = mock.state;
	s.tipsIndex = (s.tipsIndex + delta + s.tipsTotal) % s.tipsTotal;
	return { tipsIndex: s.tipsIndex };
}

export function tipsClose(): Patches {
	mock.state.tipsVisible = false;
	return { tipsVisible: false };
}

export function messageClose(): Patches {
	mock.state.messageVisible = false;
	return { messageVisible: false };
}
