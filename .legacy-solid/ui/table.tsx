// Таблица операций (перенос ui/table.slint): колонки, инлайн-правка,
// календарь и калькулятор ячеек, попап меток, изменение ширины колонок.

import { For, Show, createMemo, createSignal, onCleanup, onMount } from 'solid-js';
import { Portal } from 'solid-js/web';
import type { FlagItem, OperationRow } from '../generated/types';
import { patch, patchOne, send, state } from '../state';
import { Calendar, Calculator, FlagGlyph, Combo, Check } from './kit';

type ColDef = {
  key: string;
  col: number;
  title: string;
  width: number;
  visible: () => boolean;
  right?: boolean;
};

const ROW_H = 27;

export function OpsTable() {
  const [widths, setWidths] = createSignal<number[]>([92, 110, 120, 170, 110, 110, 92, 92, 62, 92, 92, 90, 140]);
  const [scrollTop, setScrollTop] = createSignal(0);
  const [viewH, setViewH] = createSignal(420);
  const [colMenu, setColMenu] = createSignal<{ x: number; y: number } | null>(null);
  const [popup, setPopup] = createSignal<null | { kind: 'calc-expense' | 'calc-income' | 'flags'; row: number; x: number; y: number }>(null);
  const [dateAnchor, setDateAnchor] = createSignal<{ x: number; y: number } | null>(null);

  let body!: HTMLDivElement;

  onMount(() => {
    const ro = new ResizeObserver(() => setViewH(body.clientHeight));
    ro.observe(body);
    setViewH(body.clientHeight);
    onCleanup(() => ro.disconnect());
  });

  const cols = createMemo<ColDef[]>(() => [
    { key: 'date', col: 0, title: 'Дата', width: widths()[0], visible: () => state.tableColDate },
    { key: 'account', col: 10, title: 'Счет/Карта', width: widths()[1], visible: () => state.tableColAccount },
    { key: 'category', col: 1, title: 'Категория', width: widths()[2], visible: () => state.tableColCategory },
    { key: 'contents', col: 2, title: 'Содержание', width: widths()[3], visible: () => state.tableColContents },
    { key: 'address', col: 3, title: 'Адресат', width: widths()[4], visible: () => state.tableColAddress },
    { key: 'destination', col: 4, title: 'Назначение', width: widths()[5], visible: () => state.tableColDestination },
    { key: 'expense', col: 5, title: 'Расход', width: widths()[6], visible: () => state.tableColExpense, right: true },
    { key: 'income', col: 6, title: 'Приход', width: widths()[7], visible: () => state.tableColIncome, right: true },
    { key: 'currency', col: 11, title: 'Валюта', width: widths()[8], visible: () => state.tableColCurrency },
    { key: 'rub', col: 12, title: 'Рубли', width: widths()[9], visible: () => state.tableColRub, right: true },
    { key: 'balance', col: 7, title: 'Баланс', width: widths()[10], visible: () => state.tableColBalance, right: true },
    { key: 'flags', col: 8, title: 'Метки', width: widths()[11], visible: () => state.tableColFlags },
    { key: 'notes', col: 9, title: 'Примечание', width: widths()[12], visible: () => state.tableColNotes },
  ]);

  const visibleCols = () => cols().filter((c) => c.visible());
  const totalWidth = () => 30 + visibleCols().reduce((s, c) => s + c.width, 0);

  const rows = () => (state.ops ?? []) as OperationRow[];

  const start = createMemo(() => Math.max(0, Math.floor(scrollTop() / ROW_H) - 6));
  const end = createMemo(() => Math.min(rows().length, Math.ceil((scrollTop() + viewH()) / ROW_H) + 6));

  // Прокрутка к новой операции (op-ensure-row).
  onMount(() => {
    const timer = setInterval(() => {
      const idx = state.opEnsureRow;
      if (idx >= 0 && body) {
        const top = idx * ROW_H;
        if (top < body.scrollTop || top + ROW_H > body.scrollTop + body.clientHeight) {
          body.scrollTop = Math.max(0, top - body.clientHeight / 2);
        }
        void patchOne('opEnsureRow', -1);
      }
    }, 120);
    onCleanup(() => clearInterval(timer));
  });

  const cellPos = (e: MouseEvent) => {
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
    return { x: r.left, y: r.bottom + 2 };
  };

  const clickCell = (row: number, col: number, e?: MouseEvent) => {
    const pos = e ? cellPos(e) : { x: 40, y: 40 };
    void send('on_cell_clicked', { row, col });
    if (col === 8) setPopup({ kind: 'flags', row, ...pos });
  };

  const openCalendar = (row: number, e: MouseEvent) => {
    const pos = cellPos(e);
    void send('on_tcal_open', { row });
    setDateAnchor(pos);
  };

  const openCalc = (row: number, col: number, e: MouseEvent) => {
    const pos = cellPos(e);
    void send('on_tcalc_open', { row, col });
    setPopup({ kind: col === 5 ? 'calc-expense' : 'calc-income', row, x: pos.x, y: pos.y });
  };

  const commit = (row: number, col: number, val: string) => {
    setPopup(null);
    void send('on_cell_committed', { row, col, val });
  };

  const resizeStart = (idx: number) => (e: PointerEvent) => {
    e.preventDefault();
    e.stopPropagation();
    const startX = e.clientX;
    const startW = widths()[idx];
    const move = (ev: PointerEvent) => {
      const next = [...widths()];
      next[idx] = Math.max(40, startW + ev.clientX - startX);
      setWidths(next);
    };
    const up = () => {
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
  };

  return (
    <div class="table" style={{ position: 'relative' }}>
      <div class="thead" onContextMenu={(e) => { e.preventDefault(); setColMenu({ x: e.clientX, y: e.clientY }); }}>
        <div class="th-mark" onClick={() => void send('on_header_clicked', { col: 0 })} />
        <For each={cols()}>
          {(c, i) => (
            <Show when={c.visible()}>
              <div
                class="th"
                style={{ width: `${c.width}px`, 'justify-content': c.right ? 'flex-end' : undefined }}
                onClick={() => void send('on_header_clicked', { col: c.col })}
              >
                <span style={{ overflow: 'hidden', 'text-overflow': 'ellipsis' }}>{c.title}</span>
                <span class="arrow">{state.sortArrows?.[c.col] ?? ''}</span>
                <span class="resize" onPointerDown={resizeStart(i())} onClick={(e) => e.stopPropagation()} />
              </div>
            </Show>
          )}
        </For>
      </div>

      <div
        class="tbody"
        ref={body}
        onScroll={(e) => setScrollTop(e.currentTarget.scrollTop)}
      >
        <div class="tbody-inner" style={{ height: `${rows().length * ROW_H}px`, width: `${totalWidth()}px` }}>
          <For each={rows().slice(start(), end())}>
            {(r, i) => (
              <RowCard
                row={r}
                index={start() + i()}
                cols={visibleCols()}
                stripe={state.viewStripes && (start() + i()) % 2 === 1}
                onClickCell={clickCell}
                onOpenCalendar={openCalendar}
                onOpenCalc={openCalc}
                onCommit={commit}
                totalWidth={totalWidth()}
              />
            )}
          </For>
        </div>
      </div>

      {/* Календарь ячейки «Дата»: видимостью управляет бэкенд (tcal-visible) */}
      <Show when={state.tcalVisible && dateAnchor()}>
        <Portal>
          <div class="overlay" style={{ background: 'transparent' }} onMouseDown={() => { void send('on_tcal_close'); setDateAnchor(null); }}>
            <div
              class="popup"
              style={{ left: `${Math.min(dateAnchor()!.x, window.innerWidth - 320)}px`, top: `${Math.min(dateAnchor()!.y, window.innerHeight - 300)}px` }}
              onMouseDown={(e) => e.stopPropagation()}
            >
              <Calendar
                year={state.tcalYear}
                month={state.tcalMonth}
                cells={state.tcalCells as string[]}
                todayIdx={state.tcalToday}
                onDay={(idx) => void send('on_tcal_day', { idx })}
                onPrev={() => void send('on_tcal_prev')}
                onNext={() => void send('on_tcal_next')}
                onPeriod={(y, m) => void send('on_tcal_period', { y, m })}
              />
            </div>
          </div>
        </Portal>
      </Show>

      {/* Попапы ячеек */}
      <Show when={popup()}>
        {(p) => (
          <Portal>
            <div class="overlay" style={{ background: 'transparent' }} onMouseDown={() => setPopup(null)}>
            <div class="popup" style={{ left: `${Math.min(p().x, window.innerWidth - 320)}px`, top: `${Math.min(p().y, window.innerHeight - 320)}px` }}>
              <Show when={p().kind === 'calc-expense' || p().kind === 'calc-income'}>
                <div onMouseDown={(e) => e.stopPropagation()}>
                  <Calculator
                    expr={state.tcalcExpr}
                    onKey={(k) => void send('on_tcalc_key', { k })}
                    onAccept={() => {
                      void send('on_tcalc_accept');
                      setPopup(null);
                    }}
                  />
                </div>
              </Show>
              <Show when={p().kind === 'flags'}>
                <div class="popup-panel" style={{ width: '240px' }} onMouseDown={(e) => e.stopPropagation()}>
                  <div style={{ display: 'flex', 'flex-direction': 'column', gap: '2px' }}>
                    <For each={state.flagItems as FlagItem[]}>
                      {(f, i) => (
                        <div class="rowflex" style={{ height: '26px' }}>
                          <FlagGlyph icon={f.icon} color={f.color} size={13} />
                          <Check
                            text={f.name}
                            checked={!!state.opTableFlagsChecked?.[i()]}
                            onToggle={(v) => void send('on_op_table_flag_toggled', { idx: i(), val: v })}
                          />
                        </div>
                      )}
                    </For>
                  </div>
                  <div class="hr" style={{ margin: '6px 0' }} />
                  <div class="rowflex" style={{ gap: '6px' }}>
                    <button class="btn primary" onClick={() => { void send('on_op_table_flag_save'); setPopup(null); }}>
                      Сохранить
                    </button>
                    <button class="btn" onClick={() => setPopup(null)}>
                      Отмена
                    </button>
                  </div>
                </div>
              </Show>
            </div>
            </div>
          </Portal>
        )}
      </Show>

      {/* Меню колонок (правая кнопка по шапке) */}
      <Show when={colMenu()}>
        <Portal>
          <div class="overlay" style={{ background: 'transparent' }} onMouseDown={() => setColMenu(null)}>
            <div
              class="menu-popup"
              style={{ position: 'fixed', left: `${colMenu()!.x}px`, top: `${colMenu()!.y}px` }}
              onMouseDown={(e) => e.stopPropagation()}
            >
              <For each={COL_MENU}>
                {(item) => (
                  <div
                    class="menu-item"
                    onClick={() => {
                      toggleCol(item.prop);
                      setColMenu(null);
                    }}
                  >
                    <span class="check">{state[item.prop] ? '✓' : ''}</span>
                    <span>{item.title}</span>
                  </div>
                )}
              </For>
            </div>
          </div>
        </Portal>
      </Show>
    </div>
  );
}

const COL_MENU = [
  { prop: 'tableColDate', title: 'Дата' },
  { prop: 'tableColAccount', title: 'Счет/Карта' },
  { prop: 'tableColCategory', title: 'Категория' },
  { prop: 'tableColContents', title: 'Содержание' },
  { prop: 'tableColAddress', title: 'Адресат' },
  { prop: 'tableColDestination', title: 'Назначение' },
  { prop: 'tableColExpense', title: 'Расход' },
  { prop: 'tableColIncome', title: 'Приход' },
  { prop: 'tableColCurrency', title: 'Валюта' },
  { prop: 'tableColRub', title: 'Рубли' },
  { prop: 'tableColBalance', title: 'Баланс' },
  { prop: 'tableColFlags', title: 'Метки' },
  { prop: 'tableColNotes', title: 'Примечание' },
] as const;

type ColProp = (typeof COL_MENU)[number]['prop'];

/** Переключает видимость колонки (свойство окна, как в Slint). */
function toggleCol(prop: ColProp) {
  void patchOne(prop, !(state as unknown as Record<string, boolean>)[prop] as never);
}

/** Строка таблицы: обычная, заголовок детализации или дочерняя операция. */
function RowCard(props: {
  row: OperationRow;
  index: number;
  cols: ColDef[];
  stripe: boolean;
  totalWidth: number;
  onClickCell: (row: number, col: number, e?: MouseEvent) => void;
  onOpenCalendar: (row: number, e: MouseEvent) => void;
  onOpenCalc: (row: number, col: number, e: MouseEvent) => void;
  onCommit: (row: number, col: number, val: string) => void;
}) {
  const isHead = () => props.row.detailRole === 1;
  const isChild = () => props.row.detailRole === 2;
  const isDebt = () => isHead() && (props.row.category === 'Долг' || props.row.category === 'Ссуда');
  const editable = () => !isHead() || isDebt();
  const editCol = () => (state.opEditRow === props.index ? state.opEditCol : -1);
  const r = () => props.row;

  const colVisible = (key: string) => props.cols.some((c) => c.key === key);
  const colWidth = (key: string) => props.cols.find((c) => c.key === key)?.width ?? 0;

  const select = () => void send('on_row_selected', { idx: props.index });

  return (
    <div
      class={`row${props.row.isSelected ? ' selected' : ''}${props.stripe && !props.row.isSelected ? ' stripe' : ''}`}
      style={{ top: `${props.index * ROW_H}px`, width: `${props.totalWidth}px` }}
    >
      {/* маркер: раскрытие детализации или флажок */}
      <div class="cell marker">
        <Show
          when={isHead()}
          fallback={
            <input
              type="checkbox"
              style={{ 'accent-color': 'var(--primary)', margin: '0' }}
              checked={r().isChecked}
              onClick={(e) => e.stopPropagation()}
              onChange={(e) => void send('on_row_toggled', { idx: props.index, checked: e.currentTarget.checked })}
            />
          }
        >
          <div class="plus" onClick={(e) => { e.stopPropagation(); void send('on_row_expand', { idx: props.index }); }}>
            {r().isExpanded ? '−' : '+'}
          </div>
        </Show>
      </div>

      {/* Дата */}
      <Show when={colVisible('date')}>
        <div
          class={`cell${editable() && editCol() === 0 ? ' editing' : ''}`}
          style={{ width: `${colWidth('date')}px` }}
          onClick={(e) => editable() && editCol() !== 0 && props.onClickCell(props.index, 0, e)}
        >
          <Show
            when={editable() && editCol() === 0}
            fallback={
              <span class="txt">{isChild() ? '' : r().date}</span>
            }
          >
            <CellInput
              value={r().date}
              onCommit={(v) => props.onCommit(props.index, 0, v)}
            />
            <button class="pick" onClick={(e) => { e.stopPropagation(); props.onOpenCalendar(props.index, e); }}>
              📅
            </button>
          </Show>
        </div>
      </Show>

      {/* Счет/Карта */}
      <Show when={colVisible('account')}>
        <div class="cell" style={{ width: `${colWidth('account')}px` }} onClick={select}>
          <span class="txt">{r().account}</span>
        </div>
      </Show>

      {/* Категория */}
      <Show when={colVisible('category')}>
        <div
          class="cell"
          style={{ width: `${colWidth('category')}px` }}
          onClick={(e) => editable() && editCol() !== 1 && props.onClickCell(props.index, 1, e)}
        >
          <Show
            when={editable() && editCol() === 1}
            fallback={
              <>
                <span class="txt" style={{ color: isHead() ? 'var(--primary)' : undefined }}>
                  {r().category}
                </span>
                <Show when={isHead()}>
                  <span
                    class="addbtn"
                    onClick={(e) => { e.stopPropagation(); void send('on_detail_add', { g: r().groupId }); }}
                  >
                    +
                  </span>
                </Show>
              </>
            }
          >
            <Combo
              items={state.categories as never}
              index={-1}
              onPick={(_i, item) => props.onCommit(props.index, 1, item.text)}
            />
          </Show>
        </div>
      </Show>

      {/* Содержание */}
      <Show when={colVisible('contents')}>
        <div class="cell" style={{ width: `${colWidth('contents')}px` }}>
          <Show
            when={editCol() === 2}
            fallback={
              <span
                class="txt"
                style={{ color: r().isUnconfirmed ? 'var(--muted)' : undefined }}
                onClick={(e) => { e.stopPropagation(); props.onClickCell(props.index, 2, e); }}
              >
                {r().contents}
              </span>
            }
          >
            <CellInput value={r().contents} onCommit={(v) => props.onCommit(props.index, 2, v)} />
          </Show>
        </div>
      </Show>

      {/* Адресат */}
      <Show when={colVisible('address')}>
        <div class="cell" style={{ width: `${colWidth('address')}px` }}>
          <Show
            when={editCol() === 3}
            fallback={
              <span class="txt" onClick={(e) => { e.stopPropagation(); props.onClickCell(props.index, 3, e); }}>
                {r().address}
              </span>
            }
          >
            <Combo
              items={state.addresses as never}
              index={-1}
              onPick={(_i, item) => props.onCommit(props.index, 3, item.text)}
            />
          </Show>
        </div>
      </Show>

      {/* Назначение */}
      <Show when={colVisible('destination')}>
        <div class="cell" style={{ width: `${colWidth('destination')}px` }}>
          <Show
            when={editCol() === 4}
            fallback={
              <span class="txt" onClick={(e) => { e.stopPropagation(); props.onClickCell(props.index, 4, e); }}>
                {r().destination}
              </span>
            }
          >
            <Combo
              items={state.destinations as never}
              index={-1}
              onPick={(_i, item) => props.onCommit(props.index, 4, item.text)}
            />
          </Show>
        </div>
      </Show>

      {/* Расход */}
      <Show when={colVisible('expense')}>
        <div
          class={`cell right${editable() && editCol() === 5 ? ' editing expense' : ''}`}
          style={{ width: `${colWidth('expense')}px` }}
        >
          <Show
            when={editable() && editCol() === 5}
            fallback={
              <span
                class="txt amount-expense"
                onClick={(e) => { e.stopPropagation(); editable() ? props.onClickCell(props.index, 5, e) : select(); }}
              >
                {r().expense}
              </span>
            }
          >
            <CellInput value={r().expense} numeric onCommit={(v) => props.onCommit(props.index, 5, v)} />
            <button class="pick" onClick={(e) => { e.stopPropagation(); props.onOpenCalc(props.index, 5, e); }}>
              🧮
            </button>
          </Show>
        </div>
      </Show>

      {/* Приход */}
      <Show when={colVisible('income')}>
        <div
          class={`cell right${editable() && editCol() === 6 ? ' editing' : ''}`}
          style={{ width: `${colWidth('income')}px` }}
        >
          <Show
            when={editable() && editCol() === 6}
            fallback={
              <span
                class="txt amount-income"
                onClick={(e) => { e.stopPropagation(); editable() ? props.onClickCell(props.index, 6, e) : select(); }}
              >
                {r().income}
              </span>
            }
          >
            <CellInput value={r().income} numeric onCommit={(v) => props.onCommit(props.index, 6, v)} />
            <button class="pick" onClick={(e) => { e.stopPropagation(); props.onOpenCalc(props.index, 6, e); }}>
              🧮
            </button>
          </Show>
        </div>
      </Show>

      {/* Валюта */}
      <Show when={colVisible('currency')}>
        <div class="cell" style={{ width: `${colWidth('currency')}px` }} onClick={select}>
          <span class="txt">{isChild() ? '' : r().currency}</span>
        </div>
      </Show>

      {/* Рубли */}
      <Show when={colVisible('rub')}>
        <div class="cell right" style={{ width: `${colWidth('rub')}px` }} onClick={select}>
          <span class="txt">{isChild() ? '' : r().rub}</span>
        </div>
      </Show>

      {/* Баланс */}
      <Show when={colVisible('balance')}>
        <div class="cell right" style={{ width: `${colWidth('balance')}px` }} onClick={select}>
          <span class="txt">{isChild() ? '' : r().balance}</span>
        </div>
      </Show>

      {/* Метки */}
      <Show when={colVisible('flags')}>
        <div
          class="cell"
          style={{ width: `${colWidth('flags')}px` }}
          onClick={(e) => editable() && props.onClickCell(props.index, 8, e)}
        >
          <div class="flag-glyphs">
            <For each={r().flagsList ?? []}>
              {(f, i) => (
                <Show when={i() < 8}>
                  <FlagGlyph icon={f.icon} color={f.color} size={11} />
                </Show>
              )}
            </For>
          </div>
        </div>
      </Show>

      {/* Примечание */}
      <Show when={colVisible('notes')}>
        <div class="cell" style={{ width: `${colWidth('notes')}px` }}>
          <Show
            when={editCol() === 9}
            fallback={
              <span class="txt muted" onClick={(e) => { e.stopPropagation(); props.onClickCell(props.index, 9, e); }}>
                {r().notes}
              </span>
            }
          >
            <CellInput value={r().notes} onCommit={(v) => props.onCommit(props.index, 9, v)} />
          </Show>
        </div>
      </Show>
    </div>
  );
}

/** Поле правки ячейки: подтверждение по Enter и по потере фокуса. */
function CellInput(props: { value: string; numeric?: boolean; onCommit: (v: string) => void }) {
  const [text, setText] = createSignal(props.value ?? '');
  let done = false;
  const finish = () => {
    if (done) return;
    done = true;
    props.onCommit(text());
  };
  return (
    <input
      class={props.numeric ? 'num' : ''}
      value={text()}
      autofocus
      onInput={(e) => setText(e.currentTarget.value)}
      onKeyDown={(e) => {
        if (e.key === 'Enter') finish();
        if (e.key === 'Escape') {
          done = true;
          void patch({ opEditRow: -1, opEditCol: -1 });
        }
      }}
      onBlur={finish}
    />
  );
}
