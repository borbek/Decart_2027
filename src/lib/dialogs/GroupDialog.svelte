<script lang="ts">
	import { appState, send, patchOne } from '$lib/state/store.svelte';
	import DialogShell from '$lib/components/DialogShell.svelte';
</script>

<DialogShell title={`Группа для «${appState.groupTabTitle}»`} width={420}>
	<div class="list-pane group-pane">
		{#each appState.groupItems ?? [] as g, i (`${g.id}#${i}`)}
			<button class="list-pane-row" onclick={() => void send('on_group_pick', { gid: g.id })}>
				{g.text}
			</button>
		{/each}
	</div>
	<div class="inline group-create">
		<input
			class="input"
			placeholder="Новая группа"
			value={appState.groupName}
			oninput={(e) => void patchOne('groupName', e.currentTarget.value)}
		/>
		<button class="btn" onclick={() => void send('on_group_create')}>Создать</button>
	</div>

	{#snippet footer()}
		<div class="modal-footer">
			<button class="btn" onclick={() => void send('on_group_pick', { gid: 0 })}>Без группы</button>
			<button class="btn" onclick={() => void send('on_group_close')}>Отмена</button>
		</div>
	{/snippet}
</DialogShell>
