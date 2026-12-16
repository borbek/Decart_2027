<script lang="ts">
	import { appState, send, patch, patchOne } from '$lib/state/store.svelte';
	import DialogShell from '$lib/components/DialogShell.svelte';
	import Field from '$lib/components/Field.svelte';
	import type { ReportSettingsDraft } from '$lib/generated/types';

	const REPORT_TYPES = ['Выписка по счету', 'Динамика операций', 'Структура операций', 'Общий баланс', 'Раскладка'];
	const PERIODS = ['Весь период', 'Месяц', 'Квартал', 'Год', 'Произвольный'];
	const CHART_DIMS = ['категории', 'назначения', 'адресаты', 'метки'];
	const CHART_PERIODS = ['как в отчёте', 'текущий год', '12 месяцев', '6 месяцев', 'текущий квартал'];
	const LAYOUT_SPLIT = ['даты — строки', 'суммы — строки'];
	const LAYOUT_INTERVAL = ['день', 'неделя', 'месяц', 'квартал', 'год'];
	const FILTER_TYPES = ['Счета/карты', 'Категории', 'Назначения', 'Адреса', 'Метки'];

	const d = $derived(appState.reportDraft as ReportSettingsDraft);

	function setD(p: Partial<ReportSettingsDraft>) {
		void patchOne('reportDraft', { ...d, ...p });
	}
</script>

<DialogShell title="Настройка параметров для отчета" width={720}>
	<div class="dialog-form">
		<Field label="Отчёт:">
			<select
				class="input"
				value={appState.reportIdxType}
				onchange={(e) => {
					const i = Number(e.currentTarget.value);
					void patch({ reportIdxType: i, reportDraft: { ...d, reportType: i } });
				}}
			>
				{#each REPORT_TYPES as label, i (label)}<option value={i}>{label}</option>{/each}
			</select>
		</Field>
		<Field label="Период:">
			<select
				class="input"
				value={appState.reportIdxPeriod}
				onchange={(e) => {
					const i = Number(e.currentTarget.value);
					void patchOne('reportIdxPeriod', i);
					void send('on_report_period_picked', { id: i });
				}}
			>
				{#each PERIODS as label, i (label)}<option value={i}>{label}</option>{/each}
			</select>
		</Field>
		<Field label="Период с:">
			<input class="input w140" value={d.from} oninput={(e) => setD({ from: e.currentTarget.value })} />
		</Field>
		<Field label="по:">
			<input class="input w140" value={d.to} oninput={(e) => setD({ to: e.currentTarget.value })} />
		</Field>
		<Field label="Валюта отчёта:">
			<div class="inline">
				<input type="checkbox" checked={d.currencyId > 0} onchange={(e) => void send('on_report_currency_enabled', { on: e.currentTarget.checked })} />
				<select
					class="input w220"
					value={appState.reportIdxCurrency}
					onchange={(e) => {
						const i = Number(e.currentTarget.value);
						void patch({ reportIdxCurrency: i, reportDraft: { ...d, currencyId: appState.currencies[i]?.id ?? 0 } });
					}}
				>
					{#each appState.currencies ?? [] as c, i (c.id)}<option value={i}>{c.text}</option>{/each}
				</select>
			</div>
		</Field>
		<Field label=" ">
			<label class="check-row">
				<input type="checkbox" checked={d.includeUnconfirmed} onchange={(e) => setD({ includeUnconfirmed: e.currentTarget.checked })} />
				Включать неподтверждённые
			</label>
		</Field>

		{#if d.reportType === 1 || d.reportType === 2}
			<Field label="Разрез графика:">
				<div class="inline">
					<select class="input w150" value={d.chartDim} onchange={(e) => setD({ chartDim: Number(e.currentTarget.value) })}>
						{#each CHART_DIMS as label, i (label)}<option value={i}>{label}</option>{/each}
					</select>
					<span>Период:</span>
					<select class="input w160" value={d.chartPeriod} onchange={(e) => setD({ chartPeriod: Number(e.currentTarget.value) })}>
						{#each CHART_PERIODS as label, i (label)}<option value={i}>{label}</option>{/each}
					</select>
				</div>
			</Field>
		{/if}

		{#if d.reportType === 4}
			<Field label="Раскладка:">
				<div class="inline">
					<select class="input w150" value={d.layoutSplit} onchange={(e) => setD({ layoutSplit: Number(e.currentTarget.value) })}>
						{#each LAYOUT_SPLIT as label, i (label)}<option value={i}>{label}</option>{/each}
					</select>
					<select class="input w120" value={d.layoutInterval} onchange={(e) => setD({ layoutInterval: Number(e.currentTarget.value) })}>
						{#each LAYOUT_INTERVAL as label, i (label)}<option value={i}>{label}</option>{/each}
					</select>
				</div>
			</Field>
			<Field label="Градации:">
				<div class="inline">
					<input class="input w80" value={d.layoutCount} oninput={(e) => setD({ layoutCount: Number(e.currentTarget.value) || 2 })} />
					<span>шаг:</span>
					<input class="input w110" value={d.layoutStep} oninput={(e) => setD({ layoutStep: e.currentTarget.value })} />
				</div>
			</Field>
		{/if}

		<Field label="Направление:">
			<div class="radio-row">
				{#each ['Всё', 'Расходы', 'Доходы'] as label, i (label)}
					<label class="check-row">
						<input type="radio" name="report-direction" checked={d.direction === i} onchange={() => setD({ direction: i })} />
						{label}
					</label>
				{/each}
			</div>
		</Field>
	</div>

	<div class="inline section-inline">
		<b>Фильтр</b>
		<select
			class="input w180"
			value={appState.reportFilterType}
			onchange={(e) => void send('on_report_list_type_changed', { t: Number(e.currentTarget.value) })}
		>
			{#each FILTER_TYPES as label, i (label)}<option value={i}>{label}</option>{/each}
		</select>
		<button class="btn small" onclick={() => void send('on_report_filter_all')}>Выбрать всё</button>
		<button class="btn small" onclick={() => void send('on_report_filter_clear')}>Очистить</button>
	</div>
	<div class="list-pane report-filter-pane">
		{#each appState.reportFilterItems ?? [] as it, i (`${it.id}#${i}`)}
			<label class="check-row">
				<input type="checkbox" checked={!!appState.reportFilterChecked?.[i]} onchange={(e) => void send('on_report_filter_check', { i, c: e.currentTarget.checked })} />
				{it.text}
			</label>
		{/each}
	</div>

	<label class="check-row">
		<input type="checkbox" checked={d.addNewAccounts} onchange={(e) => setD({ addNewAccounts: e.currentTarget.checked })} />
		Добавлять новые счета
	</label>

	<div class="dialog-form">
		<Field label="Сумма от:">
			<input class="input w140" value={d.sumFrom} oninput={(e) => setD({ sumFrom: e.currentTarget.value })} />
		</Field>
		<Field label="до:">
			<input class="input w140" value={d.sumTo} oninput={(e) => setD({ sumTo: e.currentTarget.value })} />
		</Field>
	</div>

	<div class="section-label">Взять параметры из шаблона</div>
	<div class="list-pane template-pane">
		{#each appState.templates ?? [] as t, i (`${t.id}#${i}`)}
			<button
				class="list-pane-row"
				data-selected={i === appState.reportIdxTemplate}
				onclick={() => {
					void patchOne('reportIdxTemplate', i);
					void send('on_report_template_action', { a: 'load' });
				}}
			>
				{t.text}
			</button>
		{/each}
	</div>
	<div class="inline">
		<button class="btn small" onclick={() => void send('on_report_template_action', { a: 'save' })}>Сохранить</button>
		<button class="btn small" onclick={() => void send('on_report_template_action', { a: 'new' })}>Новый</button>
		<button class="btn small" onclick={() => void send('on_report_template_action', { a: 'delete' })}>Удалить</button>
	</div>

	{#snippet footer()}
		<div class="modal-footer">
			<button class="btn" onclick={() => void send('on_settings_help')}>Справка</button>
			<button class="btn" onclick={() => void send('on_report_cancel')}>Отменить</button>
			<button class="btn primary" onclick={() => void send('on_report_save')}>Да</button>
		</div>
	{/snippet}
</DialogShell>
