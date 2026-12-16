<script lang="ts">
	let { onKey }: { onKey: (k: string) => void } = $props();

	const ROWS: { label: string; key: string; accent?: boolean }[][] = [
		[
			{ label: 'C', key: 'C', accent: true },
			{ label: 'CE', key: 'CE', accent: true },
			{ label: '%', key: '%' },
			{ label: '÷', key: '/', accent: true },
		],
		[
			{ label: '7', key: '7' },
			{ label: '8', key: '8' },
			{ label: '9', key: '9' },
			{ label: '×', key: '*', accent: true },
		],
		[
			{ label: '4', key: '4' },
			{ label: '5', key: '5' },
			{ label: '6', key: '6' },
			{ label: '−', key: '-', accent: true },
		],
		[
			{ label: '1', key: '1' },
			{ label: '2', key: '2' },
			{ label: '3', key: '3' },
			{ label: '+', key: '+', accent: true },
		],
		[
			{ label: '±', key: '+/-' },
			{ label: '0', key: '0' },
			{ label: '.', key: '.' },
			{ label: '=', key: '=', accent: true },
		],
	];
</script>

<div class="calc-pad">
	{#each ROWS.flat() as k (k.key)}
		<button
			class="calc-key"
			class:accent={k.accent}
			onmousedown={(e) => e.preventDefault()}
			onclick={() => onKey(k.key)}
		>{k.label}</button>
	{/each}
</div>
