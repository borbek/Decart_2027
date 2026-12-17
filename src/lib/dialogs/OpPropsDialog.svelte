<script lang="ts">
	import { appState, send, patch, patchOne } from '$lib/state/store.svelte';
	import DialogShell from '$lib/components/DialogShell.svelte';
	import Field from '$lib/components/Field.svelte';
	import type { OpPropsDraft } from '$lib/generated/types';

	const PERIODS = ['год', 'квартал', 'месяц', 'неделя', 'день'];
	const d = $derived(appState.opPropsDraft as OpPropsDraft);
	const all = $derived(appState.opPropsOnlyTab === -1);
	const showGeneral = $derived(all || appState.opPropsOnlyTab === 0);
	const showPeriod = $derived(all || appState.opPropsOnlyTab === 1);

	function setD(p: Partial<OpPropsDraft>) {
		void patchOne('opPropsDraft', { ...d, ...p });
	}

	function tab(i: number) {
		void send('on_op_props_tab_selected', { i });
	}
</script>

<DialogShell title="Свойства операции" width={600}>
	<div class="tabs-strip">
		{#if showGeneral}
			<button class="tabs-tab" class:active={appState.opPropsActiveTab === 0} onclick={() => tab(0)}>Общие</button>
		{/if}
		{#if showPeriod}
			<button class="tabs-tab" class:active={appState.opPropsActiveTab === 1} onclick={() => tab(1)}>Периодичность</button>
		{/if}
	</div>

	{#if appState.opPropsActiveTab === 0 && showGeneral}
		<table class="info-grid">
			<tbody>
				<tr><th>Дата операции</th><td>{appState.opPropsInfoDate}</td></tr>
				<tr><th>Категории</th><td>{appState.opPropsInfoCategory}</td></tr>
				<tr><th>Адресат</th><td>{appState.opPropsInfoAddress}</td></tr>
				<tr><th>Назначение</th><td>{appState.opPropsInfoDestination}</td></tr>
			</tbody>
		</table>

		<div class="section-label">Метки операции</div>
		<div class="flags-list tall">
			{#each appState.flagItems ?? [] as f, i (f.id)}
				<label class="check-row">
					<input
						type="checkbox"
						checked={!!appState.opPropsFlagsChecked?.[i]}
						onchange={(e) => void send('on_op_props_flag_toggled', { i, v: e.currentTarget.checked })}
					/>
					{f.name}
				</label>
			{/each}
		</div>
		<div class="inline">
			<button class="btn small" onclick={() => void send('on_op_props_select_all')}>Выбрать все</button>
			<button class="btn small" onclick={() => void send('on_op_props_clear_all')}>Очистка</button>
			<button class="btn small" onclick={() => void send('on_op_props_settings')}>Настройка</button>
		</div>
	{:else if showPeriod}
		<div class="dialog-form">
			<Field label=" ">
				<label class="check-row">
					<input type="checkbox" checked={d.periodic} onchange={(e) => setD({ periodic: e.currentTarget.checked })} />
					периодическая операция
				</label>
			</Field>
			<Field label="период:">
				<div class="inline">
					<input
						class="input w80"
						disabled={!d.periodic}
						value={d.interval}
						oninput={(e) => setD({ interval: e.currentTarget.value })}
					/>
					<select
						class="input w150"
						disabled={!d.periodic}
						value={appState.opPropsPeriodIndex}
						onchange={(e) => void patchOne('opPropsPeriodIndex', Number(e.currentTarget.value))}
					>
						{#each PERIODS as p, i (p)}<option value={i}>{p}</option>{/each}
					</select>
				</div>
			</Field>
			<Field label=" ">
				<label class="check-row">
					<input type="checkbox" checked={d.markSeq} onchange={(e) => setD({ markSeq: e.currentTarget.checked })} />
					отмечать последовательность меткой
				</label>
			</Field>
			<Field label="метка:">
				<select
					class="input w220"
					disabled={!d.periodic || !d.markSeq}
					value={appState.opPropsSeqIndex}
					onchange={(e) => {
						const id = Number(e.currentTarget.value);
						void patch({
							opPropsSeqIndex: (appState.flags ?? []).findIndex((f) => f.id === id),
							opPropsDraft: { ...d, seqFlagId: id },
						});
					}}
				>
					<option value={-1}>—</option>
					{#each appState.flags ?? [] as f, i (f.id)}<option value={i}>{f.text}</option>{/each}
				</select>
			</Field>
			<Field label=" ">
				<label class="check-row">
					<input type="checkbox" checked={d.seqEnd} onchange={(e) => setD({ seqEnd: e.currentTarget.checked })} />
					закончить последовательность
				</label>
			</Field>
		</div>
	{/if}

	{#snippet footer()}
		<div class="modal-footer">
			<button class="btn primary" onclick={() => void send('on_op_props_save')}>Да</button>
			<button class="btn" onclick={() => void send('on_op_props_cancel')}>Отменить</button>
		</div>
	{/snippet}
</DialogShell>
