<script lang="ts">
	import { appState, send, patch, patchOne } from '$lib/state/store.svelte';
	import DialogShell from '$lib/components/DialogShell.svelte';
	import Field from '$lib/components/Field.svelte';
	import CalcPad from '$lib/components/CalcPad.svelte';
	import type { OpDraft } from '$lib/generated/types';

	const PERIODS = ['Никогда', 'Ежедневно', 'Еженедельно', 'Ежемесячно', 'Ежегодно'];

	const d = $derived(appState.opDraft as OpDraft);
	let calcOpen = $state(false);

	function setD(p: Partial<OpDraft>) {
		void patchOne('opDraft', { ...d, ...p });
	}

	function options(list: { id: number; text: string }[] | undefined) {
		return list ?? [];
	}

	function pickIndex(field: 'opIdxAccount' | 'opIdxCategory' | 'opIdxDestination' | 'opIdxAddress' | 'opIdxCurrency' | 'opIdxToAccount', key: keyof OpDraft, list: { id: number; text: string }[] | undefined, i: number) {
		const item = (list ?? [])[i];
		void patch({ [field]: i, opDraft: { ...d, [key]: item?.id ?? 0 } } as never);
	}
</script>

<DialogShell title={d.id === 0 ? 'Новая операция' : 'Изменение операции'} width={720}>
	<div class="dialog-form">
		<Field label="Счет:">
			<select class="input" value={appState.opIdxAccount} onchange={(e) => pickIndex('opIdxAccount', 'accountId', appState.accounts, Number(e.currentTarget.value))}>
				{#each options(appState.accounts) as c, i (c.id)}<option value={i}>{c.text}</option>{/each}
			</select>
		</Field>
		<Field label="Дата:">
			<input class="input w140" value={d.date} oninput={(e) => setD({ date: e.currentTarget.value })} />
		</Field>
		<Field label="Сумма:">
			<div class="inline">
				<input class="input" value={d.sum} oninput={(e) => setD({ sum: e.currentTarget.value })} />
				<button class="btn" onclick={() => (calcOpen = !calcOpen)}>Калькулятор</button>
			</div>
		</Field>
		{#if calcOpen}
			<div class="calc-popup inline-pop">
				<div class="calc-expr">{appState.calcExpr}</div>
				<CalcPad onKey={(k) => void send('on_op_calc_key', { key: k })} />
				<button class="btn primary block" onclick={() => { void send('on_op_calc_accept'); calcOpen = false; }}>Взять результат</button>
			</div>
		{/if}
		<Field label="Вид:">
			<div class="inline gap16">
				<label class="check-row"><input type="checkbox" checked={d.isIncome} onchange={(e) => setD({ isIncome: e.currentTarget.checked })} /> Приход</label>
				<label class="check-row"><input type="checkbox" checked={!d.isIncome} onchange={(e) => setD({ isIncome: !e.currentTarget.checked })} /> Расход</label>
			</div>
		</Field>
		<Field label="Категория:">
			<select class="input" value={appState.opIdxCategory} onchange={(e) => pickIndex('opIdxCategory', 'categoryId', appState.categories, Number(e.currentTarget.value))}>
				{#each options(appState.categories) as c, i (c.id)}<option value={i}>{c.text}</option>{/each}
			</select>
		</Field>
		<Field label="Назначение:">
			<select class="input" value={appState.opIdxDestination} onchange={(e) => pickIndex('opIdxDestination', 'destinationId', appState.destinations, Number(e.currentTarget.value))}>
				{#each options(appState.destinations) as c, i (c.id)}<option value={i}>{c.text}</option>{/each}
			</select>
		</Field>
		<Field label="Адресат:">
			<select class="input" value={appState.opIdxAddress} onchange={(e) => pickIndex('opIdxAddress', 'addressId', appState.addresses, Number(e.currentTarget.value))}>
				{#each options(appState.addresses) as c, i (c.id)}<option value={i}>{c.text}</option>{/each}
			</select>
		</Field>
		<Field label="Валюта:">
			<select class="input" value={appState.opIdxCurrency} onchange={(e) => pickIndex('opIdxCurrency', 'currencyId', appState.currencies, Number(e.currentTarget.value))}>
				{#each options(appState.currencies) as c, i (c.id)}<option value={i}>{c.text}</option>{/each}
			</select>
		</Field>
		<Field label="Содержание:">
			<input class="input" value={d.contents} oninput={(e) => setD({ contents: e.currentTarget.value })} />
		</Field>
		<Field label="Примечания:">
			<input class="input" value={d.notes} oninput={(e) => setD({ notes: e.currentTarget.value })} />
		</Field>

		{#if appState.opTransferMode}
			<Field label="На счет:">
				<select class="input" value={appState.opIdxToAccount} onchange={(e) => pickIndex('opIdxToAccount', 'toAccountId', appState.accounts, Number(e.currentTarget.value))}>
					{#each options(appState.accounts) as c, i (c.id)}<option value={i}>{c.text}</option>{/each}
				</select>
			</Field>
			<Field label="Курс:">
				<input class="input w140" value={d.rate} oninput={(e) => setD({ rate: e.currentTarget.value })} />
			</Field>
		{/if}

		<Field label="Периодичность:">
			<div class="inline">
				<select class="input w180" value={appState.opIdxPeriod} onchange={(e) => { const i = Number(e.currentTarget.value); void patchOne('opIdxPeriod', i); void send('on_op_period_changed', { id: i }); }}>
					{#each PERIODS as p, i (p)}<option value={i}>{p}</option>{/each}
				</select>
				<span>каждые</span>
				<input class="input w80" type="number" min="0" value={d.interval} oninput={(e) => setD({ interval: Number(e.currentTarget.value) || 0 })} />
				<span>период(ов)</span>
			</div>
		</Field>
	</div>

	<div class="section-label">Метки:</div>
	<div class="flags-list">
		{#each appState.flagItems ?? [] as f, i (f.id)}
			<label class="check-row">
				<input type="checkbox" checked={!!appState.opFlagsChecked?.[i]} onchange={(e) => void send('on_op_flag_toggled', { idx: i, val: e.currentTarget.checked })} />
				{f.name}
			</label>
		{/each}
	</div>

	{#snippet footer()}
		<div class="modal-footer">
			<button class="btn" onclick={() => void send('on_op_cancel')}>Отмена</button>
			<button class="btn primary" onclick={() => void send('on_op_save')}>Сохранить</button>
		</div>
	{/snippet}
</DialogShell>
