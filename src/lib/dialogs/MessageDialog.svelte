<script lang="ts">
	import { appState, send } from '$lib/state/store.svelte';
	import DialogShell from '$lib/components/DialogShell.svelte';
</script>

<DialogShell title={appState.messageTitle} width={460}>
	<div class="pre-wrap dialog-body-scroll">{appState.messageText}</div>

	{#snippet footer()}
		<div class="modal-footer">
			<button class="btn primary" onclick={() => void send('on_message_close')}>OK</button>
		</div>
	{/snippet}
</DialogShell>
