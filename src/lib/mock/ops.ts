// Операции, счета и «Свойства операции» в демо-бэкенде.

import type { OperationRow, OpDraft, Patches } from '../generated/types';
import { money, parseMoney } from '../format';
import { flagsOf, flagsText, indexById, msg, textById } from './util';
import { mock, nextId, recompute, today } from './state';

const sortByDate = (a: OperationRow, b: OperationRow) => {
	const [da, ma, ya] = a.date.split('.').map(Number);
	const [db, mb, yb] = b.date.split('.').map(Number);
	return ya - yb || ma - mb || da - db || a.id - b.id;
};

/** Открыть диалог новой операции. */
export function addOperation(): Patches {
	const s = mock.state;
	const draft: OpDraft = {
		id: 0,
		accountId: s.accounts[0]?.id ?? 0,
		date: today(),
		sum: '',
		currencyId: s.currencies[0]?.id ?? 0,
		categoryId: s.categories[2]?.id ?? 0,
		destinationId: s.destinations[0]?.id ?? 0,
		addressId: s.addresses[0]?.id ?? 0,
		contents: '',
		notes: '',
		periodicity: '',
		interval: 0,
		isIncome: false,
		toAccountId: 0,
		rate: '',
	};
	s.opDraft = draft;
	s.opIdxAccount = 0;
	s.opIdxCategory = 2;
	s.opIdxDestination = 0;
	s.opIdxAddress = 0;
	s.opIdxCurrency = 0;
	s.opIdxPeriod = 0;
	s.opTransferMode = false;
	s.opFlagsChecked = (s.flagItems ?? []).map(() => false);
	s.opDialogVisible = true;
	return {
		opDraft: draft,
		opIdxAccount: 0,
		opIdxCategory: 2,
		opIdxDestination: 0,
		opIdxAddress: 0,
		opIdxCurrency: 0,
		opIdxPeriod: 0,
		opTransferMode: false,
		opFlagsChecked: s.opFlagsChecked,
		opDialogVisible: true,
	};
}

function selectedOp(): { row: OperationRow; idx: number } | null {
	const s = mock.state;
	let idx = s.ops.findIndex((o) => o.isSelected);
	if (idx < 0) idx = s.opSelectedRow;
	if (idx < 0 || idx >= s.ops.length) return null;
	return { row: s.ops[idx], idx };
}

/** Открыть диалог изменения выбранной операции. */
export function editOperation(): Patches {
	const s = mock.state;
	const sel = selectedOp();
	if (!sel || sel.row.detailRole === 1) {
		return msg('Изменение операции', 'Выберите операцию в таблице (строку-заголовок детализации изменить нельзя).');
	}
	const row = sel.row;
	const draft: OpDraft = {
		id: row.id,
		accountId: s.accounts.find((a) => a.text === row.account)?.id ?? 0,
		date: row.date,
		sum: row.expense || row.income || row.amount,
		currencyId: s.currencies[0]?.id ?? 0,
		categoryId: s.categories.find((c) => c.text === row.category)?.id ?? 0,
		destinationId: s.destinations.find((c) => c.text === row.destination)?.id ?? 0,
		addressId: s.addresses.find((c) => c.text === row.address)?.id ?? 0,
		contents: row.contents,
		notes: row.notes,
		periodicity: '',
		interval: 0,
		isIncome: row.isIncome,
		toAccountId: 0,
		rate: '',
	};
	s.opDraft = draft;
	s.opIdxAccount = indexById(s.accounts, draft.accountId);
	s.opIdxCategory = indexById(s.categories, draft.categoryId);
	s.opIdxDestination = indexById(s.destinations, draft.destinationId);
	s.opIdxAddress = indexById(s.addresses, draft.addressId);
	s.opIdxCurrency = 0;
	s.opIdxPeriod = 0;
	s.opTransferMode = false;
	s.opFlagsChecked = (s.flagItems ?? []).map((f) => (row.flagsList ?? []).some((x) => x.id === f.id));
	s.opDialogVisible = true;
	return {
		opDraft: draft,
		opIdxAccount: s.opIdxAccount,
		opIdxCategory: s.opIdxCategory,
		opIdxDestination: s.opIdxDestination,
		opIdxAddress: s.opIdxAddress,
		opIdxCurrency: 0,
		opIdxPeriod: 0,
		opTransferMode: false,
		opFlagsChecked: s.opFlagsChecked,
		opDialogVisible: true,
	};
}

/** Открыть перевод между счетами. */
export function openTransfer(): Patches {
	const p = addOperation();
	const s = mock.state;
	s.opTransferMode = true;
	s.opDraft = { ...s.opDraft, categoryId: 0, isIncome: false };
	s.opIdxCategory = -1;
	return { ...p, opTransferMode: true, opDraft: s.opDraft, opIdxCategory: -1 };
}

export function deleteSelectedOp(): Patches {
	const s = mock.state;
	const sel = selectedOp();
	if (!sel) return msg('Удаление операции', 'Сначала выберите операцию в таблице.');
	const children = mock.detailChildren.get(sel.row.groupId);
	if (sel.row.detailRole === 1 && children) {
		for (const child of children) {
			const at = s.ops.findIndex((o) => o.id === child.id && o.detailRole === 2);
			if (at >= 0) s.ops.splice(at, 1);
			mock.opValue.delete(child.id);
		}
	}
	const at = s.ops.findIndex((o) => o.id === sel.row.id && o.detailRole === sel.row.detailRole);
	if (at >= 0) s.ops.splice(at, 1);
	mock.opValue.delete(sel.row.id);
	s.opSelectedRow = -1;
	s.opEditRow = -1;
	s.opEditCol = -1;
	recompute();
	return {
		ops: [...s.ops],
		opSelectedRow: -1,
		opEditRow: -1,
		opEditCol: -1,
		status: s.status,
	};
}

export function saveOp(): Patches {
	const s = mock.state;
	const d = s.opDraft;
	const value = parseMoney(d.sum);
	if (!value) {
		return msg('Операция', 'Укажите сумму операции.');
	}
	const account = textById(s.accounts, d.accountId);
	const category = d.categoryId ? textById(s.categories, d.categoryId) : 'Перевод';
	const destination = textById(s.destinations, d.destinationId);
	const address = textById(s.addresses, d.addressId);
	const currency = s.currencies[0]?.text === 'Российский рубль' ? '₽' : '₽';
	const flagsList = flagsOf(
		(s.flagItems ?? []).filter((_, i) => s.opFlagsChecked?.[i]).map((f) => f.id),
		s.flagItems,
	);
	const signed = d.isIncome ? Math.abs(value) : -Math.abs(value);

	let row = s.ops.find((o) => o.id === d.id && o.detailRole !== 1);
	if (!row) {
		row = {
			id: nextId(),
			date: d.date || today(),
			contents: d.contents || category || 'Операция',
			notes: d.notes,
			amount: money(Math.abs(signed)),
			expense: signed < 0 ? money(Math.abs(signed)) : '',
			income: signed > 0 ? money(signed) : '',
			balance: '',
			remain: '',
			remainPct: '',
			category,
			destination,
			address,
			account,
			flags: '',
			flagsList,
			currency,
			rub: money(signed),
			isSelected: false,
			isChecked: false,
			isIncome: signed > 0,
			isUnconfirmed: false,
			isExpanded: false,
			detailRole: 0,
			groupId: 0,
			childCount: 0,
			isPeriodic: false,
			isAuto: false,
		};
		s.ops.push(row);
		mock.opValue.set(row.id, signed);
	} else {
		row.date = d.date || row.date;
		row.contents = d.contents || category;
		row.notes = d.notes;
		row.category = category;
		row.destination = destination;
		row.address = address;
		row.account = account;
		row.isIncome = signed > 0;
		row.flagsList = flagsList;
		mock.opValue.set(row.id, signed);
	}
	row.flags = flagsText(row);
	s.ops.sort(sortByDate);
	s.opDialogVisible = false;
	s.opSelectedRow = s.ops.findIndex((o) => o.id === row!.id && o.detailRole === row!.detailRole);
	recompute();
	return {
		ops: [...s.ops],
		opDraft: d,
		opDialogVisible: false,
		opSelectedRow: s.opSelectedRow,
		status: s.status,
	};
}

export function cancelOp(): Patches {
	mock.state.opDialogVisible = false;
	mock.state.opTransferMode = false;
	return { opDialogVisible: false, opTransferMode: false };
}

export function opFlagToggled(idx: number, val: boolean): Patches {
	const s = mock.state;
	if (!s.opFlagsChecked) s.opFlagsChecked = [];
	s.opFlagsChecked[idx] = val;
	return { opFlagsChecked: [...s.opFlagsChecked] };
}

export function opCalcKey(key: string): Patches {
	const s = mock.state;
	s.calcExpr = requireCalc(s.calcExpr, key);
	return { calcExpr: s.calcExpr };
}

function requireCalc(expr: string, key: string): string {
	// отдельная копия, чтобы не тянуть лишние зависимости в этот модуль
	if (key === 'C' || key === 'CE') return '';
	if (key === '+/-') {
		if (!expr) return '-';
		return expr.startsWith('-') ? expr.slice(1) : '-' + expr;
	}
	if (key === '=') {
		try {
			const value = Number(evalSafe(expr).toFixed(2));
			return Number.isFinite(value) ? String(value).replace('.', ',') : expr;
		} catch {
			return expr;
		}
	}
	return expr + key;
}

function evalSafe(expr: string): number {
	const src = (expr || '0').replace(/,/g, '.');
	// допустимая арифметика: цифры, точки и знаки операций
	if (!/^[\d.+\-*/%() ]*$/.test(src)) return 0;
	// eslint-disable-next-line no-new-func
	return Function(`"use strict"; return (${src});`)() as number;
}

export function opCalcAccept(): Patches {
	const s = mock.state;
	s.opDraft = { ...s.opDraft, sum: s.calcExpr || s.opDraft.sum };
	s.calcExpr = '';
	return { opDraft: s.opDraft, calcExpr: '' };
}

export function opPeriodChanged(id: number): Patches {
	mock.state.opIdxPeriod = id;
	return { opIdxPeriod: id };
}

/** Свойства выбранной операции. */
export function openOpProps(): Patches {
	const s = mock.state;
	const sel = selectedOp();
	if (!sel) return msg('Свойства операции', 'Сначала выберите операцию в таблице.');
	const row = sel.row;
	s.opPropsInfoDate = row.date;
	s.opPropsInfoCategory = row.category;
	s.opPropsInfoAddress = row.address;
	s.opPropsInfoDestination = row.destination;
	s.opPropsDraft = {
		id: row.id,
		periodic: false,
		periodIndex: -1,
		interval: '',
		markSeq: false,
		seqFlagId: 0,
		seqEnd: false,
	};
	s.opPropsFlagsChecked = (s.flagItems ?? []).map((f) => (row.flagsList ?? []).some((x) => x.id === f.id));
	s.opPropsOnlyTab = -1;
	s.opPropsActiveTab = 0;
	s.opPropsPeriodIndex = -1;
	s.opPropsSeqIndex = -1;
	s.opPropsVisible = true;
	return {
		opPropsInfoDate: s.opPropsInfoDate,
		opPropsInfoCategory: s.opPropsInfoCategory,
		opPropsInfoAddress: s.opPropsInfoAddress,
		opPropsInfoDestination: s.opPropsInfoDestination,
		opPropsDraft: s.opPropsDraft,
		opPropsFlagsChecked: s.opPropsFlagsChecked,
		opPropsOnlyTab: -1,
		opPropsActiveTab: 0,
		opPropsPeriodIndex: -1,
		opPropsSeqIndex: -1,
		opPropsVisible: true,
	};
}

export function opPropsTab(i: number): Patches {
	mock.state.opPropsActiveTab = i;
	return { opPropsActiveTab: i };
}

export function opPropsFlag(i: number, v: boolean): Patches {
	const s = mock.state;
	if (!s.opPropsFlagsChecked) s.opPropsFlagsChecked = [];
	s.opPropsFlagsChecked[i] = v;
	return { opPropsFlagsChecked: [...s.opPropsFlagsChecked] };
}

export function opPropsSelectAll(v: boolean): Patches {
	const s = mock.state;
	s.opPropsFlagsChecked = (s.flagItems ?? []).map(() => v);
	return { opPropsFlagsChecked: s.opPropsFlagsChecked };
}

export function opPropsSave(): Patches {
	const s = mock.state;
	const row = s.ops.find((o) => o.id === s.opPropsDraft.id && o.detailRole !== 1);
	if (row) {
		row.flagsList = flagsOf(
			(s.flagItems ?? []).filter((_, i) => s.opPropsFlagsChecked?.[i]).map((f) => f.id),
			s.flagItems,
		);
		row.flags = flagsText(row);
	}
	s.opPropsVisible = false;
	return { ops: [...s.ops], opPropsVisible: false };
}

export function opPropsCancel(): Patches {
	mock.state.opPropsVisible = false;
	return { opPropsVisible: false };
}

export function saveAccount(): Patches {
	const s = mock.state;
	const d = s.accountDraft;
	const name = d.name.trim();
	if (!name) return msg('Счёт', 'Укажите название счёта.');
	const id = d.id || nextId();
	const existing = s.accounts.find((a) => a.id === id);
	if (existing) existing.text = name;
	else {
		s.accounts.push({ id, text: name });
		s.parents.push({ id, text: name });
		s.accIdxParent = s.accounts.length - 1;
	}
	s.accountDialogVisible = false;
	recompute();
	return {
		accounts: [...s.accounts],
		parents: [...s.parents],
		accountDialogVisible: false,
		accIdxParent: s.accIdxParent,
	};
}

export function cancelAccount(): Patches {
	mock.state.accountDialogVisible = false;
	return { accountDialogVisible: false };
}

export function addOpCalc(key: string): Patches {
	return opCalcKey(key);
}

export function acceptOpCalc(): Patches {
	return opCalcAccept();
}
