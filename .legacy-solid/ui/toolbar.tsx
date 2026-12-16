// Панель инструментов (перенос ui/toolbar.slint).

import { For, Show, createSignal } from 'solid-js';
import { icon } from '../icons';
import { send, state } from '../state';

type Btn = { id: string; icon: string; tip: string; enabled?: boolean } | 'sep';

// Состав и подсказки повторяют «Декарт 98»; нереализованные кнопки выключены.
const BUTTONS: Btn[] = [
  { id: 'new-doc', icon: 'new-doc', tip: 'Создать новый документ', enabled: false },
  { id: 'open', icon: 'open', tip: 'Открыть существующие данные', enabled: false },
  { id: 'save', icon: 'save', tip: 'Сохранить данные', enabled: false },
  'sep',
  { id: 'print', icon: 'print', tip: 'Напечатать текущий документ', enabled: false },
  { id: 'preview', icon: 'preview', tip: 'Предварительный просмотр', enabled: false },
  'sep',
  { id: 'copy', icon: 'copy', tip: 'Скопировать в Буфер', enabled: false },
  { id: 'cut', icon: 'cut', tip: 'Вырезать в Буфер', enabled: false },
  { id: 'paste', icon: 'paste', tip: 'Вставить из Буфера', enabled: false },
  'sep',
  { id: 'add-op', icon: 'add-op', tip: 'Добавить операцию' },
  { id: 'delete-op', icon: 'delete-op', tip: 'Удалить операцию' },
  { id: 'detail-op', icon: 'detail', tip: 'Детализировать операцию' },
  { id: 'undetail-op', icon: 'undetail', tip: 'Удалить детализацию' },
  'sep',
  { id: 'filter-toggle', icon: 'filter', tip: 'Включение/отключение фильтра' },
  { id: 'filter-settings', icon: 'props', tip: 'Настройка фильтра...' },
  { id: 'reports', icon: 'reports', tip: 'Формирование отчетов...' },
  { id: 'masters', icon: 'masters', tip: 'Мастера...' },
  { id: 'op-props', icon: 'settings', tip: 'Свойства текущей операции...' },
  { id: 'statement', icon: 'statement', tip: 'Получить выписку по счету...', enabled: false },
  { id: 'declaration', icon: 'declaration', tip: 'Налоговая декларация' },
];

export function Toolbar() {
  const [tip, setTip] = createSignal<string | null>(null);

  const act = (id: string) => void send('on_toolbar_action', { id });

  return (
    <div class={`toolbar${state.viewBigButtons ? ' big' : ''}${state.viewBwButtons ? ' bw' : ''}`}>
      <For each={BUTTONS}>
        {(b) => (
          <Show when={b !== 'sep'} fallback={<div class="tool-sep" />}>
            <button
              class="tool-btn"
              disabled={(b as { enabled?: boolean }).enabled === false}
              onMouseEnter={() => setTip(state.viewTooltips ? (b as { tip: string }).tip : null)}
              onMouseLeave={() => setTip(null)}
              onClick={() => act((b as { id: string }).id)}
            >
              <img src={icon((b as { icon: string }).icon)} alt="" />
              <Show when={tip() === (b as { tip: string }).tip}>
                <span class="tooltip">{tip()}</span>
              </Show>
            </button>
          </Show>
        )}
      </For>
      <div class="spacer" />
      <button
        class="tool-btn"
        onMouseEnter={() => setTip(state.viewTooltips ? 'О программе' : null)}
        onMouseLeave={() => setTip(null)}
        onClick={() => act('about')}
      >
        <img src={icon('about')} alt="" />
        <Show when={tip() === 'О программе'}>
          <span class="tooltip">О программе</span>
        </Show>
      </button>
    </div>
  );
}
