// Отчёты: настройка и просмотр (перенос ui/reports.slint).

import { For, Show, createSignal } from 'solid-js';
import type { ChartBar, ChartSlice, ReportRow } from '../../generated/types';
import { patch, patchOne, send, state } from '../../state';
import { Btn, Calendar, Check, Combo, Dialog, Radios } from '../kit';

const REPORT_TYPES = [
  { id: 0, text: 'Выписка по счету' },
  { id: 1, text: 'Динамика операций' },
  { id: 2, text: 'Структура операций' },
  { id: 3, text: 'Общий баланс' },
  { id: 4, text: 'Раскладка' },
];
const PERIODS = [
  { id: 0, text: 'Весь период' },
  { id: 1, text: 'Месяц' },
  { id: 2, text: 'Квартал' },
  { id: 3, text: 'Год' },
  { id: 4, text: 'Произвольный' },
];
const CHART_DIMS = [
  { id: 0, text: 'категории' },
  { id: 1, text: 'назначения' },
  { id: 2, text: 'адресаты' },
  { id: 3, text: 'метки' },
];
const CHART_PERIODS = [
  { id: 0, text: 'как в отчёте' },
  { id: 1, text: 'текущий год' },
  { id: 2, text: '12 месяцев' },
  { id: 3, text: '6 месяцев' },
  { id: 4, text: 'текущий квартал' },
];
const LAYOUT_SPLIT = [
  { id: 0, text: 'даты — строки' },
  { id: 1, text: 'суммы — строки' },
];
const LAYOUT_INTERVAL = [
  { id: 0, text: 'день' },
  { id: 1, text: 'неделя' },
  { id: 2, text: 'месяц' },
  { id: 3, text: 'квартал' },
  { id: 4, text: 'год' },
];
const FILTER_TYPES = [
  { id: 0, text: 'Счета/карты' },
  { id: 1, text: 'Категории' },
  { id: 2, text: 'Назначения' },
  { id: 3, text: 'Адреса' },
  { id: 4, text: 'Метки' },
];
const DIRECTIONS = [
  { id: 0, text: 'Всё' },
  { id: 1, text: 'Расходы' },
  { id: 2, text: 'Доходы' },
];

export function ReportDialog() {
  const [calOpen, setCalOpen] = createSignal(false);
  const [calTarget, setCalTarget] = createSignal(0);
  const d = () => state.reportDraft;
  const setD = (p: Partial<typeof d>) => void patchOne('reportDraft', { ...d(), ...p });

  return (
    <Dialog
      width={660}
      height={600}
      footer={
        <>
          <Btn text="Да" primary onClick={() => void send('on_report_save')} />
          <Btn text="Отменить" onClick={() => void send('on_report_cancel')} />
          <Btn text="Справка" onClick={() => void send('on_settings_help')} />
        </>
      }
    >
      <div class="dialog-title">Настройка параметров для отчета</div>
      <div class="hr" />
      <div class="dialog-body">
        <div class="grid2">
          <div class="field-label">Отчёт:</div>
          <Combo
            items={REPORT_TYPES}
            index={state.reportIdxType}
            onPick={(i, item) => void patch({ reportIdxType: i, reportDraft: { ...d(), reportType: item.id } })}
          />
          <div class="field-label">Период:</div>
          <Combo
            items={PERIODS}
            index={state.reportIdxPeriod}
            onPick={(i, item) => {
              void patchOne('reportIdxPeriod', i);
              void send('on_report_period_picked', { id: item.id });
            }}
          />
          <div class="field-label">Период с:</div>
          <div class="rowflex">
            <input class="input" style={{ width: '110px', flex: '0 0 auto' }} value={d().from} onInput={(e) => setD({ from: e.currentTarget.value })} />
            <Btn text="📅" onClick={() => { setCalTarget(0); setCalOpen(true); }} />
          </div>
          <div class="field-label">по:</div>
          <div class="rowflex">
            <input class="input" style={{ width: '110px', flex: '0 0 auto' }} value={d().to} onInput={(e) => setD({ to: e.currentTarget.value })} />
            <Btn text="📅" onClick={() => { setCalTarget(1); setCalOpen(true); }} />
          </div>
          <div class="rowflex" style={{ gap: '8px' }}>
            <Check
              text="Валюта отчёта"
              checked={d().currencyId > 0}
              onToggle={(v) => void send('on_report_currency_enabled', { on: v })}
            />
            <Combo
              items={state.currencies as never}
              index={state.reportIdxCurrency}
              onPick={(i, item) => void patch({ reportIdxCurrency: i, reportDraft: { ...d(), currencyId: item.id } })}
            />
          </div>
          <Check
            text="Включать неподтверждённые"
            checked={d().includeUnconfirmed}
            onToggle={(v) => setD({ includeUnconfirmed: v })}
          />
        </div>

        <Show when={d().reportType === 1 || d().reportType === 2}>
          <div class="rowflex" style={{ gap: '8px' }}>
            <span>Разрез графика:</span>
            <Combo
              width={150}
              items={CHART_DIMS}
              index={d().chartDim}
              onPick={(_i, item) => setD({ chartDim: item.id })}
            />
            <span>Период графика:</span>
            <Combo
              width={160}
              items={CHART_PERIODS}
              index={d().chartPeriod}
              onPick={(_i, item) => setD({ chartPeriod: item.id })}
            />
          </div>
        </Show>

        <Show when={d().reportType === 4}>
          <div class="rowflex" style={{ gap: '8px' }}>
            <span>Раскладка:</span>
            <Combo width={150} items={LAYOUT_SPLIT} index={d().layoutSplit} onPick={(_i, item) => setD({ layoutSplit: item.id })} />
            <span>интервал:</span>
            <Combo width={110} items={LAYOUT_INTERVAL} index={d().layoutInterval} onPick={(_i, item) => setD({ layoutInterval: item.id })} />
          </div>
          <div class="rowflex" style={{ gap: '8px' }}>
            <span>Число градаций:</span>
            <input
              class="input"
              type="number"
              min="2"
              max="5"
              style={{ width: '90px', flex: '0 0 auto' }}
              value={d().layoutCount}
              onInput={(e) => setD({ layoutCount: Number(e.currentTarget.value) || 2 })}
            />
            <span>градация:</span>
            <input class="input" style={{ width: '110px', flex: '0 0 auto' }} value={d().layoutStep} onInput={(e) => setD({ layoutStep: e.currentTarget.value })} />
          </div>
        </Show>

        <div class="hr" />
        <div class="rowflex" style={{ gap: '10px' }}>
          <div class="field-label">Направление:</div>
          <Radios items={DIRECTIONS} value={d().direction} onPick={(id) => setD({ direction: Number(id) })} />
        </div>

        <div class="rowflex" style={{ gap: '10px' }}>
          <span style={{ color: 'var(--primary)', 'font-weight': 600 }}>Фильтр</span>
          <Combo
            width={180}
            items={FILTER_TYPES}
            index={state.reportFilterType}
            onPick={(_i, item) => void send('on_report_list_type_changed', { t: item.id })}
          />
          <span class="spacer" />
          <Btn text="Выбрать всё" onClick={() => void send('on_report_filter_all')} />
          <Btn text="Очистить" onClick={() => void send('on_report_filter_clear')} />
        </div>

        <div class="listbox" style={{ height: '150px', 'flex': '0 0 150px' }}>
          <div style={{ padding: '4px', display: 'flex', 'flex-direction': 'column', gap: '2px' }}>
            <For each={state.reportFilterItems}>
              {(it, i) => (
                <Check
                  text={it.text}
                  checked={!!state.reportFilterChecked?.[i()]}
                  onToggle={(v) => void send('on_report_filter_check', { i: i(), c: v })}
                />
              )}
            </For>
          </div>
        </div>

        <Check
          text="Добавлять новые счета"
          checked={d().addNewAccounts}
          onToggle={(v) => setD({ addNewAccounts: v })}
        />

        <div class="rowflex" style={{ gap: '10px' }}>
          <div class="field-label">Сумма:</div>
          <input class="input" style={{ width: '110px', flex: '0 0 auto' }} value={d().sumFrom} onInput={(e) => setD({ sumFrom: e.currentTarget.value })} />
          <div class="field-label">до</div>
          <input class="input" style={{ width: '110px', flex: '0 0 auto' }} value={d().sumTo} onInput={(e) => setD({ sumTo: e.currentTarget.value })} />
        </div>

        <div class="hr" />
        <div style={{ 'font-size': '12px' }}>Взять параметры из шаблона</div>
        <div class="listbox" style={{ height: '80px', 'flex': '0 0 80px' }}>
          <For each={state.templates}>
            {(t, i) => (
              <div
                class={`listrow${i() === state.reportIdxTemplate ? ' selected' : ''}`}
                onClick={() => {
                  void patchOne('reportIdxTemplate', i());
                  void send('on_report_template_action', { a: 'load' });
                }}
              >
                {t.text}
              </div>
            )}
          </For>
        </div>
        <div class="rowflex" style={{ gap: '8px' }}>
          <Btn text="Сохранить" onClick={() => void send('on_report_template_action', { a: 'save' })} />
          <Btn text="Новый" onClick={() => void send('on_report_template_action', { a: 'new' })} />
          <Btn text="Удалить" onClick={() => void send('on_report_template_action', { a: 'delete' })} />
        </div>

        <Show when={calOpen()}>
          <div class="popup" style={{ position: 'absolute', right: '12px', top: '60px' }}>
            <Calendar
              year={state.reportCalYear}
              month={state.reportCalMonth}
              cells={state.reportCalCells as string[]}
              todayIdx={state.reportCalToday}
              onDay={(idx) => void send('on_report_cal_day', { t: calTarget(), idx })}
              onPrev={() => void send('on_report_cal_prev')}
              onNext={() => void send('on_report_cal_next')}
              onPeriod={(y, m) => void send('on_report_cal_period', { y, m })}
            />
          </div>
        </Show>
      </div>
    </Dialog>
  );
}

const HEADERS = ['Колонка1', 'Колонка2', 'Колонка3', 'Колонка4', 'Колонка5', 'Колонка6'];

/** Таблица отчёта с изменением ширины и видимости колонок. */
function ReportTable(props: { rows: ReportRow[] }) {
  const [widths, setWidths] = createSignal<number[]>([140, 220, 110, 110, 160, 160]);
  const [shown, setShown] = createSignal<boolean[]>([true, true, true, true, true, true]);
  const [menu, setMenu] = createSignal<{ x: number; y: number } | null>(null);

  const startResize = (idx: number) => (e: PointerEvent) => {
    e.preventDefault();
    const sx = e.clientX;
    const sw = widths()[idx];
    const move = (ev: PointerEvent) => {
      const next = [...widths()];
      next[idx] = Math.max(40, sw + ev.clientX - sx);
      setWidths(next);
    };
    const up = () => {
      window.removeEventListener('pointermove', move);
      window.removeEventListener('pointerup', up);
    };
    window.addEventListener('pointermove', move);
    window.addEventListener('pointerup', up);
  };

  const cells = (r: ReportRow) => [r.c1, r.c2, r.c3, r.c4, r.c5, r.c6];

  return (
    <div class="rep-table" style={{ flex: '1', 'min-height': '0' }}>
      <div class="rep-head" onContextMenu={(e) => { e.preventDefault(); setMenu({ x: e.clientX, y: e.clientY }); }}>
        <For each={HEADERS}>
          {(h, i) => (
            <Show when={shown()[i()]}>
              <div class="rep-th" style={{ width: `${widths()[i()]}px` }}>
                <span style={{ overflow: 'hidden', 'text-overflow': 'ellipsis' }}>{h}</span>
                <span
                  style={{ position: 'absolute', right: '-5px', top: '0', width: '10px', height: '100%', cursor: 'ew-resize' }}
                  onPointerDown={startResize(i())}
                />
              </div>
            </Show>
          )}
        </For>
      </div>
      <div class="rep-body">
        <For each={props.rows}>
          {(r) => (
            <div class="rep-row">
              <For each={cells(r)}>
                {(t, i) => (
                  <Show when={shown()[i()]}>
                    <div class="rep-cell" style={{ width: `${widths()[i()]}px` }}>
                      {t}
                    </div>
                  </Show>
                )}
              </For>
            </div>
          )}
        </For>
      </div>
      <Show when={menu()}>
        <div class="overlay" style={{ background: 'transparent', 'z-index': 300 }} onMouseDown={() => setMenu(null)}>
          <div class="menu-popup" style={{ position: 'fixed', left: `${menu()!.x}px`, top: `${menu()!.y}px` }}>
            <For each={HEADERS}>
              {(h, i) => (
                <div
                  class="menu-item"
                  onClick={() => {
                    const next = [...shown()];
                    next[i()] = !next[i()];
                    setShown(next);
                    setMenu(null);
                  }}
                >
                  <span class="check">{shown()[i()] ? '✓' : ''}</span>
                  <span>{h}</span>
                </div>
              )}
            </For>
          </div>
        </div>
      </Show>
    </div>
  );
}

/** Столбчатая диаграмма отчёта. */
function BarChart(props: { bars: ChartBar[]; maxValue: number }) {
  const h = (v: number) => (props.maxValue > 0 ? (v / props.maxValue) * 180 : 0);
  return (
    <div class="chart-bars">
      <For each={props.bars}>
        {(b) => (
          <div class="chart-bar">
            <div class="bar" style={{ height: `${h(b.value)}px`, background: b.color }} />
            <div class="lbl">{b.label}</div>
          </div>
        )}
      </For>
    </div>
  );
}

/** Круговая диаграмма с легендой. */
function PieChart(props: { slices: ChartSlice[] }) {
  const path = (s: ChartSlice) => {
    const cx = 115;
    const cy = 115;
    return `M ${cx} ${cy} L ${cx + s.x1} ${cy + s.y1} A 98 98 0 ${s.large ? 1 : 0} ${s.sweep ? 1 : 0} ${cx + s.x2} ${cy + s.y2} Z`;
  };
  return (
    <div class="pie-wrap">
      <svg width="230" height="230" viewBox="0 0 230 230">
        <For each={props.slices}>
          {(s) => <Show when={s.show}><path d={path(s)} fill={s.color} /></Show>}
        </For>
      </svg>
      <div class="legend">
        <For each={props.slices}>
          {(s) => (
            <div class="legend-row">
              <span class="sw" style={{ background: s.color }} />
              <span>
                {s.label} - {s.text}
              </span>
            </div>
          )}
        </For>
        <div class="hint" style={{ 'margin-top': '6px' }}>
          Значения приведены в валюте отчёта.
        </div>
      </div>
    </div>
  );
}

const REP_TABS = ['Выписка', 'Динамика', 'Структура', 'Общий баланс'];

/** Окно просмотра готового отчёта. */
export function ReportViewer() {
  return (
    <Dialog width={1080} height={720}>
      <div class="rowflex">
        <div class="dialog-title" style={{ 'font-size': '15px' }}>
          {state.reportTitle}
        </div>
        <span class="spacer" />
        <Btn text="Печать" onClick={() => void send('on_report_print_pdf')} />
        <Btn text="Word" onClick={() => void send('on_report_export_word')} />
        <Btn text="Excel" onClick={() => void send('on_report_export_excel')} />
        <Btn text="CSV" onClick={() => void send('on_report_export_csv')} />
        <Btn text="HTML" onClick={() => void send('on_report_export_html')} />
        <Btn text="Закрыть" onClick={() => void send('on_report_close')} />
      </div>
      <div class="rowflex" style={{ gap: '2px' }}>
        <For each={REP_TABS}>
          {(t, i) => (
            <div
              class={`tab${state.reportTab === i() ? ' selected' : ''}`}
              style={{ height: '30px' }}
              onClick={() => void send('on_report_tab_selected', { tab: i() })}
            >
              {t}
            </div>
          )}
        </For>
      </div>
      <div class="hr" />
      <Show when={state.reportTab === 1} fallback={<ReportTable rows={state.reportRows as ReportRow[]} />}>
        <div style={{ display: 'flex', 'flex-direction': 'column', gap: '6px', flex: '1', 'min-height': '0' }}>
          <BarChart bars={state.reportBars as ChartBar[]} maxValue={state.reportMaxValue} />
          <ReportTable rows={state.reportRows as ReportRow[]} />
        </div>
      </Show>
    </Dialog>
  );
}
