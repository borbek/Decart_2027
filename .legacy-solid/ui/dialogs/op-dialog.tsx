// Диалог операции (перенос OpDialog из ui/dialogs.slint).

import { For, Show, createSignal } from 'solid-js';
import type { FlagItem, OpDraft } from '../../generated/types';
import { patch, patchOne, send, state } from '../../state';
import { Btn, CalcPad, Calendar, Check, Combo, FlagCheckRow, Dialog } from '../kit';

const PERIODS = [
  { id: 0, text: 'Никогда' },
  { id: 1, text: 'Ежедневно' },
  { id: 2, text: 'Еженедельно' },
  { id: 3, text: 'Ежемесячно' },
  { id: 4, text: 'Ежегодно' },
];

export function OpDialog() {
  const [calOpen, setCalOpen] = createSignal(false);
  const [calcOpen, setCalcOpen] = createSignal(false);

  const d = () => state.opDraft as OpDraft;
  const setD = (p: Partial<OpDraft>) => void patchOne('opDraft', { ...d(), ...p });

  return (
    <Dialog
      width={740}
      height={590}
      footer={
        <>
          <Btn text="Отмена" onClick={() => void send('on_op_cancel')} />
          <Btn text="Сохранить" primary onClick={() => void send('on_op_save')} />
        </>
      }
    >
      <div class="dialog-title">{d().id === 0 ? 'Новая операция' : 'Изменение операции'}</div>
      <div class="hr" />

      <div class="grid2">
        <div class="field-label">Счет:</div>
        <Combo
          items={state.accounts as never}
          index={state.opIdxAccount}
          onPick={(i, item) => void patch({ opIdxAccount: i, opDraft: { ...d(), accountId: item.id } })}
        />
        <div class="field-label">Дата:</div>
        <div class="rowflex">
          <input class="input" style={{ width: '110px', flex: '0 0 auto' }} value={d().date} onInput={(e) => setD({ date: e.currentTarget.value })} />
          <Btn text="📅" onClick={() => { setCalOpen(!calOpen()); setCalcOpen(false); }} />
        </div>

        <div class="field-label">Сумма:</div>
        <div class="rowflex">
          <input class="input" style={{ width: '150px', flex: '0 0 auto' }} value={d().sum} onInput={(e) => setD({ sum: e.currentTarget.value })} />
          <Btn text="Калькулятор" onClick={() => { setCalcOpen(!calcOpen()); setCalOpen(false); }} />
        </div>
        <div class="field-label">Вид:</div>
        <div class="rowflex" style={{ gap: '16px' }}>
          <Check text="Приход" checked={d().isIncome} onToggle={(v) => setD({ isIncome: v })} />
          <Check text="Расход" checked={!d().isIncome} onToggle={(v) => setD({ isIncome: !v })} />
        </div>

        <div class="field-label">Категория:</div>
        <Combo
          items={state.categories as never}
          index={state.opIdxCategory}
          onPick={(i, item) => void patch({ opIdxCategory: i, opDraft: { ...d(), categoryId: item.id } })}
        />
        <div class="field-label">Назначение:</div>
        <Combo
          items={state.destinations as never}
          index={state.opIdxDestination}
          onPick={(i, item) => void patch({ opIdxDestination: i, opDraft: { ...d(), destinationId: item.id } })}
        />

        <div class="field-label">Адресат:</div>
        <Combo
          items={state.addresses as never}
          index={state.opIdxAddress}
          onPick={(i, item) => void patch({ opIdxAddress: i, opDraft: { ...d(), addressId: item.id } })}
        />
        <div class="field-label">Валюта:</div>
        <Combo
          items={state.currencies as never}
          index={state.opIdxCurrency}
          onPick={(i, item) => void patch({ opIdxCurrency: i, opDraft: { ...d(), currencyId: item.id } })}
        />

        <div class="field-label">Содержание:</div>
        <input class="input" value={d().contents} onInput={(e) => setD({ contents: e.currentTarget.value })} />
        <div class="field-label">Примечания:</div>
        <input class="input" value={d().notes} onInput={(e) => setD({ notes: e.currentTarget.value })} />
      </div>

      <Show when={state.opTransferMode}>
        <div class="rowflex">
          <div class="field-label">На счет:</div>
          <Combo
            width={220}
            items={state.accounts as never}
            index={state.opIdxToAccount}
            onPick={(i, item) => void patch({ opIdxToAccount: i, opDraft: { ...d(), toAccountId: item.id } })}
          />
          <div class="field-label">Курс:</div>
          <input
            class="input"
            style={{ width: '110px', flex: '0 0 auto' }}
            value={d().rate}
            onInput={(e) => setD({ rate: e.currentTarget.value })}
          />
        </div>
      </Show>

      <div style={{ 'font-size': '13px' }}>Метки:</div>
      <div style={{ display: 'flex', 'flex-direction': 'column', gap: '2px' }}>
        <For each={state.flagItems as FlagItem[]}>
          {(f, i) => (
            <FlagCheckRow
              item={f}
              checked={!!state.opFlagsChecked?.[i()]}
              onToggle={(v) => void send('on_op_flag_toggled', { idx: i(), val: v })}
            />
          )}
        </For>
      </div>

      <div class="hr" />
      <div class="grid2">
        <div class="field-label">Периодичность:</div>
        <Combo
          items={PERIODS}
          index={state.opIdxPeriod}
          onPick={(i, item) => {
            void patchOne('opIdxPeriod', i);
            void send('on_op_period_changed', { id: item.id });
          }}
        />
        <div class="field-label">Каждые:</div>
        <div class="rowflex">
          <input
            class="input"
            type="number"
            style={{ width: '80px', flex: '0 0 auto' }}
            value={d().interval}
            onInput={(e) => setD({ interval: Number(e.currentTarget.value) || 0 })}
          />
          <span class="muted">период(ов)</span>
        </div>
      </div>

      <Show when={calOpen()}>
        <div class="popup" style={{ position: 'absolute', right: '12px', top: '76px' }}>
          <Calendar
            year={state.opCalYear}
            month={state.opCalMonth}
            cells={state.opCalCells as string[]}
            todayIdx={state.opCalToday}
            onDay={(idx) => void send('on_op_cal_day', { idx })}
            onPrev={() => void send('on_op_cal_prev')}
            onNext={() => void send('on_op_cal_next')}
            onPeriod={(y, m) => void send('on_op_cal_period', { y, m })}
          />
        </div>
      </Show>

      <Show when={calcOpen()}>
        <div class="popup" style={{ position: 'absolute', right: '12px', top: '150px' }}>
          <div class="calc">
            <div class="calc-expr">{state.calcExpr}</div>
            <CalcPad onKey={(k) => void send('on_op_calc_key', { key: k })} />
            <button class="btn" onClick={() => { void send('on_op_calc_accept'); setCalcOpen(false); }}>
              Взять результат
            </button>
          </div>
        </div>
      </Show>
    </Dialog>
  );
}

/** Диалог счёта (перенос AccountDialog). */
export function AccountDialog() {
  const [calOpen, setCalOpen] = createSignal(false);
  const d = () => state.accountDraft;
  const setD = (p: Partial<typeof d>) => void patchOne('accountDraft', { ...d(), ...p });

  return (
    <Dialog
      width={660}
      height={360}
      footer={
        <>
          <Btn text="Отмена" onClick={() => void send('on_acc_cancel')} />
          <Btn text="Сохранить" primary onClick={() => void send('on_acc_save')} />
        </>
      }
    >
      <div class="dialog-title">{d().id === 0 ? 'Новый счет' : 'Изменение счета'}</div>
      <div class="hr" />
      <div class="grid2">
        <div class="field-label">Название:</div>
        <input class="input" value={d().name} onInput={(e) => setD({ name: e.currentTarget.value })} />
        <div class="field-label">Валюта:</div>
        <Combo
          items={state.currencies as never}
          index={state.accIdxCurrency}
          onPick={(i, item) => void patch({ accIdxCurrency: i, accountDraft: { ...d(), currencyId: item.id } })}
        />
        <div class="field-label">Родитель:</div>
        <Combo
          items={state.parents as never}
          index={state.accIdxParent}
          onPick={(i, item) => void patch({ accIdxParent: i, accountDraft: { ...d(), parentId: item.id } })}
        />
        <div class="field-label">Открыт:</div>
        <div class="rowflex">
          <input
            class="input"
            style={{ width: '110px', flex: '0 0 auto' }}
            value={d().openDate}
            onInput={(e) => setD({ openDate: e.currentTarget.value })}
          />
          <Btn text="📅" onClick={() => setCalOpen(!calOpen())} />
        </div>
        <div class="field-label">Начальная сумма:</div>
        <input
          class="input"
          style={{ width: '130px', flex: '0 0 auto' }}
          value={d().openSum}
          onInput={(e) => setD({ openSum: e.currentTarget.value })}
        />
      </div>

      <Show when={calOpen()}>
        <div class="popup" style={{ position: 'absolute', right: '12px', top: '76px' }}>
          <Calendar
            year={state.accCalYear}
            month={state.accCalMonth}
            cells={state.accCalCells as string[]}
            todayIdx={state.accCalToday}
            onDay={(idx) => void send('on_acc_cal_day', { idx })}
            onPrev={() => void send('on_acc_cal_prev')}
            onNext={() => void send('on_acc_cal_next')}
            onPeriod={(y, m) => void send('on_acc_cal_period', { y, m })}
          />
        </div>
      </Show>
    </Dialog>
  );
}
