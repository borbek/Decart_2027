// Таблица операций: выбор, правка ячеек, детализация, сортировка.

import type { OperationRow, Patches } from '../generated/types';
import { money, parseMoney } from '../format';
import { indexById, flagsOf, flagsText } from './util';
import { mock, recompute } from './state';

const columns = [
	'date', 'category', 'contents', 'address', 'destination',
	'expense', 'income', 'balance', 'flags', 'notes',
];

export function rowSelected(idx: number): Patches {
	const s = mock.state;
	if (idx < 0 || idx >= s.ops.length) return {};
	s.ops.forEach((r, i) => (r.isSelected = i === idx));
	s.opSelectedRow = idx;
	return { ops: [...s.ops], opSelectedRow: idx };
}

export function rowToggled(idx: number, checked: boolean): Patches {
	const s = mock.state;
	const row = s.ops[idx];
	if (!row) return {};
	row.isChecked = checked;
	return { ops: [...s.ops] };
}

export function cellClicked(row: number, col: number): Patches {
	const s = mock.state;
	const r = s.ops[row];
	if (!r) return {};
	if (col === 8) {
		s.opTableFlagsChecked = (s.flagItems ?? []).map((f) => (r.flagsList ?? []).some((x) => x.id === f.id));
		s.opEditRow = row;
		s.opEditCol = 8;
		return {
			opTableFlagsChecked: s.opTableFlagsChecked,
			opEditRow: row,
			opEditCol: 8,
			opSelectedRow: row,
		};
	}
	s.opEditRow = row;
	s.opEditCol = col;
	s.opSelectedRow = row;
	return { opEditRow: row, opEditCol: col, opSelectedRow: row };
}

export function cellCommitted(row: number, col: number, val: string): Patches {
	const s = mock.state;
	const r = s.ops[row];
	if (!r) return {};
	s.opEditRow = -1;
	s.opEditCol = -1;

	switch (col) {
		case 0:
			r.date = val;
			break;
		case 1: {
			const item = s.categories.find((c) => c.text === val) ?? s.categories.find((c) => String(c.id) === val);
			r.category = item?.text ?? val;
			if (item) s.opIdxCategory = indexById(s.categories, item.id);
			break;
		}
		case 2:
			r.contents = val;
			break;
		case 3: {
			const item = s.addresses.find((c) => c.text === val) ?? s.addresses.find((c) => String(c.id) === val);
			r.address = item?.text ?? val;
			if (item) s.opIdxAddress = indexById(s.addresses, item.id);
			break;
		}
		case 4: {
			const item = s.destinations.find((c) => c.text === val) ?? s.destinations.find((c) => String(c.id) === val);
			r.destination = item?.text ?? val;
			if (item) s.opIdxDestination = indexById(s.destinations, item.id);
			break;
		}
		case 5:
			mock.opValue.set(r.id, -Math.abs(parseMoney(val)));
			break;
		case 6:
			mock.opValue.set(r.id, Math.abs(parseMoney(val)));
			break;
		case 7:
			break;
		case 9:
			r.notes = val;
			break;
		default:
			break;
	}
	recompute();
	return {
		ops: [...s.ops],
		opEditRow: -1,
		opEditCol: -1,
		opIdxCategory: s.opIdxCategory,
		opIdxAddress: s.opIdxAddress,
		opIdxDestination: s.opIdxDestination,
		status: s.status,
	};
}

export function cancelEdit(): Patches {
	mock.state.opEditRow = -1;
	mock.state.opEditCol = -1;
	return { opEditRow: -1, opEditCol: -1 };
}

export function rowExpand(idx: number): Patches {
	const s = mock.state;
	const row = s.ops[idx];
	if (!row || row.detailRole !== 1) return {};
	const children = mock.detailChildren.get(row.groupId) ?? [];
	row.isExpanded = !row.isExpanded;
	if (row.isExpanded) {
		s.ops.splice(idx + 1, 0, ...children);
	} else {
		for (const child of children) {
			const at = s.ops.findIndex((o, i) => i > idx && o.id === child.id && o.detailRole === 2);
			if (at >= 0) s.ops.splice(at, 1);
		}
	}
	return { ops: [...s.ops] };
}

export function headerClicked(col: number): Patches {
	const s = mock.state;
	const arrows = [...(s.sortArrows ?? [])];
	const key = columns[col] ?? 'date';
	const current = arrows[col] ?? '';
	for (let i = 0; i < arrows.length; i++) arrows[i] = '';
	arrows[col] = current === '▲' ? '▼' : '▲';
	s.sortArrows = arrows;

	const dir = arrows[col] === '▼' ? -1 : 1;
	const val = (r: OperationRow): string | number => {
		switch (key) {
			case 'date': {
				const [d, m, y] = r.date.split('.').map(Number);
				return y * 10000 + m * 100 + d;
			}
			case 'expense':
				return -parseMoney(r.expense);
			case 'income':
				return parseMoney(r.income);
	case 'balance':
		return parseMoney(r.remain || r.balance);
	case 'remainPct':
		return parseMoney(r.remainPct);
			case 'flags':
				return r.flags;
			default:
				return String((r as unknown as Record<string, unknown>)[key] ?? '');
		}
	};
	s.ops.sort((a, b) => {
		const av = val(a);
		const bv = val(b);
		if (typeof av === 'number' && typeof bv === 'number') return (av - bv) * dir;
		return String(av).localeCompare(String(bv), 'ru') * dir;
	});
	return { ops: [...s.ops], sortArrows: arrows };
}

export function tableFlagToggled(idx: number, val: boolean): Patches {
	const s = mock.state;
	if (!s.opTableFlagsChecked) s.opTableFlagsChecked = [];
	s.opTableFlagsChecked[idx] = val;
	return { opTableFlagsChecked: [...s.opTableFlagsChecked] };
}

export function tableFlagSave(): Patches {
	const s = mock.state;
	const row = s.ops[s.opEditRow];
	if (row) {
		row.flagsList = flagsOf(
			(s.flagItems ?? []).filter((_, i) => s.opTableFlagsChecked?.[i]).map((f) => f.id),
			s.flagItems,
		);
		row.flags = flagsText(row);
	}
	s.opEditRow = -1;
	s.opEditCol = -1;
	return { ops: [...s.ops], opEditRow: -1, opEditCol: -1 };
}

function calcExpr(expr: string, key: string): string {
	if (key === 'C' || key === 'CE') return '';
	if (key === '+/-') {
		if (!expr) return '-';
		return expr.startsWith('-') ? expr.slice(1) : '-' + expr;
	}
	if (key === '=') {
		const value = parseMoney(expr);
		return Number.isFinite(value) ? String(Number(value.toFixed(2))).replace('.', ',') : expr;
	}
	return expr + key;
}

export function tcalcOpen(row: number, col: number): Patches {
	const s = mock.state;
	const r = s.ops[row];
	s.tcalcExpr = r ? (col === 5 ? r.expense : r.income) || '' : '';
	s.opEditRow = row;
	s.opEditCol = col;
	return { tcalcExpr: s.tcalcExpr, opEditRow: row, opEditCol: col };
}

export function tcalcKey(key: string): Patches {
	mock.state.tcalcExpr = calcExpr(mock.state.tcalcExpr ?? '', key);
	return { tcalcExpr: mock.state.tcalcExpr };
}

export function tcalcAccept(): Patches {
	const s = mock.state;
	const value = Math.abs(parseMoney(s.tcalcExpr ?? ''));
	const row = s.ops[s.opEditRow];
	if (row && value) {
		mock.opValue.set(row.id, s.opEditCol === 6 ? value : -value);
		recompute();
	}
	s.tcalcExpr = '';
	s.opEditRow = -1;
	s.opEditCol = -1;
	return {
		tcalcExpr: '',
		opEditRow: -1,
		opEditCol: -1,
		ops: [...s.ops],
		status: s.status,
	};
}

/** Табличные календари (используются в диалогах). */
export function calendarPatch(kind: 'tcal' | 'opCal' | 'accCal' | 'filterCal' | 'reportCal' | 'fsCal' | 'asCal', nav: 'prev' | 'next' | number): Patches {
	const s = mock.state;
	const prefix = kind === 'opCal' ? 'opCal' : kind === 'accCal' ? 'accCal' : kind === 'filterCal' ? 'filterCal' : kind === 'reportCal' ? 'reportCal' : kind === 'fsCal' ? 'fsCal' : kind === 'asCal' ? 'asCal' : 'tcal';
	const yk = `${prefix}Year` as keyof typeof s;
	const mk = `${prefix}Month` as keyof typeof s;
	let y = Number(s[yk] ?? new Date().getFullYear());
	let m = Number(s[mk] ?? new Date().getMonth());
	if (nav === 'prev') m -= 1;
	else if (nav === 'next') m += 1;
	else m = nav;
	if (m < 0) {
		m = 11;
		y -= 1;
	}
	if (m > 11) {
		m = 0;
		y += 1;
	}
	const cells = Array.from({ length: 42 }, (_, i) => {
		const first = new Date(y, m, 1);
		const offset = (first.getDay() + 6) % 7;
		const total = new Date(y, m + 1, 0).getDate();
		const day = i - offset + 1;
		return day >= 1 && day <= total ? String(day) : '';
	});
	(s as unknown as Record<string, unknown>)[yk as string] = y;
	(s as unknown as Record<string, unknown>)[mk as string] = m;
	(s as unknown as Record<string, unknown>)[`${prefix}Cells`] = cells;
	return {
		[yk]: y,
		[mk]: m,
		[`${prefix}Cells`]: cells,
	} as Patches;
}
