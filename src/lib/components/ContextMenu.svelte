<script lang="ts">
	import type { CtxMenuItem } from '$lib/context-menu';

	let { x, y, items, onselect }: {
		x: number;
		y: number;
		items: CtxMenuItem[];
		onselect: (id: string) => void;
	} = $props();

	const flip = $derived(x > window.innerWidth * 0.55);

	function pick(it: CtxMenuItem, e: MouseEvent) {
		e.stopPropagation();
		if (it.disabled || it.separator || it.children?.length || !it.id) return;
		onselect(it.id);
	}
</script>

<div
	class="ctx-menu"
	class:flip
	role="menu"
	tabindex="-1"
	style="left:{x}px; top:{y}px"
	onclick={(e) => e.stopPropagation()}
	onkeydown={(e) => {
		if (e.key === 'Escape') onselect('');
	}}
>
	{#each items as it, i (i)}
		{#if it.separator}
			<div class="menu-sep"></div>
		{:else}
			<div class="ctx-wrap">
				<button
					type="button"
					class="menu-item"
					class:disabled={it.disabled}
					disabled={it.disabled}
					role="menuitem"
					onclick={(e) => pick(it, e)}
				>
					<span class="menu-check">{it.checked ? '✓' : ''}</span>
					<span class="menu-title">{it.label}</span>
					{#if it.children?.length}
						<span class="menu-arrow">▸</span>
					{/if}
				</button>
				{#if it.children?.length && !it.disabled}
					<div class="ctx-sub" role="menu">
						{#each it.children as ch, j (j)}
							{#if ch.separator}
								<div class="menu-sep"></div>
							{:else}
								<button
									type="button"
									class="menu-item"
									class:disabled={ch.disabled}
									disabled={ch.disabled}
									role="menuitem"
									onclick={(e) => pick(ch, e)}
								>
									<span class="menu-check">{ch.checked ? '✓' : ''}</span>
									<span class="menu-title">{ch.label}</span>
								</button>
							{/if}
						{/each}
					</div>
				{/if}
			</div>
		{/if}
	{/each}
</div>
