<script lang="ts">
	import { flagColor } from '$lib/flags';
	import { FLAG_GLYPHS } from '$lib/flags';

	let { icon = 0, color = 0, size }: { icon?: number; color?: number; size?: number } = $props();
</script>

<span class="flag-glyph" style="color:{flagColor(color)}{size ? `;font-size:${size}px` : ''}">{FLAG_GLYPHS[icon] ?? '✱'}</span>
