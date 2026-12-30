<script lang="ts">
	import { onMount } from 'svelte';
	import { appState, readCommand, send } from '$lib/state/store.svelte';
	import DialogShell from '$lib/components/DialogShell.svelte';
	import { money } from '$lib/format';
	import type { ReportRow, ReportViewData } from '$lib/generated/types';

	const HEADERS = ['Колонка1', 'Колонка2', 'Колонка3', 'Колонка4', 'Колонка5', 'Колонка6'];
	const TABS = ['Выписка', 'Динамика', 'Структура', 'Общий баланс'];

	function headers(title: string): string[] {
		if (title === 'Выписка по счету') return ['Дата', 'Содержание', 'Сумма', 'Категория', 'Адресат', 'Адрес'];
		if (title === 'Общий баланс') return ['Категория', 'Приход', 'Расход', 'Сальдо', '', ''];
		return HEADERS;
	}

	// Данные отчёта читаются типизированной read-командой (DTO), а не патчами;
	// через патчи приходит только UI-состояние (видимость, вкладка).
	let data = $state<ReportViewData | null>(null);
	onMount(async () => {
		data = await readCommand<ReportViewData>('report_view_data');
	});

	const title = $derived(data?.title ?? '');
	const bars = $derived(data?.bars ?? []);
	const maxValue = $derived(Math.max(1, data?.maxValue || 1));
	const rows = $derived(data?.rows ?? []);
	const barWidth = $derived(bars.length ? Math.min(64, 600 / bars.length) : 0);

	function barX(i: number): number {
		const span = bars.length ? 620 / bars.length : 0;
		return 20 + i * span + (span - barWidth) / 2;
	}

	function barH(value: number): number {
		return Math.max(1, (value / maxValue) * 180);
	}

	function showRow(r: ReportRow): boolean {
		return !!(r.c1 || r.c2 || r.c3 || r.c4 || r.c5 || r.c6);
	}
</script>

<DialogShell {title} width={1100}>
	<div class="tabs-strip">
		{#each TABS as label, i (label)}
			<button class="tabs-tab" class:active={appState.reportTab === i} onclick={() => void send('on_report_tab_selected', { tab: i })}>{label}</button>
		{/each}
	</div>

	{#if appState.reportTab === 1}
		<div class="report-chart">
			{#if bars.length}
				<svg viewBox="0 0 640 230" class="bar-chart" role="img" aria-label="Динамика операций">
					<line x1="20" y1="205" x2="620" y2="205" class="chart-axis" />
					{#each bars as b, i (b.label + i)}
						<rect
							x={barX(i)}
							y={205 - barH(b.value)}
							width={barWidth}
							height={barH(b.value)}
							fill={b.color}
							rx="2"
						>
							<title>{b.label}: {money(b.value)}</title>
						</rect>
						<text x={barX(i) + barWidth / 2} y="220" text-anchor="middle" class="chart-label">{b.label}</text>
					{/each}
				</svg>
			{:else}
				<div class="report-chart-empty">Нет данных для графика</div>
			{/if}
		</div>
	{/if}

	<div class="report-scroll">
		<table class="report-table-grid">
			<thead>
				<tr>
					{#each headers(title) as h, i (h + i)}
						<th>{h}</th>
					{/each}
				</tr>
			</thead>
			<tbody>
				{#each rows as r, i (i)}
					{#if showRow(r)}
						<tr>
							<td>{r.c1}</td>
							<td>{r.c2}</td>
							<td class="cell-right">{r.c3}</td>
							<td>{r.c4}</td>
							<td>{r.c5}</td>
							<td>{r.c6}</td>
						</tr>
					{/if}
				{/each}
			</tbody>
		</table>
	</div>

	{#snippet footer()}
		<div class="modal-footer">
			<button class="btn" onclick={() => void send('on_report_print_pdf')}>Печать</button>
			<button class="btn" onclick={() => void send('on_report_export_word')}>Word</button>
			<button class="btn" onclick={() => void send('on_report_export_excel')}>Excel</button>
			<button class="btn" onclick={() => void send('on_report_export_csv')}>CSV</button>
			<button class="btn" onclick={() => void send('on_report_export_html')}>HTML</button>
			<button class="btn" onclick={() => void send('on_report_close')}>Закрыть</button>
		</div>
	{/snippet}
</DialogShell>
