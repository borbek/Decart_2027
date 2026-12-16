// Панель вкладок-закладок (перенос ui/tabs.slint).

import { For, Show, createSignal } from 'solid-js';
import type { TabInfo } from '../generated/types';
import { send, state } from '../state';

const CTX = [
  { id: 'delete', title: 'Удалить' },
  { id: 'add', title: 'Добавить' },
  { id: 'group', title: 'Добавить в группу…' },
  { id: 'delete-marked', title: 'Удалить выделенные' },
  { id: 'group-marked', title: 'Поместить в группу выделенные…' },
  { id: 'toggle-debts', title: 'Долги/Ссуды (показать/скрыть)' },
  { id: 'toggle-visible', title: 'Показать/скрыть закладку' },
];

export function TabBar() {
  const [ctx, setCtx] = createSignal<{ idx: number; x: number; y: number } | null>(null);
  const [drag, setDrag] = createSignal<{ idx: number; x: number } | null>(null);

  const tabs = () => (state.tabs ?? []) as TabInfo[];

  const select = (idx: number, ctrl: boolean) => {
    if (ctrl) void send('on_tab_ctrl_clicked', { idx });
    else void send('on_tab_selected', { idx });
  };

  const onPointerDown = (e: PointerEvent, idx: number) => {
    if (!e.ctrlKey) return;
    const startX = e.clientX;
    const move = (ev: PointerEvent) => setDrag({ idx, x: ev.clientX });
    const up = (ev: PointerEvent) => {
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
      if (Math.abs(ev.clientX - startX) > 4) {
        void send('on_tab_drag_drop', { idx, x: ev.clientX });
      }
      setDrag(null);
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
  };

  return (
    <div class="tabbar">
      <For each={tabs()}>
        {(t, i) => (
          <Show when={t.visible !== false}>
            <button
              type="button"
              class={`tab${t.isSelected ? ' selected' : ''}${t.marked ? ' marked' : ''}`}
              style={{ opacity: drag()?.idx === i() ? '0.6' : '1' }}
              title={t.subtitle}
              onPointerDown={(e) => onPointerDown(e, i())}
              onClick={(e) => select(i(), e.ctrlKey)}
              onContextMenu={(e) => {
                e.preventDefault();
                setCtx({ idx: i(), x: e.clientX, y: e.clientY });
              }}
            >
              <Show when={state.viewTabIcons}>
                <Show when={t.icon >= 0} fallback={<span class="dot" />}>
                  <span
                    class="dot"
                    style={{
                      background: t.isSelected ? 'var(--primary)' : 'var(--accent)',
                      opacity: t.icon >= 0 ? '1' : '0.6',
                    }}
                  />
                </Show>
              </Show>
              <span>{t.title}</span>
              <Show when={t.isBookmark && t.icon < 2}>
                <span
                  class="close"
                  onClick={(e) => {
                    e.stopPropagation();
                    void send('on_tab_close', { idx: i() });
                  }}
                >
                  ×
                </span>
              </Show>
            </button>
          </Show>
        )}
      </For>
      <button class="tab-add" onClick={() => void send('on_tab_add')}>
        +
      </button>

      <Show when={ctx()}>
        <div class="overlay" style={{ background: 'transparent' }} onMouseDown={() => setCtx(null)}>
          <div
            class="menu-popup"
            style={{ position: 'fixed', left: `${ctx()!.x}px`, top: `${ctx()!.y}px` }}
            onMouseDown={(e) => e.stopPropagation()}
          >
            <For each={CTX}>
              {(item) => (
                <div
                  class="menu-item"
                  onClick={() => {
                    const c = ctx()!;
                    setCtx(null);
                    void send('on_tab_context', { idx: c.idx, action: item.id });
                  }}
                >
                  {item.title}
                </div>
              )}
            </For>
          </div>
        </div>
      </Show>
    </div>
  );
}

/** Строка состояния внизу окна (перенос ui/info.slint). */
export function InfoPanel() {
  return (
    <div class="infobar">
      <span class="muted">База: {state.dbTitle}</span>
      <span class="spacer" />
      <span class="balance">Баланс: {state.status?.balance ?? ''}</span>
      <span>{state.status?.currency ?? ''}</span>
      <span style={{ width: '1px', height: '14px', background: 'var(--border)' }} />
      <span class="muted">ФИЛЬТР</span>
      <div class="filter-box">{state.status?.filter ?? ''}</div>
    </div>
  );
}
