// Строка меню и выпадающее меню (перенос ui/menu.slint).

import { For, Show, createMemo, createSignal } from 'solid-js';
import type { MenuAction } from '../generated/types';
import { send, state } from '../state';

const LABELS: { id: string; label: string }[] = [
  { id: 'file', label: 'Документ' },
  { id: 'edit', label: 'Правка' },
  { id: 'view', label: 'Вид' },
  { id: 'conf', label: 'Настройка' },
  { id: 'bookmarks', label: 'Закладки' },
  { id: 'ops', label: 'Операции' },
  { id: 'report', label: 'Отчеты' },
  { id: 'internet', label: 'Интернет' },
  { id: 'help', label: '?' },
];

export function MenuBar() {
  const [openId, setOpenId] = createSignal('');
  const [subOpen, setSubOpen] = createSignal(false);
  const [pos, setPos] = createSignal({ x: 0, y: 0 });
  const [subY, setSubY] = createSignal(0);
  let bar!: HTMLDivElement;

  const items = createMemo(() => (state.menuActions ?? []) as MenuAction[]);
  const subItems = createMemo(() => (state.submenuActions ?? []) as MenuAction[]);

  const rectOf = (id: string) => {
    const el = bar.querySelector<HTMLElement>(`[data-menu="${id}"]`);
    if (!el) return { x: 4, y: 30 };
    const r = el.getBoundingClientRect();
    const base = bar.getBoundingClientRect();
    return { x: r.left - base.left, y: r.bottom - base.top };
  };

  const open = (id: string) => {
    setOpenId(id);
    setSubOpen(false);
    setPos(rectOf(id));
    void send('on_menu_action', { menu: '_open', action: id });
  };

  const close = () => {
    setOpenId('');
    setSubOpen(false);
  };

  const clickLabel = (id: string) => (openId() === id ? close() : open(id));
  const hoverLabel = (id: string) => {
    if (openId() && openId() !== id) open(id);
  };

  const clickAction = (menu: string, action: string) => {
    void send('on_menu_action', { menu, action });
    if (openId() !== 'view') close();
    else void send('on_menu_action', { menu: '_open', action: 'view' });
  };

  const hoverItem = (act: MenuAction, y: number) => {
    if (act.submenu) {
      setSubY(y);
      setSubOpen(true);
      void send('on_menu_action', { menu: '_subopen', action: act.submenu });
    } else {
      setSubOpen(false);
    }
  };

  return (
    <div class="menubar" ref={bar}>
      <For each={LABELS}>
        {(m) => (
          <button
            type="button"
            class={`menu-label${openId() === m.id ? ' open' : ''}`}
            data-menu={m.id}
            onClick={() => clickLabel(m.id)}
            onMouseEnter={() => hoverLabel(m.id)}
          >
            {m.label}
          </button>
        )}
      </For>

      <Show when={openId()}>
        <div class="menu-scrim" onMouseDown={() => close()} />
        <div
          class="menu-popup"
          style={{ left: `${pos().x}px`, top: `${pos().y}px` }}
          onMouseDown={(e) => e.stopPropagation()}
        >
          <For each={items()}>
            {(act, i) => (
              <Show when={act.visible !== false}>
                <Show
                  when={!act.separator}
                  fallback={<div class="menu-sep" />}
                >
                  <button
                    type="button"
                    class={`menu-item${act.enabled ? '' : ' disabled'}`}
                    onMouseEnter={() => hoverItem(act, i() * 28)}
                    onClick={() => (act.submenu ? hoverItem(act, i() * 28) : clickAction(act.menu, act.id))}
                  >
                    <span>{act.title}</span>
                    <span class="grow" />
                    <span class="check">{act.checked ? '✓' : ''}</span>
                    <span class="arrow">{act.submenu ? '▸' : ''}</span>
                  </button>
                </Show>
              </Show>
            )}
          </For>
        </div>

        <Show when={subOpen() && subItems().length > 0}>
          <div
            class="menu-popup"
            style={{ left: `${pos().x + 228}px`, top: `${pos().y + 3 + subY()}px` }}
            onMouseDown={(e) => e.stopPropagation()}
          >
            <For each={subItems()}>
              {(act) => (
                <Show when={act.visible !== false}>
                  <Show when={!act.separator} fallback={<div class="menu-sep" />}>
                    <button
                      type="button"
                      class={`menu-item${act.enabled ? '' : ' disabled'}`}
                      onClick={() => clickAction(act.menu, act.id)}
                    >
                      <span>{act.title}</span>
                      <span class="grow" />
                      <span class="check">{act.checked ? '✓' : ''}</span>
                    </button>
                  </Show>
                </Show>
              )}
            </For>
          </div>
        </Show>
      </Show>
    </div>
  );
}
