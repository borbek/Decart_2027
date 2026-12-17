// Общие помощники демо-бэкенда.

import type { ComboItem, FlagItem, OperationRow, Patches } from '../generated/types';
import { evalExpr } from '../format';

/** Показать диалог сообщения. */
export function msg(title: string, text: string): Patches {
	return { messageVisible: true, messageTitle: title, messageText: text };
}

/** Индекс элемента списка по id (для opIdx* / filterIdx*). */
export function indexById(list: ComboItem[] | undefined, id: number): number {
	return (list ?? []).findIndex((c) => c.id === id);
}

/** Текст элемента по id. */
export function textById(list: ComboItem[] | undefined, id: number): string {
	return (list ?? []).find((c) => c.id === id)?.text ?? '';
}

/** Строка «00123,45» → число. */
export function parseAmount(text: string): number {
	return evalExpr((text ?? '').replace(/\s/g, '').replace(/,/g, '.'));
}

/** Значение клавиши калькулятора. */
export function calcKey(expr: string, k: string): string {
	if (k === 'C' || k === 'CE') return '';
	if (k === '+/-') {
		if (!expr) return '-';
		return expr.startsWith('-') ? expr.slice(1) : '-' + expr;
	}
	if (k === '=') {
		const value = evalExpr(expr);
		return Number.isFinite(value) ? String(Number(value.toFixed(2))).replace('.', ',') : expr;
	}
	return expr + k;
}

/** Метки строки как объекты палитры. */
export function flagsOf(ids: number[], all: FlagItem[]): FlagItem[] {
	return ids.map((id) => all.find((f) => f.id === id)).filter((f): f is FlagItem => !!f);
}

/** Обновить текстовое поле «Метки» по списку. */
export function flagsText(row: OperationRow): string {
	return (row.flagsList ?? []).map((f) => f.name).join(', ');
}
