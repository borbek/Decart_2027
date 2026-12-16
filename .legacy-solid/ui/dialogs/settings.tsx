// Окно настроек (перенос ui/settings.slint и ui/settings/*.slint)
// и окно «Настройка параметров».

import { For, Show, createSignal } from 'solid-js';
import type { ComboItem, FlagItem } from '../../generated/types';
import { patch, patchOne, send, state } from '../../state';
import { Btn, Calendar, Check, Combo, Dialog, ListBox, Radios, TabStrip, flagColor } from '../kit';

const FLAG_ICON_ITEMS: ComboItem[] = [
  'Галочка', 'Вопрос', 'Восклицание', 'Пирамида', 'Треугольник', 'Квадрат',
  'Ромб', 'Флаг', 'Минус', 'Плюс', 'Рамка', 'Отметка',
].map((text, id) => ({ id, text }));

const SETTINGS_TABS = [
  { id: 0, title: 'Закладки' },
  { id: 1, title: 'Разделы' },
  { id: 2, title: 'Счета' },
  { id: 3, title: 'Категории' },
  { id: 5, title: 'Назначения' },
  { id: 4, title: 'Адресаты' },
  { id: 6, title: 'Валюты' },
  { id: 7, title: 'Метки' },
];

/** Правая колонка действий справочника. */
function EditActions(props: {
  adding: boolean;
  onAdd: () => void;
  onDelete: () => void;
  onSave: () => void;
  onCancel: () => void;
}) {
  return (
    <div class="edit-col">
      <Btn text="Добавить..." enabled={!props.adding} onClick={props.onAdd} />
      <Btn text="Удалить..." enabled={!props.adding} onClick={props.onDelete} />
      <Show when={props.adding}>
        <Btn text="Сохранить" primary onClick={props.onSave} />
        <Btn text="Не сохранять" onClick={props.onCancel} />
      </Show>
    </div>
  );
}

/** Левая колонка: список записей справочника. */
function RefList(props: { items: ComboItem[]; selected: number; onSelect: (i: number) => void; width?: number }) {
  return (
    <div style={{ width: `${props.width ?? 260}px`, 'flex': `0 0 ${props.width ?? 260}px`, display: 'flex', 'flex-direction': 'column' }}>
      <ListBox items={props.items} selected={props.selected} onSelect={props.onSelect} />
    </div>
  );
}

export function SettingsWindow() {
  const [flagColorOpen, setFlagColorOpen] = createSignal(false);
  const [calOpen, setCalOpen] = createSignal(false);
  const [calTarget, setCalTarget] = createSignal(0);

  const tab = () => state.settingsTab;

  return (
    <Dialog
      width={1060}
      height={580}
      footer={
        <>
          <Btn text="Да" primary onClick={() => void send('on_settings_close')} />
          <Btn text="Отменить" onClick={() => void send('on_settings_cancel')} />
          <Btn text="Справка" onClick={() => void send('on_settings_help')} />
        </>
      }
    >
      <div class="dialog-title" style={{ 'font-size': '15px' }}>
        Настройка
      </div>
      <div class="hr" />
      <TabStrip tabs={SETTINGS_TABS} active={tab()} onSelect={(id) => void send('on_settings_tab_selected', { idx: id })} showIcons />

      <div class="settings-body">
        <Show when={tab() === 0}>
          <BookmarksTab />
        </Show>
        <Show when={tab() === 1}>
          <SectionsTab />
        </Show>
        <Show when={tab() === 2}>
          <AccountsTab onCalendar={(t) => { setCalTarget(t); setCalOpen(true); }} />
        </Show>
        <Show when={tab() === 3}>
          <CategoriesTab />
        </Show>
        <Show when={tab() === 4}>
          <AddressesTab />
        </Show>
        <Show when={tab() === 5}>
          <DestinationsTab />
        </Show>
        <Show when={tab() === 6}>
          <CurrenciesTab />
        </Show>
        <Show when={tab() === 7}>
          <FlagsTab onColor={() => setFlagColorOpen(true)} />
        </Show>
      </div>

      <Show when={calOpen()}>
        <div class="popup" style={{ position: 'absolute', left: '50%', 'margin-left': '-150px', top: '60px' }}>
          <Calendar
            year={state.asCalYear}
            month={state.asCalMonth}
            cells={state.asCalCells as string[]}
            todayIdx={state.asCalToday}
            onDay={(idx) => void send('on_settings_acc_cal_day', { t: calTarget(), i: idx })}
            onPrev={() => void send('on_settings_acc_cal_prev')}
            onNext={() => void send('on_settings_acc_cal_next')}
            onPeriod={(y, m) => void send('on_settings_acc_cal_period', { y, m })}
          />
        </div>
      </Show>

      <Show when={flagColorOpen()}>
        <div class="overlay" onMouseDown={() => setFlagColorOpen(false)}>
          <div class="dialog" style={{ width: '268px', height: '216px' }} onMouseDown={(e) => e.stopPropagation()}>
            <div class="dialog-inner">
              <div class="group-title">Выберите цвет значка</div>
              <div style={{ display: 'grid', 'grid-template-columns': 'repeat(6, 28px)', gap: '4px' }}>
                <For each={Array.from({ length: 12 }, (_, i) => i + 1)}>
                  {(n) => (
                    <div
                      style={{
                        width: '24px',
                        height: '24px',
                        'border-radius': '4px',
                        background: flagColor(n),
                        border: state.settingsFlagDraft.color === n ? '2px solid var(--primary)' : '1px solid var(--border)',
                        cursor: 'default',
                      }}
                      onClick={() => {
                        void patchOne('settingsFlagDraft', { ...state.settingsFlagDraft, color: n });
                        void send('on_settings_flag_field_changed', { f: 'color' });
                        setFlagColorOpen(false);
                      }}
                    />
                  )}
                </For>
              </div>
              <div class="rowflex">
                <Btn
                  text="без цвета"
                  onClick={() => {
                    void patchOne('settingsFlagDraft', { ...state.settingsFlagDraft, color: 0 });
                    void send('on_settings_flag_field_changed', { f: 'color' });
                    setFlagColorOpen(false);
                  }}
                />
                <span class="spacer" />
                <Btn text="Отмена" onClick={() => setFlagColorOpen(false)} />
              </div>
            </div>
          </div>
        </div>
      </Show>
    </Dialog>
  );
}

function BookmarksTab() {
  const d = () => state.settingsBookmarkDraft;
  const setD = (p: Partial<typeof d>) => void patchOne('settingsBookmarkDraft', { ...d(), ...p });
  return (
    <>
      <RefList
        width={280}
        items={state.settingsBookmarks as ComboItem[]}
        selected={state.settingsBookmarkSelect}
        onSelect={(i) => void send('on_settings_bookmark_selected', { id: i })}
      />
      <div class="vsep" />
      <div class="form-col">
        <div class="rowflex">
          <div class="field-label">Название:</div>
          <input
            class="input"
            value={d().name}
            onInput={(e) => {
              void patchOne('settingsBookmarkDraft', { ...d(), name: e.currentTarget.value });
              void send('on_settings_bookmark_name_changed');
            }}
          />
        </div>
        <div class="group-title">Сортировать списки</div>
        <Radios
          items={[
            { id: 0, text: 'по алфавиту' },
            { id: 1, text: 'по частоте' },
          ]}
          value={d().sortMode}
          onPick={(id) => {
            void patchOne('settingsBookmarkDraft', { ...d(), sortMode: Number(id) });
            void send('on_settings_bookmark_sort_mode_changed', { m: Number(id) });
          }}
        />
        <Btn text="Настройка фильтра..." onClick={() => void send('on_settings_bookmark_filter_settings')} />
        <label class="check">
          <input
            type="checkbox"
            checked={d().applyFilter}
            onChange={(e) => {
              void patchOne('settingsBookmarkDraft', { ...d(), applyFilter: e.currentTarget.checked });
              void send('on_settings_bookmark_apply_filter_changed');
            }}
          />
          <span>применить фильтр</span>
        </label>
        <label class="check">
          <input
            type="checkbox"
            checked={!d().visible}
            onChange={(e) => {
              void patchOne('settingsBookmarkDraft', { ...d(), visible: !e.currentTarget.checked });
              void send('on_settings_bookmark_visible_changed');
            }}
          />
          <span>не показывать</span>
        </label>
        <div class="hr" />
        <div class="group-title">Колонки:</div>
        <div class="listbox" style={{ 'max-height': '180px' }}>
          <div style={{ padding: '4px', display: 'flex', 'flex-direction': 'column' }}>
            <For each={state.settingsBookmarkCols as string[]}>
              {(c, i) => (
                <Check
                  text={c}
                  checked={!!state.settingsBookmarkColChecked?.[i()]}
                  onToggle={(v) => void send('on_settings_bookmark_col_toggled', { i: i(), c: v })}
                />
              )}
            </For>
          </div>
        </div>
      </div>
      <EditActions
        adding={state.settingsBookmarkAdding}
        onAdd={() => void send('on_settings_bookmark_add')}
        onDelete={() => void send('on_settings_bookmark_delete')}
        onSave={() => void send('on_settings_bookmark_save')}
        onCancel={() => void send('on_settings_bookmark_cancel')}
      />
    </>
  );
}

function SectionsTab() {
  const d = () => state.settingsSectionDraft;
  return (
    <>
      <RefList
        width={280}
        items={state.settingsSections as ComboItem[]}
        selected={state.settingsSectionSelect}
        onSelect={(i) => void send('on_settings_section_selected', { id: i })}
      />
      <div class="vsep" />
      <div class="form-col">
        <div class="rowflex">
          <div class="field-label">Название:</div>
          <input
            class="input"
            value={d().name}
            onInput={(e) => {
              void patchOne('settingsSectionDraft', { ...d(), name: e.currentTarget.value });
              void send('on_settings_section_name_changed');
            }}
          />
        </div>
        <Btn text="Настройка фильтра..." onClick={() => void send('on_settings_section_filter_settings')} />
        <div class="hint">
          Раздел хранит набор условий фильтра: его можно применить к закладке или отчёту.
        </div>
      </div>
      <EditActions
        adding={state.settingsSectionAdding}
        onAdd={() => void send('on_settings_section_add')}
        onDelete={() => void send('on_settings_section_delete')}
        onSave={() => void send('on_settings_section_save')}
        onCancel={() => void send('on_settings_section_cancel')}
      />
    </>
  );
}

const RATE_PERIODS = [
  { id: 0, text: 'в год' },
  { id: 1, text: 'в квартал' },
  { id: 2, text: 'в месяц' },
  { id: 3, text: 'в неделю' },
  { id: 4, text: 'в день' },
];
const ACCRUE_PERIODS = [
  { id: 0, text: 'год' },
  { id: 1, text: 'квартал' },
  { id: 2, text: 'месяц' },
  { id: 3, text: 'неделя' },
  { id: 4, text: 'день' },
];

function AccountsTab(props: { onCalendar: (target: number) => void }) {
  const d = () => state.settingsAccDraft;
  const setField = (field: string, p: Partial<typeof d>) => {
    void patchOne('settingsAccDraft', { ...d(), ...p });
    void send('on_settings_acc_field_changed', { f: field });
  };
  const [reqOpen, setReqOpen] = createSignal(true);
  const [intOpen, setIntOpen] = createSignal(true);

  return (
    <>
      <RefList items={state.settingsAccs as ComboItem[]} selected={state.settingsAccSelect} onSelect={(i) => void send('on_settings_acc_selected', { id: i })} />
      <div class="vsep" />
      <div class="form-col">
        <div class="rowflex">
          <div class="field-label">Название:</div>
          <input class="input" value={d().name} onInput={(e) => setField('name', { name: e.currentTarget.value })} />
        </div>
        <div class="rowflex">
          <div class="field-label">Дата открытия:</div>
          <input class="input" style={{ width: '110px', flex: '0 0 auto' }} value={d().openDate} onInput={(e) => setField('open-date', { openDate: e.currentTarget.value })} />
          <Btn text="📅" onClick={() => props.onCalendar(0)} />
          <div class="field-label">Начальная сумма:</div>
          <input class="input" style={{ width: '110px', flex: '0 0 auto' }} value={d().openSum} onInput={(e) => setField('open-sum', { openSum: e.currentTarget.value })} />
        </div>
        <div class="rowflex">
          <div class="field-label">Валюта:</div>
          <Combo
            items={state.currencies as never}
            index={state.settingsAccIdxCurrency}
            onPick={(_i, item) => void send('on_settings_acc_currency_changed', { id: item.id })}
          />
          <label class="check">
            <input type="checkbox" checked={d().isCard} onChange={(e) => setField('is-card', { isCard: e.currentTarget.checked })} />
            <span>карта</span>
          </label>
        </div>
        <div class="rowflex">
          <div class="field-label">Относится к:</div>
          <Combo
            width={220}
            items={state.accounts as never}
            index={state.settingsAccIdxOwner}
            onPick={(_i, item) => void send('on_settings_acc_owner_changed', { id: item.id })}
          />
        </div>

        <Show when={reqOpen()}>
        <div class="groupbox">
          <div class="group-title">Реквизиты</div>
          <div class="rowflex">
            <div class="field-label">Номер счета:</div>
            <input class="input" value={d().number} onInput={(e) => setField('number', { number: e.currentTarget.value })} />
            <div class="field-label">БИК:</div>
            <input class="input" style={{ width: '140px', flex: '0 0 auto' }} value={d().bik} onInput={(e) => setField('bik', { bik: e.currentTarget.value })} />
          </div>
          <div class="rowflex">
            <div class="field-label">корр/с:</div>
            <input class="input" value={d().korr} onInput={(e) => setField('korr', { korr: e.currentTarget.value })} />
          </div>
          <div class="rowflex">
            <div class="field-label">Банк:</div>
            <input class="input" value={d().bank} onInput={(e) => setField('bank', { bank: e.currentTarget.value })} />
          </div>
        </div>

        </Show>
        <Show when={intOpen()}>
        <div class="groupbox">
          <div class="group-title">Проценты</div>
          <label class="check">
            <input type="checkbox" checked={d().accrue} onChange={(e) => setField('accrue', { accrue: e.currentTarget.checked })} />
            <span>начислять проценты</span>
          </label>
          <div class="rowflex">
            <div class="field-label">Процентная ставка:</div>
            <input class="input" style={{ width: '100px', flex: '0 0 auto' }} value={d().rate} onInput={(e) => setField('rate', { rate: e.currentTarget.value })} />
            <Combo
              width={150}
              items={RATE_PERIODS}
              index={d().ratePeriod}
              onPick={(_i, item) => void send('on_settings_acc_rate_period_changed', { p: item.id })}
            />
          </div>
          <div class="rowflex">
            <div class="field-label">Период начисления:</div>
            <input class="input" style={{ width: '100px', flex: '0 0 auto' }} value={d().accrueNum} onInput={(e) => setField('accrue-num', { accrueNum: e.currentTarget.value })} />
            <Combo
              width={150}
              items={ACCRUE_PERIODS}
              index={d().accruePeriod}
              onPick={(_i, item) => void send('on_settings_acc_accrue_period_changed', { p: item.id })}
            />
          </div>
          <div class="rowflex">
            <div class="field-label">Начать начисление:</div>
            <input class="input" style={{ width: '110px', flex: '0 0 auto' }} value={d().accrueFrom} onInput={(e) => setField('accrue-from', { accrueFrom: e.currentTarget.value })} />
            <Btn text="📅" enabled={d().accrue} onClick={() => props.onCalendar(1)} />
            <div class="field-label">по</div>
            <input class="input" style={{ width: '110px', flex: '0 0 auto' }} value={d().accrueTo} onInput={(e) => setField('accrue-to', { accrueTo: e.currentTarget.value })} />
            <Btn text="📅" enabled={d().accrue} onClick={() => props.onCalendar(2)} />
          </div>
        </div>

        </Show>
        <div class="rowflex">
          <div class="field-label">Примечание:</div>
          <input class="input" value={d().notes} onInput={(e) => setField('notes', { notes: e.currentTarget.value })} />
        </div>
        <div class="rowflex" style={{ gap: '16px' }}>
          <Check text="реквизиты" checked={reqOpen()} onToggle={setReqOpen} />
          <Check text="проценты" checked={intOpen()} onToggle={setIntOpen} />
        </div>
      </div>
      <EditActions
        adding={state.settingsAccAdding}
        onAdd={() => void send('on_settings_acc_add')}
        onDelete={() => void send('on_settings_acc_delete')}
        onSave={() => void send('on_settings_acc_save')}
        onCancel={() => void send('on_settings_acc_cancel')}
      />
    </>
  );
}

function CategoriesTab() {
  const d = () => state.settingsCatDraft;
  const setField = (field: string, p: Partial<typeof d>) => {
    void patchOne('settingsCatDraft', { ...d(), ...p });
    void send('on_settings_cat_field_changed', { f: field });
  };
  return (
    <>
      <RefList items={state.settingsCats as ComboItem[]} selected={state.settingsCatSelect} onSelect={(i) => void send('on_settings_cat_selected', { id: i })} />
      <div class="vsep" />
      <div class="form-col">
        <div class="rowflex">
          <div class="field-label">Название:</div>
          <input class="input" value={d().name} onInput={(e) => setField('name', { name: e.currentTarget.value })} />
        </div>
        <div class="rowflex">
          <div class="field-label">Принадлежность:</div>
          <input class="input" value={d().belongsTo} onInput={(e) => setField('belongs-to', { belongsTo: e.currentTarget.value })} />
        </div>
        <Check
          text="признак подотчетных средств"
          checked={d().sublevel}
          onToggle={(v) => setField('sublevel', { sublevel: v })}
        />
        <div class="rowflex">
          <div class="field-label">Примечание:</div>
          <input class="input" value={d().notes} onInput={(e) => setField('notes', { notes: e.currentTarget.value })} />
        </div>
        <div class="groupbox">
          <div class="muted" style={{ 'font-size': '12px', 'font-weight': 600 }}>
            Направление
          </div>
          <Radios
            items={[
              { id: 0, text: 'расходная' },
              { id: 1, text: 'приходная' },
              { id: 2, text: 'перевод со счета' },
            ]}
            value={d().direction}
            onPick={(id) => void send('on_settings_cat_direction_changed', { d: Number(id) })}
          />
        </div>
      </div>
      <EditActions
        adding={state.settingsCatAdding}
        onAdd={() => void send('on_settings_cat_add')}
        onDelete={() => void send('on_settings_cat_delete')}
        onSave={() => void send('on_settings_cat_save')}
        onCancel={() => void send('on_settings_cat_cancel')}
      />
    </>
  );
}

function DestinationsTab() {
  const d = () => state.settingsDestDraft;
  const setField = (field: string, p: Partial<typeof d>) => {
    void patchOne('settingsDestDraft', { ...d(), ...p });
    void send('on_settings_dest_field_changed', { f: field });
  };
  return (
    <>
      <RefList items={state.settingsDests as ComboItem[]} selected={state.settingsDestSelect} onSelect={(i) => void send('on_settings_dest_selected', { id: i })} />
      <div class="vsep" />
      <div class="form-col">
        <div class="rowflex">
          <div class="field-label">Название:</div>
          <input class="input" value={d().name} onInput={(e) => setField('name', { name: e.currentTarget.value })} />
        </div>
        <div class="rowflex">
          <div class="field-label">Принадлежность:</div>
          <input class="input" value={d().belongsTo} onInput={(e) => setField('belongs-to', { belongsTo: e.currentTarget.value })} />
        </div>
        <Check text="признак подразделения" checked={d().sublevel} onToggle={(v) => setField('sublevel', { sublevel: v })} />
        <div class="rowflex">
          <div class="field-label">Примечание:</div>
          <input class="input" value={d().notes} onInput={(e) => setField('notes', { notes: e.currentTarget.value })} />
        </div>
      </div>
      <EditActions
        adding={state.settingsDestAdding}
        onAdd={() => void send('on_settings_dest_add')}
        onDelete={() => void send('on_settings_dest_delete')}
        onSave={() => void send('on_settings_dest_save')}
        onCancel={() => void send('on_settings_dest_cancel')}
      />
    </>
  );
}

function AddressesTab() {
  const d = () => state.settingsAddrDraft;
  const setField = (field: string, p: Partial<typeof d>) => {
    void patchOne('settingsAddrDraft', { ...d(), ...p });
    void send('on_settings_addr_field_changed', { f: field });
  };
  return (
    <>
      <RefList items={state.settingsAddrs as ComboItem[]} selected={state.settingsAddrSelect} onSelect={(i) => void send('on_settings_addr_selected', { id: i })} />
      <div class="vsep" />
      <div class="form-col">
        <div class="rowflex">
          <div class="field-label">Название:</div>
          <input class="input" value={d().name} onInput={(e) => setField('name', { name: e.currentTarget.value })} />
        </div>
        <div class="rowflex">
          <div class="field-label">Принадлежность:</div>
          <input class="input" value={d().belongsTo} onInput={(e) => setField('belongs-to', { belongsTo: e.currentTarget.value })} />
        </div>
        <Check text="признак подразделения" checked={d().sublevel} onToggle={(v) => setField('sublevel', { sublevel: v })} />
        <div class="rowflex">
          <div class="field-label">Примечание:</div>
          <input class="input" value={d().notes} onInput={(e) => setField('notes', { notes: e.currentTarget.value })} />
        </div>

        <div class="groupbox">
          <div class="group-title">Реквизиты</div>
          <div class="rowflex">
            <div class="field-label">Полное название:</div>
            <input class="input" value={d().fullName} onInput={(e) => setField('full-name', { fullName: e.currentTarget.value })} />
          </div>
          <div class="rowflex">
            <div class="field-label">Номер счета:</div>
            <input class="input" value={d().number} onInput={(e) => setField('number', { number: e.currentTarget.value })} />
            <div class="field-label">ИНН:</div>
            <input class="input" style={{ width: '140px', flex: '0 0 auto' }} value={d().inn} onInput={(e) => setField('inn', { inn: e.currentTarget.value })} />
          </div>
          <div class="rowflex">
            <div class="field-label">Корр/с:</div>
            <input class="input" value={d().korr} onInput={(e) => setField('korr', { korr: e.currentTarget.value })} />
            <div class="field-label">БИК:</div>
            <input class="input" style={{ width: '140px', flex: '0 0 auto' }} value={d().bik} onInput={(e) => setField('bik', { bik: e.currentTarget.value })} />
          </div>
          <div class="rowflex">
            <div class="field-label">Банк:</div>
            <input class="input" value={d().bank} onInput={(e) => setField('bank', { bank: e.currentTarget.value })} />
          </div>
          <div class="rowflex">
            <div class="field-label">Коды: по ОКОНХ:</div>
            <input class="input" value={d().okonh} onInput={(e) => setField('okonh', { okonh: e.currentTarget.value })} />
            <div class="field-label">ОКПО:</div>
            <input class="input" style={{ width: '140px', flex: '0 0 auto' }} value={d().okpo} onInput={(e) => setField('okpo', { okpo: e.currentTarget.value })} />
          </div>
          <div class="rowflex">
            <div class="field-label">Юр. адрес:</div>
            <input class="input" value={d().legalAddress} onInput={(e) => setField('legal-address', { legalAddress: e.currentTarget.value })} />
          </div>
          <div class="rowflex">
            <div class="field-label">Телефон:</div>
            <input class="input" value={d().phone} onInput={(e) => setField('phone', { phone: e.currentTarget.value })} />
            <div class="field-label">Факс:</div>
            <input class="input" style={{ width: '140px', flex: '0 0 auto' }} value={d().fax} onInput={(e) => setField('fax', { fax: e.currentTarget.value })} />
          </div>
        </div>
      </div>
      <EditActions
        adding={state.settingsAddrAdding}
        onAdd={() => void send('on_settings_addr_add')}
        onDelete={() => void send('on_settings_addr_delete')}
        onSave={() => void send('on_settings_addr_save')}
        onCancel={() => void send('on_settings_addr_cancel')}
      />
    </>
  );
}

function CurrenciesTab() {
  const d = () => state.settingsCurDraft;
  const setField = (field: string, p: Partial<typeof d>) => {
    void patchOne('settingsCurDraft', { ...d(), ...p });
    void send('on_settings_cur_field_changed', { f: field });
  };
  return (
    <>
      <RefList width={240} items={state.settingsCurList as ComboItem[]} selected={state.settingsCurSelect} onSelect={(i) => void send('on_settings_cur_selected', { id: i })} />
      <div class="vsep" />
      <div class="form-col">
        <div class="rowflex">
          <div class="field-label">Название:</div>
          <input class="input" value={d().name} onInput={(e) => setField('name', { name: e.currentTarget.value })} />
        </div>
        <div class="rowflex" style={{ gap: '14px' }}>
          <Check text="не использовать" checked={d().disabled} onToggle={(v) => setField('disabled', { disabled: v })} />
          <Check text="национальная валюта" checked={d().isNational} onToggle={(v) => setField('is-national', { isNational: v })} />
          <Check text="деноминировать" checked={d().denominate} onToggle={(v) => setField('denominate', { denominate: v })} />
        </div>
        <div class="rowflex">
          <div class="field-label">Обозначение:</div>
          <input class="input" style={{ width: '180px', flex: '0 0 auto' }} value={d().symbol} onInput={(e) => setField('symbol', { symbol: e.currentTarget.value })} />
          <div class="field-label">ISO код:</div>
          <input class="input" style={{ width: '100px', flex: '0 0 auto' }} value={d().iso} onInput={(e) => setField('iso', { iso: e.currentTarget.value })} />
          <div class="field-label">Знаков:</div>
          <input class="input" style={{ width: '100px', flex: '0 0 auto' }} value={d().digits} onInput={(e) => setField('digits', { digits: e.currentTarget.value })} />
        </div>
        <div class="rowflex">
          <div class="field-label">Примечание:</div>
          <input class="input" value={d().notes} onInput={(e) => setField('notes', { notes: e.currentTarget.value })} />
        </div>
        <div class="hr" />
        <div class="rowflex" style={{ gap: '8px' }}>
          <Check text="курс валюты" checked={state.settingsRates} onToggle={(v) => void send('on_settings_rates_toggled', { v })} />
          <span class="spacer" />
          <Show when={state.settingsRates} fallback={
            <>
              <Btn text="Добавить..." enabled={!state.settingsCurAdding} onClick={() => void send('on_settings_cur_add')} />
              <Btn text="Удалить..." enabled={!state.settingsCurAdding} onClick={() => void send('on_settings_cur_delete')} />
              <Show when={state.settingsCurAdding}>
                <Btn text="Сохранить" primary onClick={() => void send('on_settings_cur_save')} />
                <Btn text="Не сохранять" onClick={() => void send('on_settings_cur_cancel')} />
              </Show>
            </>
          }>
            <>
              <Btn text="Добавить" enabled={!state.settingsCurRateLoading} onClick={() => void send('on_settings_cur_rate_add')} />
              <Btn text="Удалить" enabled={!state.settingsCurRateLoading} onClick={() => void send('on_settings_cur_rate_delete')} />
              <Btn text="Загрузить" enabled={!state.settingsCurRateLoading} onClick={() => void send('on_settings_cur_rate_load')} />
            </>
          </Show>
        </div>

        <div class="rowflex" style={{ gap: '0' }}>
          <div class="listrow" style={{ width: '140px', background: 'var(--header-bg)', 'justify-content': 'center' }}>Дата</div>
          <div class="listrow" style={{ width: '90px', background: 'var(--header-bg)', 'justify-content': 'center' }}>Рубли</div>
          <div class="listrow" style={{ flex: '1', background: 'var(--header-bg)', 'justify-content': 'center' }}>{d().name}</div>
        </div>
        <div class="listbox" style={{ 'max-height': '180px' }}>
          <For each={state.settingsCurRates}>
            {(r, i) => (
              <div class="rowflex" style={{ gap: '0' }}>
                <input
                  class="input"
                  style={{ width: '140px', 'border-radius': '0' }}
                  value={r.date}
                  onChange={(e) => void send('on_settings_cur_rate_cell_changed', { row: i(), col: 0, val: e.currentTarget.value })}
                  onFocus={() => void send('on_settings_cur_rate_selected', { idx: i() })}
                />
                <input
                  class="input"
                  style={{ width: '90px', 'border-radius': '0' }}
                  value={r.nominal}
                  onChange={(e) => void send('on_settings_cur_rate_cell_changed', { row: i(), col: 1, val: e.currentTarget.value })}
                />
                <input
                  class="input"
                  value={r.rub}
                  onChange={(e) => void send('on_settings_cur_rate_cell_changed', { row: i(), col: 2, val: e.currentTarget.value })}
                />
              </div>
            )}
          </For>
        </div>
        <div class="hint">{state.settingsCurStatus}</div>
      </div>
    </>
  );
}

function FlagsTab(props: { onColor: () => void }) {
  const d = () => state.settingsFlagDraft;
  const setField = (field: string, p: Partial<typeof d>) => {
    void patchOne('settingsFlagDraft', { ...d(), ...p });
    void send('on_settings_flag_field_changed', { f: field });
  };
  return (
    <>
      <RefList items={state.settingsFlags as ComboItem[]} selected={state.settingsFlagSelect} onSelect={(i) => void send('on_settings_flag_selected', { id: i })} />
      <div class="vsep" />
      <div class="form-col">
        <div class="rowflex">
          <div class="field-label">Название:</div>
          <input class="input" value={d().name} onInput={(e) => setField('name', { name: e.currentTarget.value })} />
        </div>
        <div class="rowflex">
          <div class="field-label">Значок:</div>
          <Combo width={220} items={FLAG_ICON_ITEMS} index={d().icon} onPick={(_i, item) => setField('icon', { icon: item.id })} />
          <Btn text="Цвет..." onClick={props.onColor} />
          <span
            style={{
              width: '24px',
              height: '24px',
              'border-radius': '4px',
              background: flagColor(d().color),
              border: '1px solid var(--border)',
            }}
          />
        </div>
        <div class="rowflex">
          <div class="field-label">Примечание:</div>
          <input class="input" value={d().notes} onInput={(e) => setField('notes', { notes: e.currentTarget.value })} />
        </div>
      </div>
      <EditActions
        adding={state.settingsFlagAdding}
        onAdd={() => void send('on_settings_flag_add')}
        onDelete={() => void send('on_settings_flag_delete')}
        onSave={() => void send('on_settings_flag_save')}
        onCancel={() => void send('on_settings_flag_cancel')}
      />
    </>
  );
}

const GENERAL_TABS = [
  { id: 0, title: 'Главные' },
  { id: 1, title: 'Пароль' },
  { id: 2, title: 'Сообщения' },
];

/** Окно «Настройка параметров». */
export function GeneralSettingsWindow() {
  const tab = () => state.generalSettingsTab;
  const b = (key: keyof typeof state, label: string) => (
    <Check text={label} checked={!!state[key]} onToggle={(v) => void patchOne(key, v as never)} />
  );

  return (
    <Dialog
      width={760}
      height={520}
      footer={
        <>
          <Btn text="Да" primary onClick={() => void send('on_general_settings_accept')} />
          <Btn text="Отменить" onClick={() => void send('on_general_settings_cancel')} />
          <Btn text="Справка" onClick={() => void send('on_settings_help')} />
        </>
      }
    >
      <div class="dialog-title" style={{ 'font-size': '15px' }}>
        Настройка параметров
      </div>
      <div class="hr" />
      <TabStrip tabs={GENERAL_TABS} active={tab()} onSelect={(i) => void send('on_general_settings_tab_selected', { idx: i })} showIcons />
      <div class="groupbox" style={{ flex: '1', overflow: 'auto' }}>
        <Show when={tab() === 0}>
          <div style={{ display: 'flex', 'flex-direction': 'column', gap: '8px' }}>
            <div class="group-title">Оформление списков</div>
            <div class="rowflex">{b('genStriped', 'полосатые строки')}</div>
            <div class="rowflex">
              <div class="field-label">Цвет полосы A:</div>
              <input
                class="input"
                type="number"
                style={{ width: '80px', flex: '0 0 auto' }}
                value={state.genColorA}
                onInput={(e) => void patchOne('genColorA', Number(e.currentTarget.value) || 0)}
              />
              <div class="field-label">B:</div>
              <input
                class="input"
                type="number"
                style={{ width: '80px', flex: '0 0 auto' }}
                value={state.genColorB}
                onInput={(e) => void patchOne('genColorB', Number(e.currentTarget.value) || 0)}
              />
            </div>
            <div class="hr" />
            <div class="group-title">Таблица операций</div>
            {b('genSortWithinDay', 'сортировать внутри дня')}
            {b('genThousandSep', 'разделять тысячи')}
            {b('genUseDebts', 'учитывать долги и ссуды')}
            <div class="hr" />
            <div class="group-title">Данные</div>
            {b('genBackupData', 'резервная копия при запуске')}
            {b('genAutosaveData', 'автосохранение')}
            <div class="rowflex">
              <Btn text="Настройка фильтра..." onClick={() => void send('on_settings_bookmark_filter_settings')} />
            </div>
          </div>
        </Show>
        <Show when={tab() === 1}>
          <div style={{ display: 'flex', 'flex-direction': 'column', gap: '8px' }}>
            {b('genPwdEnabled', 'защита базы паролем')}
            <div class="rowflex">
              <div class="field-label">Текущий пароль:</div>
              <input class="input" disabled value={state.genPwdOld} onInput={(e) => void patchOne('genPwdOld', e.currentTarget.value)} />
            </div>
            <div class="rowflex">
              <div class="field-label">Новый пароль:</div>
              <input class="input" disabled value={state.genPwdNew} onInput={(e) => void patchOne('genPwdNew', e.currentTarget.value)} />
            </div>
            <div class="rowflex">
              <div class="field-label">Повтор:</div>
              <input class="input" disabled value={state.genPwdConfirm} onInput={(e) => void patchOne('genPwdConfirm', e.currentTarget.value)} />
            </div>
            <div class="hint">
              Шифрование базы паролем не реализовано: защита данных возлагается на внешний контур (шифрованный том или контейнер).
            </div>
          </div>
        </Show>
        <Show when={tab() === 2}>
          <div style={{ display: 'flex', 'flex-direction': 'column', gap: '8px' }}>
            <div class="group-title">Подтверждения</div>
            {b('genConfirmDelOp', 'подтверждать удаление операции')}
            {b('genConfirmDelList', 'подтверждать удаление элемента списка')}
            {b('genConfirmAddBookmark', 'подтверждать добавление закладки')}
            {b('genConfirmExit', 'подтверждать выход')}
            {b('genConfirmSaveExit', 'подтверждать выход с сохранением')}
            <div class="hr" />
            <div class="group-title">Сообщения</div>
            {b('genMsgPeriodic', 'о периодических операциях')}
            {b('genMsgAccrual', 'о начислении процентов')}
            {b('genMsgDebtDue', 'о сроках возврата долгов')}
            {b('genMsgMarkAccrual', 'отмечать начисления меткой')}
            <div class="rowflex">
              <div class="field-label">Метка:</div>
              <Combo
                width={220}
                items={state.flags as never}
                index={state.genMsgMarkIdx}
                onPick={(i, item) => void patch({ genMsgMarkIdx: i })}
              />
            </div>
          </div>
        </Show>
      </div>
    </Dialog>
  );
}
