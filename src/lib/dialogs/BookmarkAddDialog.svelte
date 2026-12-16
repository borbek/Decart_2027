<script lang="ts">
	import { appState, send } from '$lib/state/store.svelte';
	import DialogShell from '$lib/components/DialogShell.svelte';

	const KINDS = ['новую закладку', 'новый счет'];
</script>

<DialogShell title="Что добавить?" width={360}>
	<div class="radio-col">
		{#each KINDS as label, i (label)}
			<label class="check-row">
				<input
					type="radio"
					name="bookmark-add-kind"
					value={i}
					checked={appState.bookmarkAddKind === i}
					onchange={() => void send('on_bookmark_add_kind_changed', { k: i })}
				/>
				{label}
			</label>
		{/each}
	</div>

	{#snippet footer()}
		<div class="modal-footer">
			<button class="btn" onclick={() => void send('on_bookmark_add_cancel')}>Отменить</button>
			<button class="btn primary" onclick={() => void send('on_bookmark_add_ok')}>Да</button>
		</div>
	{/snippet}
</DialogShell>
