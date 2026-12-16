<script lang="ts">
	// shadcn-svelte supports several icon libraries; in this project we use Lucide.
	// The downloaded registry components pass all variant names, so we resolve only `lucide`.
	import * as Lucide from "@lucide/svelte";
	import type { Component } from "svelte";

	let {
		lucide,
		class: className,
	}: {
		lucide: string;
		tabler?: string;
		hugeicons?: string;
		phosphor?: string;
		remixicon?: string;
		class?: string;
	} = $props();

	const icon = $derived((Lucide as unknown as Record<string, Component<{ class?: string }>>)[lucide]);
</script>

{#if icon}
	{@const Icon = icon}
	<Icon class={className} />
{/if}
