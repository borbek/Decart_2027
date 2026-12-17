<script lang="ts">
	import { confirmCancel, confirmOk, confirmState } from '$lib/confirm.svelte';
</script>

{#if confirmState.open}
	<div class="modal-mask">
		<div class="modal-box confirm-box" role="dialog" aria-modal="true">
			<div class="modal-title">{confirmState.title}</div>
			<div class="confirm-text">{confirmState.text}</div>
			<div class="modal-footer">
				<button class="btn" onclick={confirmCancel}>Отмена</button>
				<button class="btn danger" onclick={confirmOk}>{confirmState.okText}</button>
			</div>
		</div>
	</div>
{/if}
