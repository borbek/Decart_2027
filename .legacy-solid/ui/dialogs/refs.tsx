// Диалоги справочников, валют и закладок (перенос ui/refs.slint).

import { For, Show, createSignal } from 'solid-js';
import type { RefRow } from '../../generated/types';
import { patch, patchOne, send, state } from '../../state';
import { Btn, Calendar, Combo, Dialog, ListBox } from '../kit';

const REF_CAPTION: Record<string, string> = {
  category: 'Категории',
  destination: 'Назначения',
  address: 'Адресаты',
  flag: 'Метки',
};

const DIRECTIONS = [
  { id: 0, text: 'Расход' },
  { id: 1, text: 'Приход' },
  { id: 2, text: 'Перевод' },
];

/** Диалог справочника: категории, назначения, адресаты, метки. */
export function RefDialog() {
  const d = () => state.refDraft;
  const setD = (p: Partial<typeof d>) => void patchOne('refDraft', { ...d(), ...p });
  const kind = () => state.refKind;
  const list = () => (state.refList ?? []) as RefRow[];

  const dirIndex = () => DIRECTIONS.findIndex((x) => x.id === d().direction);

  return (
    <Dialog width={740} height={460}>
      <div style={{ display: 'flex', gap: '12px', flex: '1', 'min-height': '0' }}>
        <div style={{ width: '330px', display: 'flex', 'flex-direction': 'column', 'min-height': '0' }}>
          <ListBox items={list()} selected={state.refSelectedIdx} onSelect={(i) => void send('on_ref_select', { idx: i })} />
        </div>
        <div class="vsep" />
        <div style={{ flex: '1', display: 'flex', 'flex-direction': 'column', gap: '8px', 'min-width': '0' }}>
          <div class="dialog-title" style={{ 'font-size': '15px' }}>
            Справочник: {REF_CAPTION[kind()] ?? ''}
          </div>
          <div class="hr" />
          <div class="rowflex">
            <div class="field-label">Название:</div>
            <input class="input" value={d().name} onInput={(e) => setD({ name: e.currentTarget.value })} />
          </div>
          <Show when={kind() !== 'flag'}>
            <div class="rowflex">
              <div class="field-label">Родитель:</div>
              <Combo
                items={state.refParents as never}
                index={state.refIdxParent}
                onPick={(i, item) => void patch({ refIdxParent: i, refDraft: { ...d(), parentId: item.id } })}
              />
            </div>
          </Show>
          <Show when={kind() === 'category'}>
            <div class="rowflex">
              <div class="field-label">Направление:</div>
              <Combo
                items={DIRECTIONS}
                index={dirIndex()}
                onPick={(_i, item) => setD({ direction: item.id })}
              />
            </div>
          </Show>
          <div class="hr" />
          <div class="hint">Элементы справочника имеют один подуровень. Для «детей» укажите «Родитель».</div>
          <span class="spacer" />
          <div class="rowflex" style={{ gap: '8px' }}>
            <Btn text="Добавить" onClick={() => void send('on_ref_action', { a: 'add' })} />
            <Btn text="Удалить" onClick={() => void send('on_ref_action', { a: 'delete' })} />
          </div>
          <div class="hr" />
          <div class="dialog-footer">
            <Btn text="Отмена" onClick={() => void send('on_ref_cancel')} />
            <Btn text="Сохранить" primary onClick={() => void send('on_ref_save')} />
          </div>
        </div>
      </div>
    </Dialog>
  );
}

/** Диалог валют и курсов. */
export function CurrencyDialog() {
  return (
    <Dialog width={760} height={520}>
      <div class="dialog-title">Валюты и курсы</div>
      <div class="hr" />
      <div style={{ display: 'flex', gap: '12px', flex: '1', 'min-height': '0' }}>
        <div style={{ width: '280px', display: 'flex', 'flex-direction': 'column' }}>
          <ListBox
            items={(state.currencies ?? []) as never}
            selected={state.curSelected}
            onSelect={(i) => void send('on_cur_select', { idx: i })}
          />
        </div>
        <div class="vsep" />
        <div style={{ flex: '1', display: 'flex', 'flex-direction': 'column', gap: '8px', 'min-width': '0' }}>
          <div class="rowflex">
            <div class="field-label">Название:</div>
            <input class="input" value={state.curName} onInput={(e) => void patchOne('curName', e.currentTarget.value)} />
            <div class="field-label">ISO:</div>
            <input
              class="input"
              type="number"
              style={{ width: '80px', flex: '0 0 auto' }}
              value={state.curIso}
              onInput={(e) => void patchOne('curIso', Number(e.currentTarget.value) || 0)}
            />
          </div>
          <div class="rowflex">
            <div class="field-label">Знаков после запятой:</div>
            <input
              class="input"
              type="number"
              style={{ width: '80px', flex: '0 0 auto' }}
              value={state.curDigits}
              onInput={(e) => void patchOne('curDigits', Number(e.currentTarget.value) || 0)}
            />
            <label class="check">
              <input
                type="checkbox"
                checked={state.curNational}
                onChange={(e) => void patchOne('curNational', e.currentTarget.checked)}
              />
              <span>Национальная валюта</span>
            </label>
          </div>
          <div class="rowflex" style={{ gap: '8px' }}>
            <Btn text="Добавить" onClick={() => void send('on_cur_action', { a: 'add' })} />
            <Btn text="Сохранить" onClick={() => void send('on_cur_action', { a: 'save' })} />
            <Btn text="Удалить" onClick={() => void send('on_cur_action', { a: 'delete' })} />
          </div>
          <div class="hr" />
          <div style={{ 'font-size': '12px' }}>Курсы для выбранной валюты:</div>
          <div class="listbox" style={{ height: '140px', 'flex': '0 0 140px' }}>
            <For each={state.rates}>
              {(r) => (
                <div class="listrow" onClick={() => void send('on_rate_action', { a: 'select' })}>
                  <span style={{ width: '90px' }}>{r.date}</span>
                  <span class="muted" style={{ width: '90px' }}>
                    1 {r.foreign}
                  </span>
                  <span style={{ color: 'var(--primary)' }}>= {r.national}</span>
                </div>
              )}
            </For>
          </div>
          <div class="rowflex">
            <div class="field-label">Дата:</div>
            <input
              class="input"
              style={{ width: '110px', flex: '0 0 auto' }}
              value={state.rateDraft.date}
              onInput={(e) => void patchOne('rateDraft', { ...state.rateDraft, date: e.currentTarget.value })}
            />
            <div class="field-label">Нац. за:</div>
            <input
              class="input"
              style={{ width: '110px', flex: '0 0 auto' }}
              value={state.rateDraft.national}
              onInput={(e) => void patchOne('rateDraft', { ...state.rateDraft, national: e.currentTarget.value })}
            />
            <div class="field-label">инвал.:</div>
            <input
              class="input"
              style={{ width: '110px', flex: '0 0 auto' }}
              value={state.rateDraft.foreign}
              onInput={(e) => void patchOne('rateDraft', { ...state.rateDraft, foreign: e.currentTarget.value })}
            />
          </div>
          <div class="rowflex" style={{ gap: '8px' }}>
            <Btn text="Добавить курс" onClick={() => void send('on_rate_action', { a: 'add' })} />
            <Btn text="Сохранить" onClick={() => void send('on_rate_action', { a: 'save' })} />
            <Btn text="Удалить" onClick={() => void send('on_rate_action', { a: 'delete' })} />
            <span class="spacer" />
            <Btn text="Закрыть" onClick={() => void send('on_cur_close')} />
          </div>
        </div>
      </div>
    </Dialog>
  );
}

/** Мини-диалог «Что добавить?». */
export function BookmarkAddDialog() {
  const kind = () => state.bookmarkAddKind;
  return (
    <Dialog width={360} height={150}>
      <div style={{ display: 'flex', gap: '12px', flex: '1' }}>
        <div class="groupbox" style={{ flex: '1' }}>
          <div class="group-title" style={{ 'font-size': '14px' }}>
            Что добавить?
          </div>
          <div class="rowflex" style={{ height: '22px' }} onClick={() => void send('on_bookmark_add_kind_changed', { k: 0 })}>
            <span style={{ color: 'var(--primary)' }}>{kind() === 0 ? '◉' : '○'}</span>
            <span>новую закладку</span>
          </div>
          <div class="rowflex" style={{ height: '22px' }} onClick={() => void send('on_bookmark_add_kind_changed', { k: 1 })}>
            <span style={{ color: 'var(--primary)' }}>{kind() === 1 ? '◉' : '○'}</span>
            <span>новый счет</span>
          </div>
        </div>
        <div style={{ display: 'flex', 'flex-direction': 'column', gap: '8px' }}>
          <Btn text="Да" primary onClick={() => void send('on_bookmark_add_ok')} />
          <Btn text="Отменить" onClick={() => void send('on_bookmark_add_cancel')} />
        </div>
      </div>
    </Dialog>
  );
}

/** Диалог управления закладками. */
export function BookmarkDialog() {
  const d = () => state.bookmarkDraft;
  return (
    <Dialog width={560} height={420}>
      <div style={{ display: 'flex', gap: '12px', flex: '1', 'min-height': '0' }}>
        <div style={{ width: '260px', display: 'flex', 'flex-direction': 'column' }}>
          <ListBox
            items={(state.refList ?? []) as never}
            selected={state.bookmarkSelectedIdx}
            onSelect={(i) => void send('on_bookmark_select', { idx: i })}
          />
        </div>
        <div class="vsep" />
        <div style={{ flex: '1', display: 'flex', 'flex-direction': 'column', gap: '8px' }}>
          <div class="dialog-title" style={{ 'font-size': '15px' }}>
            Закладки с фильтром
          </div>
          <div class="hr" />
          <div class="rowflex">
            <div class="field-label">Название:</div>
            <input
              class="input"
              value={d().name}
              onInput={(e) => void patchOne('bookmarkDraft', { ...d(), name: e.currentTarget.value })}
            />
          </div>
          <label class="check">
            <input
              type="checkbox"
              checked={d().visible}
              onChange={(e) => void patchOne('bookmarkDraft', { ...d(), visible: e.currentTarget.checked })}
            />
            <span>Показывать закладку</span>
          </label>
          <div class="hint">
            Фильтр закладки задаётся текущим фильтром: создайте новую закладку, затем настройте фильтр на её закладке.
          </div>
          <span class="spacer" />
          <div class="rowflex" style={{ gap: '8px' }}>
            <Btn text="Новая" onClick={() => void send('on_bookmark_action', { a: 'add' })} />
            <Btn text="Удалить" onClick={() => void send('on_bookmark_action', { a: 'delete' })} />
          </div>
          <div class="hr" />
          <div class="dialog-footer">
            <Btn text="Закрыть" onClick={() => void send('on_bookmark_close')} />
            <Btn text="Сохранить" primary onClick={() => void send('on_bookmark_save')} />
          </div>
        </div>
      </div>
    </Dialog>
  );
}

/** Диалог группы закладок. */
export function GroupDialog() {
  return (
    <Dialog width={420} height={360}>
      <div class="dialog-title" style={{ 'font-size': '14px' }}>
        Группа для «{state.groupTabTitle}»
      </div>
      <div class="hr" />
      <div class="listbox" style={{ height: '170px', 'flex': '0 0 170px' }}>
        <For each={state.groupItems}>
          {(g) => (
            <div class="listrow" onClick={() => void send('on_group_pick', { gid: g.id })}>
              {g.text}
            </div>
          )}
        </For>
      </div>
      <div class="rowflex" style={{ gap: '6px' }}>
        <input
          class="input"
          placeholder="Новая группа"
          value={state.groupName}
          onInput={(e) => void patchOne('groupName', e.currentTarget.value)}
        />
        <Btn text="Создать" onClick={() => void send('on_group_create')} />
      </div>
      <div class="rowflex" style={{ gap: '6px' }}>
        <span class="spacer" />
        <Btn text="Без группы" onClick={() => void send('on_group_pick', { gid: 0 })} />
        <Btn text="Отмена" onClick={() => void send('on_group_close')} />
      </div>
    </Dialog>
  );
}

/** Диалог фильтра текущей закладки. */
export function FilterDialog() {
  const [calOpen, setCalOpen] = createSignal(false);
  const [calTarget, setCalTarget] = createSignal(0);
  const d = () => state.filterDraft;
  const setD = (p: Partial<typeof d>) => void patchOne('filterDraft', { ...d(), ...p });
  const dir = [
    { id: 0, text: 'Все' },
    { id: 1, text: 'Приход' },
    { id: 2, text: 'Расход' },
    { id: 3, text: 'Перевод' },
  ];

  const openCal = (target: number) => {
    setCalTarget(target);
    setCalOpen(true);
  };

  return (
    <Dialog
      width={560}
      height={520}
      footer={
        <>
          <Btn text="Сбросить" onClick={() => void send('on_filter_reset')} />
          <Btn text="Отмена" onClick={() => void send('on_filter_cancel')} />
          <Btn text="Применить" primary onClick={() => void send('on_filter_save')} />
        </>
      }
    >
      <div class="dialog-title">Настройка фильтра</div>
      <div class="hr" />
      <div class="grid2">
        <div class="field-label">Период с:</div>
        <div class="rowflex">
          <input class="input" style={{ width: '110px', flex: '0 0 auto' }} value={d().from} onInput={(e) => setD({ from: e.currentTarget.value })} />
          <Btn text="📅" onClick={() => openCal(0)} />
        </div>
        <div class="field-label">по:</div>
        <div class="rowflex">
          <input class="input" style={{ width: '110px', flex: '0 0 auto' }} value={d().to} onInput={(e) => setD({ to: e.currentTarget.value })} />
          <Btn text="📅" onClick={() => openCal(1)} />
        </div>

        <div class="field-label">Счет/Карта:</div>
        <Combo
          items={state.accounts as never}
          index={state.filterIdxAccount}
          onPick={(i, item) => void patch({ filterIdxAccount: i, filterDraft: { ...d(), accountId: item.id } })}
        />
        <div class="field-label">Направление:</div>
        <Combo items={dir} index={d().direction} onPick={(_i, item) => setD({ direction: item.id })} />

        <div class="field-label">Категория:</div>
        <Combo
          items={state.categories as never}
          index={state.filterIdxCategory}
          onPick={(i, item) => void patch({ filterIdxCategory: i, filterDraft: { ...d(), categoryId: item.id } })}
        />
        <div class="field-label">Назначение:</div>
        <Combo
          items={state.destinations as never}
          index={state.filterIdxDestination}
          onPick={(i, item) => void patch({ filterIdxDestination: i, filterDraft: { ...d(), destinationId: item.id } })}
        />

        <div class="field-label">Адресат:</div>
        <Combo
          items={state.addresses as never}
          index={state.filterIdxAddress}
          onPick={(i, item) => void patch({ filterIdxAddress: i, filterDraft: { ...d(), addressId: item.id } })}
        />
        <div class="field-label">Метка:</div>
        <Combo
          items={state.flags as never}
          index={state.filterIdxFlag}
          onPick={(i, item) => void patch({ filterIdxFlag: i, filterDraft: { ...d(), flagId: item.id } })}
        />

        <div class="field-label">Содержание содержит:</div>
        <input class="input" style={{ width: '300px', flex: '0 0 auto' }} value={d().contents} onInput={(e) => setD({ contents: e.currentTarget.value })} />
      </div>
      <div class="hr" />
      <div class="hint">
        Фильтр действует на текущую закладку. Операции, не удовлетворяющие условиям, будут скрыты, но не удалены.
      </div>
      <span class="spacer" />
      <Show when={calOpen()}>
        <div class="popup" style={{ position: 'absolute', right: '12px', top: '60px' }}>
          <Calendar
            year={state.filterCalYear}
            month={state.filterCalMonth}
            cells={state.filterCalCells as string[]}
            todayIdx={state.filterCalToday}
            onDay={(idx) => void send('on_filter_cal_day', { t: calTarget(), idx })}
            onPrev={() => void send('on_filter_cal_prev')}
            onNext={() => void send('on_filter_cal_next')}
            onPeriod={(y, m) => void send('on_filter_cal_period', { y, m })}
          />
        </div>
      </Show>
    </Dialog>
  );
}
