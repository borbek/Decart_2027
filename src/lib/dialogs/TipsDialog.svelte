<script lang="ts">
	import { appState, send } from '$lib/state/store.svelte';
	import DialogShell from '$lib/components/DialogShell.svelte';
</script>

<DialogShell title="Советы дня" width={520}>
	<div class="tips-box pre-wrap">{appState.tipsText}</div>

	{#snippet footer()}
		<div class="modal-footer spread">
			<button class="btn" onclick={() => void send('on_tips_prev')}>◀</button>
			<span class="muted tips-counter">{appState.tipsIndex + 1} из {appState.tipsTotal}</span>
			<button class="btn" onclick={() => void send('on_tips_next')}>▶</button>
			<span class="spacer"></span>
			<button class="btn primary" onclick={() => void send('on_tips_close')}>Закрыть</button>
		</div>
	{/snippet}
</DialogShell>
