<script lang="ts">
	import { appState, send, patchOne } from '$lib/state/store.svelte';
	import DialogShell from '$lib/components/DialogShell.svelte';
	import Field from '$lib/components/Field.svelte';
	import type { FilterSettings } from '$lib/generated/types';

	const PERIOD_ITEMS = [
		'Выберите даты:', 'Весь период', 'Сегодня', 'Вчера', 'Текущая неделя', 'Прошлая неделя',
		'Текущий месяц', 'Прошлый месяц', 'Текущий квартал', 'Прошлый квартал', 'Текущий год',
		'Прошлый год', 'Завтра', 'Будущая неделя', 'Будущий месяц', 'Будущий квартал', 'Будущий год',
		'До текущего момента', 'От текущего момента',
	];
	const LIST_TYPES = ['Счета/карты', 'Категории', 'Назначения', 'Адресаты', 'Метки'];

	const f = $derived(appState.filterSettings as FilterSettings);

	function setF(p: Partial<FilterSettings>) {
		void patchOne('filterSettings', { ...f, ...p });
	}
</script>

<DialogShell title="Настройка фильтра" width={800}>
	<div class="settings-col">
		<div class="boxed">
			<div class="muted strong">Взять параметры из шаблона</div>
			<select class="input" value={appState.filterTemplateIdx} onchange={(e) => void send('on_fs_template_selected', { id: Number(e.currentTarget.value) })}>
				{#each appState.filterTemplates ?? [] as t, i (`${t.id}#${i}`)}<option value={i}>{t.text}</option>{/each}
			</select>
			<div class="inline">
				<button class="btn small" disabled={appState.filterTemplateIdx < 0} onclick={() => void send('on_fs_template_save')}>Сохранить</button>
				<button class="btn small" onclick={() => void send('on_fs_template_new')}>Новый</button>
				<button class="btn small" disabled={appState.filterTemplateIdx < 0} onclick={() => void send('on_fs_template_delete')}>Удалить</button>
			</div>
		</div>

		<div class="boxed">
			<div class="muted strong">Период</div>
			<select
				class="input"
				value={appState.filterPeriodIdx}
				onchange={(e) => {
					const i = Number(e.currentTarget.value);
					void patchOne('filterPeriodIdx', i);
					void send('on_fs_period_changed', { id: i });
				}}
			>
				{#each PERIOD_ITEMS as label, i (label)}<option value={i}>{label}</option>{/each}
			</select>
			<div class="inline">
				<span>От:</span>
				<input class="input w140" value={f.from} oninput={(e) => setF({ from: e.currentTarget.value })} />
				<span>До:</span>
				<input class="input w140" value={f.to} oninput={(e) => setF({ to: e.currentTarget.value })} />
			</div>
		</div>

		<div class="filter-top">
			<div>
				<div class="muted strong">Выбрать</div>
				<div class="radio-col">
					{#each ['Всё', 'Расходы', 'Доходы'] as label, i (label)}
						<label class="check-row"><input type="radio" name="fs-direction" checked={f.direction === i} onchange={() => setF({ direction: i })} />{label}</label>
					{/each}
				</div>
			</div>
			<div class="vsep"></div>
			<div class="pane-form">
				<span class="muted">Валюта:</span>
				<select class="input w220" value={appState.filterCurrencyIdx} onchange={(e) => void send('on_fs_currency_changed', { id: Number(e.currentTarget.value) })}>
					{#each appState.filterCurrencies ?? [] as c, i (`${c.id}#${i}`)}<option value={i}>{c.text}</option>{/each}
				</select>
				<label class="check-row"><input type="checkbox" checked={f.sumEnabled} onchange={(e) => setF({ sumEnabled: e.currentTarget.checked })} />Сумма</label>
				<div class="inline">
					<span class="muted">от</span>
					<input class="input w90" disabled={!f.sumEnabled} value={f.sumFrom} oninput={(e) => setF({ sumFrom: e.currentTarget.value })} />
					<span class="muted">до</span>
					<input class="input w90" disabled={!f.sumEnabled} value={f.sumTo} oninput={(e) => setF({ sumTo: e.currentTarget.value })} />
				</div>
			</div>
		</div>

		<div class="boxed">
			<div class="muted strong">Фильтр</div>
			<div class="filter-top">
				<div class="radio-col">
					{#each LIST_TYPES as label, i (label)}
						<label class="check-row">
							<input
								type="radio"
								name="fs-list-type"
								checked={f.listType === i}
								onchange={() => {
									void send('on_fs_list_type_changed', { t: i });
								}}
							/>
							{label}
						</label>
					{/each}
				</div>
				<div class="vsep"></div>
				<div class="pane-form">
					<label class="check-row">
						<input type="checkbox" checked={f.excludeAll} onchange={(e) => setF({ excludeAll: e.currentTarget.checked })} />
						Выбрать все, за исключением
					</label>
					<div class="list-pane check-list">
						{#each appState.filterList ?? [] as item, i (`${item.id}#${i}`)}
							<label class="check-row">
								<input type="checkbox" checked={!!appState.filterChecked?.[i]} onchange={(e) => void send('on_fs_check_toggled', { i, c: e.currentTarget.checked })} />
								{item.text}
							</label>
						{/each}
					</div>
					<div class="inline">
						<button class="btn small" onclick={() => void send('on_fs_select_all')}>Выбрать все</button>
						<button class="btn small" onclick={() => void send('on_fs_clear_all')}>Очистить</button>
						<label class="check-row">
							<input type="checkbox" checked={f.addNewAccounts} onchange={(e) => setF({ addNewAccounts: e.currentTarget.checked })} />
							Добавлять новые счета
						</label>
					</div>
				</div>
			</div>
		</div>

		<p class="dialog-note">Фильтр будет применён к выбранной закладке.</p>
	</div>

	{#snippet footer()}
		<div class="modal-footer">
			<button class="btn" onclick={() => void send('on_fs_cancel')}>Отменить</button>
			<button class="btn primary" onclick={() => void send('on_fs_save')}>Да</button>
		</div>
	{/snippet}
</DialogShell>
