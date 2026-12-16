<script lang="ts">
	import type { Snippet } from 'svelte';

	let {
		title,
		width = 720,
		children,
		footer,
	}: {
		title: string;
		width?: number;
		children: Snippet;
		footer?: Snippet;
	} = $props();
</script>

<div class="modal-mask">
	<div class="modal-box" role="dialog" aria-modal="true" style="width:{width}px">
		<div class="modal-title">{title}</div>
		<div class="modal-body">{@render children()}</div>
		{#if footer}
			<div class="modal-footer">{@render footer()}</div>
		{/if}
	</div>
</div>
