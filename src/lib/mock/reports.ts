// Отчёты: настройка, фильтр и просмотр результата.

import type { AppState, ChartBar, ChartSlice, ComboItem, OperationRow, Patches, ReportRow } from '../generated/types';
import { money, parseMoney, MONTHS_NOM } from '../format';
import { msg } from './util';
import { mock, nextId } from './state';

const REPORT_TYPES = ['Выписка по счету', 'Динамика операций', 'Структура операций', 'Общий баланс', 'Раскладка'];
const COLORS = ['#3D5A80', '#EE6C4D', '#1E8E3E', '#D93025', '#8E6CB7', '#2A9D8F', '#E0A800', '#5C6BC0'];

export function openReports(): Patches {
	const s = mock.state;
	s.reportDialogVisible = true;
	s.reportViewerVisible = false;
	s.reportFilterItems = filterItems(s, s.reportFilterType);
	s.reportFilterChecked = s.reportFilterItems.map(() => true);
	return {
		reportDialogVisible: true,
		reportViewerVisible: false,
		reportFilterItems: [...s.reportFilterItems],
		reportFilterChecked: [...s.reportFilterChecked],
	};
}

function filterItems(s: AppState, type: number): ComboItem[] {
	switch (type) {
		case 1: return [...s.categories];
		case 2: return [...s.destinations];
		case 3: return [...s.addresses];
		case 4: return [...s.flags];
		default: return [...s.accounts];
	}
}

export function reportListType(t: number): Patches {
	const s = mock.state;
	s.reportFilterType = t;
	s.reportFilterItems = filterItems(s, t);
	s.reportFilterChecked = s.reportFilterItems.map(() => true);
	return { reportFilterType: t, reportFilterItems: [...s.reportFilterItems], reportFilterChecked: [...s.reportFilterChecked] };
}

export function reportFilterCheck(i: number, c: boolean): Patches {
	const s = mock.state;
	if (!s.reportFilterChecked) s.reportFilterChecked = [];
	s.reportFilterChecked[i] = c;
	return { reportFilterChecked: [...s.reportFilterChecked] };
}

export function reportFilterAll(c: boolean): Patches {
	const s = mock.state;
	s.reportFilterChecked = (s.reportFilterItems ?? []).map(() => c);
	return { reportFilterChecked: [...s.reportFilterChecked] };
}

export function reportCurrencyEnabled(on: boolean): Patches {
	const s = mock.state;
	const cur = s.currencies[0];
	s.reportDraft = { ...s.reportDraft, currencyId: on ? (cur?.id ?? 0) : 0 };
	s.reportIdxCurrency = 0;
	return { reportDraft: s.reportDraft, reportIdxCurrency: 0 };
}

export function reportPeriodPicked(id: number): Patches {
	const s = mock.state;
	const now = new Date();
	const y = now.getFullYear();
	const fmt = (d: Date) => {
		const dd = String(d.getDate()).padStart(2, '0');
		const mm = String(d.getMonth() + 1).padStart(2, '0');
		return `${dd}.${mm}.${d.getFullYear()}`;
	};
	let from = '';
	let to = '';
	if (id === 1) {
		from = fmt(new Date(y, now.getMonth(), 1));
		to = fmt(new Date(y, now.getMonth() + 1, 0));
	} else if (id === 2) {
		const q = Math.floor(now.getMonth() / 3);
		from = fmt(new Date(y, q * 3, 1));
		to = fmt(new Date(y, q * 3 + 3, 0));
	} else if (id === 3) {
		from = fmt(new Date(y, 0, 1));
		to = fmt(new Date(y, 11, 31));
	}
	s.reportDraft = { ...s.reportDraft, period: id, from, to };
	return { reportDraft: s.reportDraft };
}

function dateInRange(date: string, from: string, to: string): boolean {
	const parse = (t: string) => {
		const [d, m, y] = t.split('.').map(Number);
		return y * 10000 + m * 100 + (d || 0);
	};
	const v = parse(date);
	if (from && v < parse(from)) return false;
	if (to && v > parse(to)) return false;
	return true;
}

function valueOf(row: OperationRow): number {
	const expense = parseMoney(row.expense);
	const income = parseMoney(row.income);
	return income - expense;
}

function selects(s: AppState): Set<string> | null {
	const d = s.reportDraft;
	const list = s.reportFilterItems ?? [];
	if (!list.length) return null;
	const checked = s.reportFilterChecked ?? [];
	if (checked.every(Boolean)) return null;
	const set = new Set<string>();
	list.forEach((item, i) => {
		if (!checked[i]) return;
		if (s.reportFilterType === 0) set.add(item.text);
		else if (s.reportFilterType === 1) set.add(item.text);
		else if (s.reportFilterType === 2) set.add(item.text);
		else if (s.reportFilterType === 3) set.add(item.text);
		else set.add(item.text);
	});
	return set;
}

function filterRows(s: AppState): OperationRow[] {
	const d = s.reportDraft;
	const picked = selects(s);
	return s.ops.filter((o) => {
		if (o.detailRole === 2) return false;
		if (o.detailRole === 1) return false;
		if (!d.includeUnconfirmed && o.isUnconfirmed) return false;
		if (!dateInRange(o.date, d.from, d.to)) return false;
		if (d.direction === 1 && o.isIncome) return false;
		if (d.direction === 2 && !o.isIncome) return false;
		if (d.sumFrom && Math.abs(valueOf(o)) < parseMoney(d.sumFrom)) return false;
		if (d.sumTo && Math.abs(valueOf(o)) > parseMoney(d.sumTo)) return false;
		if (picked) {
			const key = s.reportFilterType === 0 ? o.account
				: s.reportFilterType === 1 ? o.category
				: s.reportFilterType === 2 ? o.destination
				: s.reportFilterType === 3 ? o.address
				: o.flags;
			if (!picked.has(key)) return false;
		}
		return true;
	});
}

function reportRow(c1 = '', c2 = '', c3 = '', c4 = '', c5 = '', c6 = ''): ReportRow {
	return { c1, c2, c3, c4, c5, c6 };
}

function makeSlices(bars: ChartBar[]): ChartSlice[] {
	const total = bars.reduce((sum, b) => sum + b.value, 0) || 1;
	let angle = -Math.PI / 2;
	return bars.map((b) => {
		const part = (b.value / total) * Math.PI * 2;
		const x1 = 100 + 80 * Math.cos(angle);
		const y1 = 90 + 80 * Math.sin(angle);
		angle += part;
		const x2 = 100 + 80 * Math.cos(angle);
		const y2 = 90 + 80 * Math.sin(angle);
		return {
			label: b.label,
			value: b.value,
			color: b.color,
			x1, y1, x2, y2,
			large: part > Math.PI ? true : false,
			sweep: true,
			show: b.value > 0,
			text: `${b.label}: ${money(b.value)}`,
		};
	});
}

export function reportSave(): Patches {
	const s = mock.state;
	const d = s.reportDraft;
	const type = d.reportType ?? 0;
	const rows: ReportRow[] = [];
	const bars: ChartBar[] = [];
	const title = REPORT_TYPES[type] ?? 'Отчёт';
	const data = filterRows(s);

	if (type === 0) {
		for (const o of data) {
			rows.push(reportRow(o.date, o.contents, o.income || (o.expense ? `−${o.expense}` : ''), o.category, o.address, o.account));
		}
		const totals = data.reduce((sum, o) => sum + valueOf(o), 0);
		rows.push(reportRow('', 'Итого', money(totals), '', '', ''));
	} else if (type === 1) {
		const byMonth = new Map<string, number>();
		for (const o of data) {
			const key = o.date.slice(3);
			byMonth.set(key, (byMonth.get(key) ?? 0) + Math.abs(valueOf(o)));
		}
		let i = 0;
		for (const [key, value] of [...byMonth.entries()].sort((a, b) => a[0].localeCompare(b[0]))) {
			const month = Number(key.slice(0, 2));
			const label = MONTHS_NOM[(month || 1) - 1] ?? key;
			bars.push({ label, value, color: COLORS[i++ % COLORS.length] });
			rows.push(reportRow(label, key.slice(3), money(value), '', '', ''));
		}
	} else if (type === 2) {
		const byCat = new Map<string, { income: number; expense: number }>();
		for (const o of data) {
			const item = byCat.get(o.category) ?? { income: 0, expense: 0 };
			item.income += parseMoney(o.income);
			item.expense += parseMoney(o.expense);
			byCat.set(o.category, item);
		}
		let i = 0;
		for (const [label, v] of [...byCat.entries()].sort((a, b) => (b[1].income + b[1].expense) - (a[1].income + a[1].expense))) {
			const total = v.expense || v.income;
			bars.push({ label, value: total, color: COLORS[i++ % COLORS.length] });
			rows.push(reportRow(label, money(v.income), money(v.expense), money(v.income - v.expense), '', ''));
		}
	} else if (type === 3) {
		const byCat = new Map<string, { income: number; expense: number }>();
		for (const o of data) {
			const item = byCat.get(o.category) ?? { income: 0, expense: 0 };
			item.income += parseMoney(o.income);
			item.expense += parseMoney(o.expense);
			byCat.set(o.category, item);
		}
		let income = 0;
		let expense = 0;
		for (const [label, v] of byCat.entries()) {
			income += v.income;
			expense += v.expense;
			rows.push(reportRow(label, money(v.income), money(v.expense), money(v.income - v.expense), '', ''));
		}
		rows.push(reportRow('Итого', money(income), money(expense), money(income - expense), '', ''));
		bars.push({ label: 'Приход', value: income, color: '#1E8E3E' });
		bars.push({ label: 'Расход', value: expense, color: '#D93025' });
	} else {
		const byDate = new Map<string, number>();
		for (const o of data) {
			const key = o.date.slice(3);
			byDate.set(key, (byDate.get(key) ?? 0) + valueOf(o));
		}
		let running = 0;
		for (const [key, value] of [...byDate.entries()].sort((a, b) => a[0].localeCompare(b[0]))) {
			running += value;
			const month = Number(key.slice(0, 2));
			rows.push(reportRow(MONTHS_NOM[(month || 1) - 1] ?? key, money(value), money(running), '', '', ''));
		}
	}

	s.reportTitle = title;
	s.reportRows = rows;
	s.reportBars = bars;
	s.reportMaxValue = Math.max(1, ...bars.map((b) => b.value));
	s.reportSlices = makeSlices(bars);
	s.reportTab = 0;
	s.reportDialogVisible = false;
	s.reportViewerVisible = true;
	return {
		reportTitle: title,
		reportRows: rows,
		reportBars: bars,
		reportMaxValue: s.reportMaxValue,
		reportSlices: s.reportSlices,
		reportTab: 0,
		reportDialogVisible: false,
		reportViewerVisible: true,
	};
}

export function reportCancel(): Patches {
	const s = mock.state;
	s.reportDialogVisible = false;
	s.reportViewerVisible = false;
	return { reportDialogVisible: false, reportViewerVisible: false };
}

export function reportClose(): Patches {
	mock.state.reportViewerVisible = false;
	return { reportViewerVisible: false };
}

export function reportTab(tab: number): Patches {
	mock.state.reportTab = tab;
	return { reportTab: tab };
}

export function reportTemplate(a: string): Patches {
	const s = mock.state;
	if (a === 'new') {
		s.templates.push({ id: nextId(), text: `Шаблон ${s.templates.length + 1}` });
		s.reportIdxTemplate = s.templates.length - 1;
		return { templates: [...s.templates], reportIdxTemplate: s.reportIdxTemplate };
	}
	if (a === 'delete') {
		if (s.templates.length <= 1) return msg('Шаблоны', 'Нельзя удалить единственный шаблон.');
		s.templates.splice(s.reportIdxTemplate, 1);
		s.reportIdxTemplate = Math.max(0, s.reportIdxTemplate - 1);
		return { templates: [...s.templates], reportIdxTemplate: s.reportIdxTemplate };
	}
	if (a === 'save') {
		return msg('Шаблоны', 'Параметры отчёта сохранены в шаблоне (демо).');
	}
	return { reportDraft: s.reportDraft };
}

export function reportExport(kind: string): Patches {
	return msg('Экспорт отчёта', `Экспорт в формат ${kind} доступен в настольной версии.`);
}
