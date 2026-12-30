// Состояние интерфейса: свойства окна, приходящие из бэкенда.
//
// В Tauri состояние приходит из Rust-бэкенда (state_full + state:patch),
// в браузере работает демонстрационный бэкенд из $lib/mock. Контракт один:
// сигнал возвращает только изменившиеся свойства, событие state:patch
// присылает фоновые изменения.

import type { AppState, Patches } from '$lib/generated/types';
import { initialState } from '$lib/generated/api';
import { mockInvoke, mockRead, mockSubscribe, mockStateFull } from '$lib/mock';

/** Текущие свойства окна. */
export const appState = $state<AppState>(structuredClone(initialState));

/**
 * Доменный срез «Советы дня» (пилот P6): только свойства своего домена.
 * Svelte 5 отслеживает $state пополево (глубокий proxy), поэтому срез —
 * узкий фасад; лишних перерисовок он не добавляет. Экспорт — функцией:
 * derived-состояние из модуля экспортировать нельзя.
 */
export function tipsState() {
	return {
		visible: appState.tipsVisible,
		text: appState.tipsText,
		index: appState.tipsIndex,
		total: appState.tipsTotal,
	};
}

/** Готовность приложения и последняя ошибка команд. */
export const app = $state<{ ready: boolean; error: string | null }>({
	ready: false,
	error: null,
});

/** Обработчик ошибок команд (устанавливается в App). */
let errorHandler: (text: string) => void = (t) => console.error(t);

export function setErrorHandler(fn: (text: string) => void) {
	errorHandler = fn;
}

function reportError(name: string, e: unknown) {
	const text = e instanceof Error ? e.message : String(e);
	console.error(`[${name}]`, e);
	errorHandler(`${name}: ${text}`);
}

/** Накладывает патчи бэкенда на состояние. */
export function applyPatches(patches: Patches | null | undefined) {
	if (!patches) return;
	for (const [key, value] of Object.entries(patches)) {
		if (value === undefined) continue;
		(appState as unknown as Record<string, unknown>)[key] = value;
	}
}

/** Признак запуска внутри Tauri. */
export function isTauri(): boolean {
	return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

let tauri: {
	invoke: (cmd: string, args?: Record<string, unknown>) => Promise<unknown>;
	listen: (event: string, cb: (e: { payload: Patches }) => void) => Promise<unknown>;
} | null = null;

async function loadTauri() {
	if (!tauri) {
		const core = await import('@tauri-apps/api/core');
		const event = await import('@tauri-apps/api/event');
		tauri = { invoke: core.invoke as never, listen: event.listen as never };
	}
	return tauri;
}

/** Отправляет сигнал интерфейса и применяет ответ. */
export async function send(name: string, args?: Record<string, unknown>): Promise<void> {
	try {
		const patches = isTauri()
			? await (await loadTauri()).invoke(name, args)
			: await mockInvoke(name, args);
		applyPatches(patches as Patches);
	} catch (e) {
		reportError(name, e);
	}
}

/** Типизированная команда чтения: возвращает DTO данных, а не патчи. */
export async function readCommand<T>(name: string, args?: Record<string, unknown>): Promise<T> {
	if (isTauri()) {
		return (await (await loadTauri()).invoke(name, args)) as T;
	}
	return (await mockRead(name, args)) as T;
}

/** Записывает свойства окна (запись свойств окна из интерфейса). */
export async function patch(partial: Patches): Promise<void> {
	applyPatches(partial);
	try {
		const payload = $state.snapshot(partial) as Patches;
		const patches = isTauri()
			? await (await loadTauri()).invoke('state_set', { patches: payload })
			: await mockInvoke('state_set', { patches: payload });
		applyPatches(patches as Patches);
	} catch (e) {
		reportError('state_set', e);
	}
}

/** Записывает одно свойство. */
export function patchOne<K extends keyof AppState>(key: K, value: AppState[K]) {
	void patch({ [key]: value } as Patches);
}

/** Первая загрузка: полное состояние и подписка на фоновые изменения. */
export async function bootstrap(): Promise<void> {
	try {
		if (isTauri()) {
			const t = await loadTauri();
			await t.listen('state:patch', (event) => applyPatches(event.payload));
			applyPatches((await t.invoke('state_full')) as AppState);
		} else {
			mockSubscribe((p) => applyPatches(p));
			applyPatches(await mockStateFull());
		}
	} catch (e) {
		reportError('state_full', e);
	} finally {
		app.ready = true;
	}
}
