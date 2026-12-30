<script lang="ts">
	import { send, tipsState } from '$lib/state/store.svelte';
	import DialogShell from '$lib/components/DialogShell.svelte';
</script>

<DialogShell title="Советы дня" width={520}>
	<div class="tips-box pre-wrap">{tipsState().text}</div>

	{#snippet footer()}
		<div class="modal-footer spread">
			<button class="btn" onclick={() => void send('on_tips_prev')}>◀</button>
			<span class="muted tips-counter">{tipsState().index + 1} из {tipsState().total}</span>
			<button class="btn" onclick={() => void send('on_tips_next')}>▶</button>
			<span class="spacer"></span>
			<button class="btn primary" onclick={() => void send('on_tips_close')}>Закрыть</button>
		</div>
	{/snippet}
</DialogShell>
