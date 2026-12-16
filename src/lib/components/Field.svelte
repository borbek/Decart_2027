<script lang="ts">
	import type { Snippet } from 'svelte';

	let { label, children }: { label: string; children: Snippet } = $props();
</script>

<label class="form-row">
	<span class="form-label">{label}</span>
	<span class="form-control">{@render children()}</span>
</label>
