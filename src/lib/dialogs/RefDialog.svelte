<script lang="ts">
	import { appState, send, patch, patchOne } from '$lib/state/store.svelte';
	import DialogShell from '$lib/components/DialogShell.svelte';
	import Field from '$lib/components/Field.svelte';
	import type { RefDraft } from '$lib/generated/types';

	const CAPTION: Record<string, string> = {
		category: 'Категории',
		destination: 'Назначения',
		address: 'Адресаты',
		flag: 'Метки',
	};
	const DIRECTIONS = ['Расход', 'Приход', 'Перевод'];

	const d = $derived(appState.refDraft as RefDraft);

	function setD(p: Partial<RefDraft>) {
		void patchOne('refDraft', { ...d, ...p });
	}

	function pickParent(i: number) {
		void patch({
			refIdxParent: i,
			refDraft: { ...d, parentId: appState.refParents[i]?.id ?? 0 },
		});
	}
</script>

<DialogShell title={`Справочник: ${CAPTION[appState.refKind] ?? ''}`} width={740}>
	<div class="split-pane">
		<div class="list-pane list-pane-narrow">
			{#each appState.refList ?? [] as r, i (r.id)}
				<button class="list-pane-row" data-selected={i === appState.refSelectedIdx} onclick={() => void send('on_ref_select', { idx: i })}>
					{r.name}
				</button>
			{/each}
		</div>
		<div class="pane-form">
			<div class="dialog-form">
				<Field label="Название:">
					<input class="input" value={d.name} oninput={(e) => setD({ name: e.currentTarget.value })} />
				</Field>
				{#if appState.refKind !== 'flag'}
					<Field label="Родитель:">
						<select class="input" value={appState.refIdxParent} onchange={(e) => pickParent(Number(e.currentTarget.value))}>
							{#each appState.refParents ?? [] as p, i (p.id)}<option value={i}>{p.text}</option>{/each}
						</select>
					</Field>
				{/if}
				{#if appState.refKind === 'category'}
					<Field label="Направление:">
						<select class="input" value={d.direction} onchange={(e) => setD({ direction: Number(e.currentTarget.value) })}>
							{#each DIRECTIONS as label, i (label)}<option value={i}>{label}</option>{/each}
						</select>
					</Field>
				{/if}
			</div>
			<div class="dialog-note">
				Элементы справочника имеют один подуровень. Для «детей» укажите «Родитель».
			</div>
			<div class="inline">
				<button class="btn small" onclick={() => void send('on_ref_action', { a: 'add' })}>Добавить</button>
				<button class="btn small" onclick={() => void send('on_ref_action', { a: 'delete' })}>Удалить</button>
			</div>
		</div>
	</div>

	{#snippet footer()}
		<div class="modal-footer">
			<button class="btn" onclick={() => void send('on_ref_cancel')}>Отмена</button>
			<button class="btn primary" onclick={() => void send('on_ref_save')}>Сохранить</button>
		</div>
	{/snippet}
</DialogShell>
