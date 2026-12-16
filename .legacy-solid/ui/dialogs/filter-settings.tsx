// Окно настройки фильтра закладки (перенос ui/filter-settings.slint).

import { For, Show, createSignal } from 'solid-js';
import { patch, patchOne, send, state } from '../../state';
import { Btn, Calendar, Check, Combo, Dialog, Radios } from '../kit';

const PERIOD_ITEMS = [
  'Выберите даты:', 'Весь период', 'Сегодня', 'Вчера', 'Текущая неделя', 'Прошлая неделя',
  'Текущий месяц', 'Прошлый месяц', 'Текущий квартал', 'Прошлый квартал', 'Текущий год',
  'Прошлый год', 'Завтра', 'Будущая неделя', 'Будущий месяц', 'Будущий квартал', 'Будущий год',
  'До текущего момента', 'От текущего момента',
].map((text, id) => ({ id, text }));

const LIST_TYPES = [
  { id: 0, text: 'Счета/карты' },
  { id: 1, text: 'Категории' },
  { id: 2, text: 'Назначения' },
  { id: 3, text: 'Адресаты' },
  { id: 4, text: 'Метки' },
];

export function FilterSettingsWindow() {
  const [calOpen, setCalOpen] = createSignal(false);
  const [calTarget, setCalTarget] = createSignal(0);
  const f = () => state.filterSettings;
  const setF = (p: Partial<typeof f>) => void patchOne('filterSettings', { ...f(), ...p });

  return (
    <Dialog
      width={800}
      height={720}
      footer={
        <>
          <Btn text="Отменить" onClick={() => void send('on_fs_cancel')} />
          <Btn text="Да" primary onClick={() => void send('on_fs_save')} />
        </>
      }
    >
      <div class="dialog-title">Настройка фильтра</div>
      <div class="hr" />

      <div class="groupbox">
        <div class="muted" style={{ 'font-size': '12px', 'font-weight': 600 }}>
          Взять параметры из шаблона
        </div>
        <Combo
          items={state.filterTemplates as never}
          index={state.filterTemplateIdx}
          onPick={(_i, item) => void send('on_fs_template_selected', { id: item.id })}
        />
        <div class="rowflex" style={{ gap: '8px' }}>
          <Btn text="Сохранить" enabled={state.filterTemplateIdx >= 0} onClick={() => void send('on_fs_template_save')} />
          <Btn text="Новый" onClick={() => void send('on_fs_template_new')} />
          <Btn text="Удалить" enabled={state.filterTemplateIdx >= 0} onClick={() => void send('on_fs_template_delete')} />
        </div>
      </div>

      <div class="groupbox">
        <div class="muted" style={{ 'font-size': '12px', 'font-weight': 600 }}>
          Период
        </div>
        <Combo
          items={PERIOD_ITEMS}
          index={state.filterPeriodIdx}
          onPick={(i, item) => {
            void patchOne('filterPeriodIdx', i);
            void send('on_fs_period_changed', { id: item.id });
          }}
        />
        <div class="rowflex" style={{ gap: '4px' }}>
          <div class="field-label">От:</div>
          <input class="input" style={{ width: '110px', flex: '0 0 auto' }} value={f().from} onInput={(e) => setF({ from: e.currentTarget.value })} />
          <Btn text="📅" onClick={() => { setCalTarget(0); setCalOpen(true); }} />
          <div class="field-label">До:</div>
          <input class="input" style={{ width: '110px', flex: '0 0 auto' }} value={f().to} onInput={(e) => setF({ to: e.currentTarget.value })} />
          <Btn text="📅" onClick={() => { setCalTarget(1); setCalOpen(true); }} />
        </div>
      </div>

      <div class="rowflex" style={{ gap: '14px', 'align-items': 'flex-start' }}>
        <div style={{ display: 'flex', 'flex-direction': 'column', gap: '4px' }}>
          <div class="muted" style={{ 'font-size': '12px', 'font-weight': 600 }}>
            Выбрать
          </div>
          <Radios
            items={[
              { id: 0, text: 'Всё' },
              { id: 1, text: 'Расходы' },
              { id: 2, text: 'Доходы' },
            ]}
            value={f().direction}
            onPick={(id) => setF({ direction: Number(id) })}
          />
        </div>
        <div class="vsep" />
        <div style={{ display: 'flex', 'flex-direction': 'column', gap: '4px' }}>
          <div class="muted" style={{ 'font-size': '12px' }}>
            Валюта:
          </div>
          <Combo
            width={220}
            items={state.filterCurrencies as never}
            index={state.filterCurrencyIdx}
            onPick={(_i, item) => void send('on_fs_currency_changed', { id: item.id })}
          />
          <Check text="Сумма" checked={f().sumEnabled} onToggle={(v) => setF({ sumEnabled: v })} />
          <div class="rowflex" style={{ gap: '4px' }}>
            <span class="muted">от</span>
            <input
              class="input"
              style={{ width: '90px', flex: '0 0 auto' }}
              disabled={!f().sumEnabled}
              value={f().sumFrom}
              onInput={(e) => setF({ sumFrom: e.currentTarget.value })}
            />
            <span class="muted">до</span>
            <input
              class="input"
              style={{ width: '90px', flex: '0 0 auto' }}
              disabled={!f().sumEnabled}
              value={f().sumTo}
              onInput={(e) => setF({ sumTo: e.currentTarget.value })}
            />
          </div>
        </div>
      </div>

      <div class="groupbox">
        <div class="muted" style={{ 'font-size': '12px', 'font-weight': 600 }}>
          Фильтр
        </div>
        <div class="rowflex" style={{ gap: '14px', 'align-items': 'flex-start' }}>
          <Radios
            items={LIST_TYPES}
            value={f().listType}
            onPick={(id) => {
              setF({ listType: Number(id) });
              void send('on_fs_list_type_changed', { t: Number(id) });
            }}
          />
          <div class="vsep" />
          <div style={{ flex: '1', display: 'flex', 'flex-direction': 'column', gap: '4px' }}>
            <Check
              text="Выбрать все, за исключением"
              checked={f().excludeAll}
              onToggle={(v) => setF({ excludeAll: v })}
            />
            <div class="listbox" style={{ height: '150px', 'flex': '0 0 150px' }}>
              <div style={{ padding: '4px', display: 'flex', 'flex-direction': 'column', gap: '2px' }}>
                <For each={state.filterList}>
                  {(item, i) => (
                    <Check
                      text={item.text}
                      checked={!!state.filterChecked?.[i()]}
                      onToggle={(v) => void send('on_fs_check_toggled', { i: i(), c: v })}
                    />
                  )}
                </For>
              </div>
            </div>
            <div class="rowflex" style={{ gap: '8px' }}>
              <Btn text="Выбрать все" onClick={() => void send('on_fs_select_all')} />
              <Btn text="Очистить" onClick={() => void send('on_fs_clear_all')} />
              <Check text="Добавлять новый счета" checked={f().addNewAccounts} onToggle={(v) => setF({ addNewAccounts: v })} />
            </div>
          </div>
        </div>
      </div>

      <div class="hint">Фильтр будет применён к выбранной закладке.</div>
      <span class="spacer" />

      <Show when={calOpen()}>
        <div class="popup" style={{ position: 'absolute', right: '12px', top: '70px' }}>
          <Calendar
            year={state.fsCalYear}
            month={state.fsCalMonth}
            cells={state.fsCalCells as string[]}
            todayIdx={state.fsCalToday}
            onDay={(idx) => void send('on_fs_cal_day', { t: calTarget(), idx })}
            onPrev={() => void send('on_fs_cal_prev')}
            onNext={() => void send('on_fs_cal_next')}
            onPeriod={(y, m) => void send('on_fs_cal_period', { y, m })}
          />
        </div>
      </Show>
    </Dialog>
  );
}
