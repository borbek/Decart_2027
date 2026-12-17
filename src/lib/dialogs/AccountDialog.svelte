<script lang="ts">
	import { appState, send, patch, patchOne } from '$lib/state/store.svelte';
	import DialogShell from '$lib/components/DialogShell.svelte';
	import Field from '$lib/components/Field.svelte';
	import type { AccountDraft } from '$lib/generated/types';

	const d = $derived(appState.accountDraft as AccountDraft);

	function setD(p: Partial<AccountDraft>) {
		void patchOne('accountDraft', { ...d, ...p });
	}

	function pickCurrency(i: number) {
		void patch({
			accIdxCurrency: i,
			accountDraft: { ...d, currencyId: appState.currencies[i]?.id ?? 0 },
		});
	}

	function pickParent(i: number) {
		void patch({
			accIdxParent: i,
			accountDraft: { ...d, parentId: appState.parents[i]?.id ?? 0 },
		});
	}
</script>

<DialogShell title={d.id === 0 ? 'Новый счет' : 'Изменение счета'} width={640}>
	<div class="dialog-form">
		<Field label="Название:">
			<input class="input" value={d.name} oninput={(e) => setD({ name: e.currentTarget.value })} />
		</Field>
		<Field label="Валюта:">
			<select class="input" value={appState.accIdxCurrency} onchange={(e) => pickCurrency(Number(e.currentTarget.value))}>
				{#each appState.currencies ?? [] as c, i (c.id)}<option value={i}>{c.text}</option>{/each}
			</select>
		</Field>
		<Field label="Родитель:">
			<select class="input" value={appState.accIdxParent} onchange={(e) => pickParent(Number(e.currentTarget.value))}>
				{#each appState.parents ?? [] as c, i (c.id)}<option value={i}>{c.text}</option>{/each}
			</select>
		</Field>
		<Field label="Открыт:">
			<input class="input w160" value={d.openDate} oninput={(e) => setD({ openDate: e.currentTarget.value })} />
		</Field>
		<Field label="Начальная сумма:">
			<input class="input w160" value={d.openSum} oninput={(e) => setD({ openSum: e.currentTarget.value })} />
		</Field>
	</div>

	{#snippet footer()}
		<div class="modal-footer">
			<button class="btn" onclick={() => void send('on_acc_cancel')}>Отмена</button>
			<button class="btn primary" onclick={() => void send('on_acc_save')}>Сохранить</button>
		</div>
	{/snippet}
</DialogShell>
