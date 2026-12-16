<script lang="ts">
	import { appState, send, patch, patchOne } from '$lib/state/store.svelte';
	import DialogShell from '$lib/components/DialogShell.svelte';
	import Field from '$lib/components/Field.svelte';
	import type { FilterDraft } from '$lib/generated/types';

	const DIRECTIONS = ['Все', 'Приход', 'Расход', 'Перевод'];
	const d = $derived(appState.filterDraft as FilterDraft);

	function setD(p: Partial<FilterDraft>) {
		void patchOne('filterDraft', { ...d, ...p });
	}

	function pick(field: 'filterIdxAccount' | 'filterIdxCategory' | 'filterIdxDestination' | 'filterIdxAddress' | 'filterIdxFlag', key: keyof FilterDraft, list: { id: number; text: string }[] | undefined, i: number) {
		void patch({ [field]: i, filterDraft: { ...d, [key]: (list ?? [])[i]?.id ?? 0 } } as never);
	}
</script>

<DialogShell title="Настройка фильтра" width={620}>
	<div class="dialog-form">
		<Field label="Период с:">
			<input class="input w140" value={d.from} oninput={(e) => setD({ from: e.currentTarget.value })} />
		</Field>
		<Field label="по:">
			<input class="input w140" value={d.to} oninput={(e) => setD({ to: e.currentTarget.value })} />
		</Field>
		<Field label="Счет/Карта:">
			<select class="input" value={appState.filterIdxAccount} onchange={(e) => pick('filterIdxAccount', 'accountId', appState.accounts, Number(e.currentTarget.value))}>
				{#each appState.accounts ?? [] as c, i (c.id)}<option value={i}>{c.text}</option>{/each}
			</select>
		</Field>
		<Field label="Направление:">
			<select class="input" value={d.direction} onchange={(e) => setD({ direction: Number(e.currentTarget.value) })}>
				{#each DIRECTIONS as label, i (label)}<option value={i}>{label}</option>{/each}
			</select>
		</Field>
		<Field label="Категория:">
			<select class="input" value={appState.filterIdxCategory} onchange={(e) => pick('filterIdxCategory', 'categoryId', appState.categories, Number(e.currentTarget.value))}>
				{#each appState.categories ?? [] as c, i (c.id)}<option value={i}>{c.text}</option>{/each}
			</select>
		</Field>
		<Field label="Назначение:">
			<select class="input" value={appState.filterIdxDestination} onchange={(e) => pick('filterIdxDestination', 'destinationId', appState.destinations, Number(e.currentTarget.value))}>
				{#each appState.destinations ?? [] as c, i (c.id)}<option value={i}>{c.text}</option>{/each}
			</select>
		</Field>
		<Field label="Адресат:">
			<select class="input" value={appState.filterIdxAddress} onchange={(e) => pick('filterIdxAddress', 'addressId', appState.addresses, Number(e.currentTarget.value))}>
				{#each appState.addresses ?? [] as c, i (c.id)}<option value={i}>{c.text}</option>{/each}
			</select>
		</Field>
		<Field label="Метка:">
			<select class="input" value={appState.filterIdxFlag} onchange={(e) => pick('filterIdxFlag', 'flagId', appState.flags, Number(e.currentTarget.value))}>
				{#each appState.flags ?? [] as c, i (c.id)}<option value={i}>{c.text}</option>{/each}
			</select>
		</Field>
		<Field label="Содержание содержит:">
			<input class="input" value={d.contents} oninput={(e) => setD({ contents: e.currentTarget.value })} />
		</Field>
	</div>
	<div class="dialog-note">
		Фильтр действует на текущую закладку. Операции, не удовлетворяющие условиям, будут скрыты, но не удалены.
	</div>

	{#snippet footer()}
		<div class="modal-footer">
			<button class="btn" onclick={() => void send('on_filter_reset')}>Сбросить</button>
			<button class="btn" onclick={() => void send('on_filter_cancel')}>Отмена</button>
			<button class="btn primary" onclick={() => void send('on_filter_save')}>Применить</button>
		</div>
	{/snippet}
</DialogShell>
