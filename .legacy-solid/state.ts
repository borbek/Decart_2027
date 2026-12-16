// Состояние интерфейса: свойства окна, приходящие из бэкенда.
//
// Бэкенд повторяет модель свойств Slint: после каждого сигнала возвращает
// только изменившиеся свойства, а фоновые операции присылают их событием
// `state:patch`. Здесь они накапливаются в едином хранилище SolidJS.

import { createSignal } from 'solid-js';
import { createStore } from 'solid-js/store';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type { AppState, Patches } from './generated/types';
import { initialState } from './generated/api';

/** Свойства окна. */
export const [state, setState] = createStore<AppState>(initialState);

/** Готовность: полное состояние получено при запуске. */
export const [ready, setReady] = createSignal(false);

/** Последнее сообщение об ошибке вызова команды. */
export const [lastError, setLastError] = createSignal<string | null>(null);

/** Накладывает патчи бэкенда на состояние. */
export function applyPatches(patches: Patches | null | undefined) {
  if (!patches) return;
  for (const [key, value] of Object.entries(patches)) {
    if (value === undefined) continue;
    setState(key as keyof AppState, value as never);
  }
}

/** Отправляет сигнал интерфейса и применяет ответ. */
export async function send(name: string, args?: Record<string, unknown>): Promise<void> {
  try {
    applyPatches(await invoke<Patches>(name, args));
  } catch (e) {
    reportError(name, e);
  }
}

/** Записывает свойства окна (двусторонняя привязка, как в Slint). */
export async function patch(partial: Patches): Promise<void> {
  applyPatches(partial);
  try {
    applyPatches(await invoke<Patches>('state_set', { patches: partial }));
  } catch (e) {
    reportError('state_set', e);
  }
}

/** Записывает одно свойство. */
export function patchOne<K extends keyof AppState>(key: K, value: AppState[K]) {
  void patch({ [key]: value } as Patches);
}

function reportError(name: string, e: unknown) {
  const text = e instanceof Error ? e.message : String(e);
  console.error(`[${name}]`, e);
  setLastError(`${name}: ${text}`);
}

/** Первая загрузка: полное состояние и подписка на фоновые изменения. */
export async function bootstrap(): Promise<void> {
  try {
    await listen<Patches>('state:patch', (event) => applyPatches(event.payload));
    const full = await invoke<AppState>('state_full');
    setState(full);
    setReady(true);
  } catch (e) {
    reportError('state_full', e);
    setReady(true);
  }
}

/** Ошибка "занято" от бэкенда: ожидание завершения операции. */
export function clearError() {
  setLastError(null);
}
