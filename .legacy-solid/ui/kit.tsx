// Общие элементы интерфейса: кнопки, поля, комбобоксы, календарь, калькулятор.
// Повторяют компоненты ui/forms.slint, ui/calendar.slint, ui/calc.slint, ui/flags.slint.

import { For, Show, createMemo, createSignal, onCleanup, onMount } from 'solid-js';
import { Portal } from 'solid-js/web';
import type { ComboItem, FlagItem } from '../generated/types';

/** Обычная кнопка формы. */
export function Btn(props: {
  text: string;
  primary?: boolean;
  enabled?: boolean;
  onClick?: () => void;
  class?: string;
  title?: string;
}) {
  return (
    <button
      class={`btn${props.primary ? ' primary' : ''}${props.class ? ` ${props.class}` : ''}`}
      disabled={props.enabled === false}
      title={props.title}
      onClick={() => props.onClick?.()}
    >
      {props.text}
    </button>
  );
}

/** Поле ввода с подписью. */
export function Field(props: {
  label: string;
  value: string;
  onEdit: (v: string) => void;
  width?: number;
  enabled?: boolean;
  placeholder?: string;
  mono?: boolean;
}) {
  return (
    <>
      <div class="field-label">{props.label}</div>
      <input
        class="input"
        style={props.width ? { width: `${props.width}px`, flex: '0 0 auto' } : undefined}
        value={props.value ?? ''}
        disabled={props.enabled === false}
        placeholder={props.placeholder}
        onInput={(e) => props.onEdit(e.currentTarget.value)}
      />
    </>
  );
}

/** Флажок. */
export function Check(props: { text?: string; checked: boolean; onToggle: (v: boolean) => void }) {
  return (
    <label class="check">
      <input
        type="checkbox"
        checked={props.checked}
        onChange={(e) => props.onToggle(e.currentTarget.checked)}
      />
      <span>{props.text}</span>
    </label>
  );
}

/** Группа радиокнопок. */
export function Radios<T extends string | number>(props: {
  items: { id: T; text: string }[];
  value: T;
  onPick: (id: T) => void;
}) {
  return (
    <div style={{ display: 'flex', 'flex-direction': 'column', gap: '2px' }}>
      <For each={props.items}>
        {(item) => (
          <label class="radio">
            <input
              type="radio"
              checked={props.value === item.id}
              onChange={() => props.onPick(item.id)}
            />
            <span>{item.text}</span>
          </label>
        )}
      </For>
    </div>
  );
}

/** Выпадающий список на ComboItem: показывает элемент по индексу. */
export function Combo(props: {
  items: ComboItem[];
  index: number;
  onPick: (index: number, item: ComboItem) => void;
  enabled?: boolean;
  width?: number | string;
}) {
  const [open, setOpen] = createSignal(false);
  const [pos, setPos] = createSignal({ x: 0, y: 0, w: 0 });
  let box!: HTMLDivElement;

  const shown = createMemo(() => {
    const list = props.items ?? [];
    const i = props.index;
    return i >= 0 && i < list.length ? list[i].text : '';
  });

  const toggle = () => {
    const r = box.getBoundingClientRect();
    setPos({ x: r.left, y: r.bottom + 2, w: r.width });
    setOpen(!open());
  };

  const close = () => {
    setOpen(false);
    document.removeEventListener('mousedown', onDocDown, true);
  };
  const onDocDown = (e: MouseEvent) => {
    if (box.contains(e.target as Node)) return;
    const list = document.querySelector('.combo-list');
    if (list && list.contains(e.target as Node)) return;
    close();
  };
  const onKey = (e: KeyboardEvent) => {
    if (e.key === 'Escape') close();
  };

  const openList = () => {
    setOpen(true);
    document.addEventListener('mousedown', onDocDown, true);
    document.addEventListener('keydown', onKey);
  };

  const pick = (i: number, item: ComboItem) => {
    props.onPick(i, item);
    close();
  };

  return (
    <>
      <div
        ref={box}
        class={`combo${open() ? ' open' : ''}${props.enabled === false ? ' disabled' : ''}`}
        style={
          props.width
            ? { width: typeof props.width === 'number' ? `${props.width}px` : props.width, flex: '0 0 auto' }
            : undefined
        }
        onClick={() => (props.enabled === false ? undefined : open() ? close() : openList())}
      >
        <span class="value">{shown()}</span>
        <span class="chev">▾</span>
      </div>
      <Show when={open()}>
        <Portal>
          <div
            class="combo-list"
            style={{
              left: `${pos().x}px`,
              top: `${pos().y}px`,
              width: `${Math.max(pos().w, 140)}px`,
            }}
            onMouseDown={(e) => e.stopPropagation()}
          >
            <For each={props.items}>
              {(item, i) => (
                <button
                  type="button"
                  class={`combo-item${i() === props.index ? ' current' : ''}`}
                  onClick={() => pick(i(), item)}
                >
                  {item.text}
                </button>
              )}
            </For>
          </div>
        </Portal>
      </Show>
    </>
  );
}

const MONTHS = [
  'Январь', 'Февраль', 'Март', 'Апрель', 'Май', 'Июнь',
  'Июль', 'Август', 'Сентябрь', 'Октябрь', 'Ноябрь', 'Декабрь',
];
const MONTHS_SHORT = ['Янв', 'Фев', 'Мар', 'Апр', 'Май', 'Июн', 'Июл', 'Авг', 'Сен', 'Окт', 'Ноя', 'Дек'];
const WEEK = ['Пн', 'Вт', 'Ср', 'Чт', 'Пт', 'Сб', 'Вс'];

/** Календарь на месяц: подписи дней приходят из бэкенда (42 строки). */
export function Calendar(props: {
  year: number;
  month: number;
  cells: string[];
  todayIdx: number;
  onDay: (idx: number) => void;
  onPrev: () => void;
  onNext: () => void;
  onPeriod: (y: number, m: number) => void;
}) {
  const [monthsOpen, setMonthsOpen] = createSignal(false);
  const cellAt = (i: number) => props.cells?.[i] ?? '';

  return (
    <div class="calendar">
      <div class="cal-head">
        <button class="cal-arrow" onClick={() => { setMonthsOpen(false); props.onPrev(); }}>◀</button>
        <div class="cal-month" onClick={() => setMonthsOpen(!monthsOpen())}>
          {MONTHS[Math.min(11, Math.max(0, props.month - 1))]} ▾
        </div>
        <button class="cal-arrow" onClick={() => { setMonthsOpen(false); props.onNext(); }}>▶</button>
      </div>
      <div class="cal-head">
        <button class="cal-arrow" onClick={() => { setMonthsOpen(false); props.onPeriod(props.year - 1, props.month); }}>◀</button>
        <div class="cal-year">{props.year}</div>
        <button class="cal-arrow" onClick={() => { setMonthsOpen(false); props.onPeriod(props.year + 1, props.month); }}>▶</button>
      </div>
      <div class="cal-grid">
        <For each={WEEK}>{(w) => <div class="cal-week">{w}</div>}</For>
        <For each={Array.from({ length: 42 }, (_, i) => i)}>
          {(i) => (
            <div
              class={`cal-day${i === props.todayIdx ? ' current' : ''}`}
              onClick={() => { setMonthsOpen(false); props.onDay(i); }}
            >
              {cellAt(i)}
            </div>
          )}
        </For>
      </div>
      <Show when={monthsOpen()}>
        <div class="cal-months">
          <For each={MONTHS_SHORT}>
            {(m, i) => (
              <div
                class={props.month === i() + 1 ? 'current' : ''}
                onClick={() => { setMonthsOpen(false); props.onPeriod(props.year, i() + 1); }}
              >
                {m}
              </div>
            )}
          </For>
        </div>
      </Show>
    </div>
  );
}

const PAD_ROWS: { label: string; key: string; accent?: boolean }[][] = [
  [
    { label: 'C', key: 'C', accent: true },
    { label: 'CE', key: 'CE', accent: true },
    { label: '%', key: '%' },
    { label: '÷', key: '/', accent: true },
  ],
  [
    { label: '7', key: '7' },
    { label: '8', key: '8' },
    { label: '9', key: '9' },
    { label: '×', key: '*', accent: true },
  ],
  [
    { label: '4', key: '4' },
    { label: '5', key: '5' },
    { label: '6', key: '6' },
    { label: '−', key: '-', accent: true },
  ],
  [
    { label: '1', key: '1' },
    { label: '2', key: '2' },
    { label: '3', key: '3' },
    { label: '+', key: '+', accent: true },
  ],
  [
    { label: '±', key: '+/-' },
    { label: '0', key: '0' },
    { label: '.', key: '.' },
    { label: '=', key: '=', accent: true },
  ],
];

/** Клавиатура калькулятора 4×5. */
export function CalcPad(props: { onKey: (k: string) => void }) {
  return (
    <div class="pad">
      <For each={PAD_ROWS.flat()}>
        {(k) => (
          <button class={k.accent ? 'accent' : ''} onClick={() => props.onKey(k.key)}>
            {k.label}
          </button>
        )}
      </For>
    </div>
  );
}

/** Всплывающий калькулятор со строкой выражения и кнопкой «Применить». */
export function Calculator(props: { expr: string; onKey: (k: string) => void; onAccept: () => void }) {
  return (
    <div class="calc">
      <div class="calc-expr">{props.expr}</div>
      <CalcPad onKey={props.onKey} />
      <button class="btn" onClick={() => props.onAccept()}>
        Применить
      </button>
    </div>
  );
}

const FLAG_COLORS = [
  '#3D5A80', '#EE6C4D', '#1E8E3E', '#D93025', '#8E6CB7', '#2A9D8F',
  '#E0A800', '#5C6BC0', '#C05F6B', '#7F8C8D', '#A5BE00', '#4D6BF6',
];
const FLAG_GLYPHS = ['✓', '?', '!', '▲', '△', '■', '◆', '⚑', '−', '+', '□', '✱'];

/** Цвет значка метки по индексу палитры (0 — без цвета). */
export function flagColor(color: number): string {
  return color >= 1 && color <= 12 ? FLAG_COLORS[color - 1] : 'var(--text)';
}

/** Глиф значка метки. */
export function FlagGlyph(props: { icon: number; color: number; size?: number }) {
  return (
    <span
      class="flag"
      style={{
        color: flagColor(props.color),
        'font-size': `${props.size ?? 12}px`,
        width: props.size ? `${props.size}px` : undefined,
      }}
    >
      {FLAG_GLYPHS[props.icon] ?? '✱'}
    </span>
  );
}

/** Строка выбора метки: значок + флажок с названием. */
export function FlagCheckRow(props: { item: FlagItem; checked: boolean; onToggle: (v: boolean) => void }) {
  return (
    <div class="rowflex" style={{ height: '26px' }}>
      <FlagGlyph icon={props.item.icon} color={props.item.color} size={13} />
      <Check text={props.item.name} checked={props.checked} onToggle={props.onToggle} />
    </div>
  );
}

/** Модальный диалог с затемнением. */
export function Dialog(props: {
  width: number;
  height?: number;
  title?: string;
  children: unknown;
  footer?: unknown;
  onScrim?: () => void;
}) {
  return (
    <div class="overlay" onMouseDown={(e) => e.target === e.currentTarget && props.onScrim?.()}>
      <div class="dialog" style={{ width: `${props.width}px`, height: props.height ? `${props.height}px` : undefined }}>
        <div class="dialog-inner" style={{ 'min-height': '0' }}>
          <Show when={props.title}>
            <div class="dialog-title">{props.title}</div>
            <div class="hr" />
          </Show>
          <div class="dialog-body">{props.children as never}</div>
          <Show when={props.footer}>
            <div class="dialog-footer">{props.footer as never}</div>
          </Show>
        </div>
      </div>
    </div>
  );
}

/** Вкладки (для настроек и свойств операции). */
export function TabStrip(props: {
  tabs: { id: number; title: string; visible?: boolean }[];
  active: number;
  onSelect: (id: number) => void;
  showIcons?: boolean;
}) {
  return (
    <div class="settings-tabs">
      <For each={props.tabs.filter((t) => t.visible !== false)}>
        {(t) => (
          <div class={`tab${props.active === t.id ? ' selected' : ''}`} onClick={() => props.onSelect(t.id)}>
            <Show when={props.showIcons}>
              <span class="dot" />
            </Show>
            {t.title}
          </div>
        )}
      </For>
    </div>
  );
}

/** Список строк с выделением (левая колонка настроек). */
export function ListBox(props: { items: { text?: string; name?: string }[]; selected: number; onSelect: (i: number) => void; height?: number }) {
  return (
    <div class="listbox" style={props.height ? { height: `${props.height}px` } : { flex: '1', 'min-height': '0' }}>
      <For each={props.items}>
        {(item, i) => (
          <button
            type="button"
            class={`listrow${i() === props.selected ? ' selected' : ''}`}
            onClick={() => props.onSelect(i())}
          >
            {item.text ?? item.name ?? ''}
          </button>
        )}
      </For>
    </div>
  );
}

/** Прокручиваемый список с виртуализацией для больших наборов строк. */
export function VirtualList<T>(props: {
  items: T[];
  rowHeight: number;
  render: (item: T, index: number) => unknown;
}) {
  const [scrollTop, setScrollTop] = createSignal(0);
  const [height, setHeight] = createSignal(400);
  let container!: HTMLDivElement;

  onMount(() => {
    const ro = new ResizeObserver(() => setHeight(container.clientHeight));
    ro.observe(container);
    setHeight(container.clientHeight);
    onCleanup(() => ro.disconnect());
  });

  const start = createMemo(() => Math.max(0, Math.floor(scrollTop() / props.rowHeight) - 4));
  const end = createMemo(() =>
    Math.min(props.items.length, Math.ceil((scrollTop() + height()) / props.rowHeight) + 4),
  );

  return (
    <div
      ref={container}
      style={{ flex: '1', 'min-height': '0', overflow: 'auto', position: 'relative' }}
      onScroll={(e) => setScrollTop(e.currentTarget.scrollTop)}
    >
      <div style={{ height: `${props.items.length * props.rowHeight}px`, position: 'relative' }}>
        <For each={props.items.slice(start(), end())}>
          {(item, i) => (
            <div
              style={{
                position: 'absolute',
                left: '0',
                right: '0',
                top: `${(start() + i()) * props.rowHeight}px`,
                height: `${props.rowHeight}px`,
              }}
            >
              {props.render(item, start() + i()) as never}
            </div>
          )}
        </For>
      </div>
    </div>
  );
}
