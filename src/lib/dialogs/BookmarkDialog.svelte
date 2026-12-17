<script lang="ts">
	import { appState, send, patchOne } from '$lib/state/store.svelte';
	import DialogShell from '$lib/components/DialogShell.svelte';
	import Field from '$lib/components/Field.svelte';
	import type { BookmarkDraft } from '$lib/generated/types';

	const d = $derived(appState.bookmarkDraft as BookmarkDraft);

	function setD(p: Partial<BookmarkDraft>) {
		void patchOne('bookmarkDraft', { ...d, ...p });
	}
</script>

<DialogShell title="Закладки с фильтром" width={740}>
	<div class="split-pane">
		<div class="list-pane list-pane-narrow">
			{#each appState.refList ?? [] as r, i (r.id)}
				<button class="list-pane-row" data-selected={i === appState.bookmarkSelectedIdx} onclick={() => void send('on_bookmark_select', { idx: i })}>
					{r.name}
				</button>
			{/each}
		</div>
		<div class="pane-form">
			<div class="dialog-form">
				<Field label="Название:">
					<input class="input" value={d.name} oninput={(e) => setD({ name: e.currentTarget.value })} />
				</Field>
				<Field label=" ">
					<label class="check-row">
						<input type="checkbox" checked={d.visible} onchange={(e) => setD({ visible: e.currentTarget.checked })} />
						Показывать закладку
					</label>
				</Field>
			</div>
			<div class="dialog-note">
				Фильтр закладки задаётся текущим фильтром: создайте новую закладку, затем настройте фильтр на её закладке.
			</div>
			<div class="inline">
				<button class="btn small" onclick={() => void send('on_bookmark_action', { a: 'add' })}>Новая</button>
				<button class="btn small" onclick={() => void send('on_bookmark_action', { a: 'delete' })}>Удалить</button>
			</div>
		</div>
	</div>

	{#snippet footer()}
		<div class="modal-footer">
			<button class="btn" onclick={() => void send('on_bookmark_close')}>Закрыть</button>
			<button class="btn primary" onclick={() => void send('on_bookmark_save')}>Сохранить</button>
		</div>
	{/snippet}
</DialogShell>
