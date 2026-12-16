// Окно «Свойства операции» (перенос ui/op-props.slint).

import { For, Show } from 'solid-js';
import type { FlagItem } from '../../generated/types';
import { patch, patchOne, send, state } from '../../state';
import { Btn, Check, Combo, Dialog, FlagGlyph, TabStrip } from '../kit';

const PERIOD_ITEMS = [
  { id: 0, text: 'год' },
  { id: 1, text: 'квартал' },
  { id: 2, text: 'месяц' },
  { id: 3, text: 'неделя' },
  { id: 4, text: 'день' },
];

export function OpPropsDialog() {
  const d = () => state.opPropsDraft;
  const setD = (p: Partial<typeof d>) => void patchOne('opPropsDraft', { ...d(), ...p });
  const only = () => state.opPropsOnlyTab;
  const tabs = () => [
    { id: 0, title: 'Общие', visible: only() === -1 || only() === 0 },
    { id: 1, title: 'Периодичность', visible: only() === -1 || only() === 1 },
  ];

  return (
    <Dialog
      width={560}
      height={580}
      footer={
        <>
          <Btn text="Да" primary onClick={() => void send('on_op_props_save')} />
          <Btn text="Отменить" onClick={() => void send('on_op_props_cancel')} />
        </>
      }
    >
      <div class="dialog-title" style={{ 'font-size': '15px' }}>
        Свойства операции
      </div>
      <div class="hr" />
      <TabStrip
        tabs={tabs()}
        active={state.opPropsActiveTab}
        onSelect={(i) => void send('on_op_props_tab_selected', { i })}
      />

      <Show when={state.opPropsActiveTab === 0}>
        <div class="dialog-body">
          <div class="groupbox">
            <div class="rowflex">
              <div class="field-label">Дата операции:</div>
              <span>{state.opPropsInfoDate}</span>
              <span class="spacer" />
            </div>
            <div class="rowflex">
              <div class="field-label">Категории:</div>
              <span>{state.opPropsInfoCategory}</span>
              <span class="spacer" />
            </div>
            <div class="rowflex">
              <div class="field-label">Адресат:</div>
              <span>{state.opPropsInfoAddress}</span>
              <span class="spacer" />
            </div>
            <div class="rowflex">
              <div class="field-label">Назначение:</div>
              <span>{state.opPropsInfoDestination}</span>
              <span class="spacer" />
            </div>
          </div>

          <div class="groupbox">
            <div class="group-title">Метки операции</div>
            <div class="rowflex" style={{ height: '22px' }}>
              <span style={{ width: '26px' }} />
              <span class="muted" style={{ flex: '1' }}>
                Название метки
              </span>
              <span class="muted" style={{ width: '60px', 'text-align': 'center' }}>
                Метка
              </span>
            </div>
            <div class="hr" />
            <For each={state.flagItems as FlagItem[]}>
              {(f, i) => (
                <div class="rowflex" style={{ height: '26px' }}>
                  <span style={{ width: '26px' }}>
                    <input
                      type="checkbox"
                      style={{ 'accent-color': 'var(--primary)' }}
                      checked={!!state.opPropsFlagsChecked?.[i()]}
                      onChange={(e) => void send('on_op_props_flag_toggled', { i: i(), v: e.currentTarget.checked })}
                    />
                  </span>
                  <span style={{ flex: '1' }}>{f.name}</span>
                  <span style={{ width: '60px', 'text-align': 'center' }}>
                    <FlagGlyph icon={f.icon} color={f.color} size={14} />
                  </span>
                </div>
              )}
            </For>
            <div class="rowflex" style={{ gap: '8px', 'padding-top': '6px' }}>
              <Btn text="Выбрать все" onClick={() => void send('on_op_props_select_all')} />
              <Btn text="Очистка" onClick={() => void send('on_op_props_clear_all')} />
              <Btn text="Настройка" onClick={() => void send('on_op_props_settings')} />
            </div>
          </div>
        </div>
      </Show>

      <Show when={state.opPropsActiveTab === 1}>
        <div class="dialog-body">
          <div class="groupbox">
            <Check
              text="периодическая операция"
              checked={d().periodic}
              onToggle={(v) => setD({ periodic: v })}
            />
            <div class="rowflex">
              <div class="field-label">период:</div>
              <input
                class="input"
                style={{ width: '70px', flex: '0 0 auto' }}
                disabled={!d().periodic}
                value={d().interval}
                onInput={(e) => setD({ interval: e.currentTarget.value })}
              />
              <Combo
                width={150}
                items={PERIOD_ITEMS}
                index={state.opPropsPeriodIndex}
                enabled={d().periodic}
                onPick={(i) => void patchOne('opPropsPeriodIndex', i)}
              />
            </div>
            <Check
              text="отмечать последовательность меткой"
              checked={d().markSeq}
              onToggle={(v) => setD({ markSeq: v })}
            />
            <div class="rowflex">
              <div class="field-label">метка:</div>
              <Combo
                width={220}
                items={state.flags as never}
                index={state.opPropsSeqIndex}
                enabled={d().periodic && d().markSeq}
                onPick={(i, item) => void patch({ opPropsSeqIndex: i, opPropsDraft: { ...d(), seqFlagId: item.id } })}
              />
            </div>
            <Check
              text="закончить последовательность"
              checked={d().seqEnd}
              onToggle={(v) => setD({ seqEnd: v })}
            />
          </div>
        </div>
      </Show>
    </Dialog>
  );
}
