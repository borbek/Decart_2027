<script lang="ts">
	// Выбор значения из справочника для ячейки таблицы операций:
	// поле с фильтром, список с подсветкой и клавиатурой.
	// Свободный текст тоже принимается — бэкенд заводит новое значение справочника.
	import type { ComboItem } from '$lib/generated/types';

	let {
		items,
		value,
		x,
		y,
		allowEmpty = false,
		onpick,
		onclose,
	}: {
		items: ComboItem[];
		value: string;
		x: number;
		y: number;
		allowEmpty?: boolean;
		onpick: (v: string) => void;
		onclose: () => void;
	} = $props();

	let text = $state('');
	let active = $state(0);
	let typed = $state(false);
	let listEl: HTMLDivElement | undefined = $state();

	const EMPTY = '—';

	// Дерево в списке кодируется отступом и «└ » перед именем;
	// в ячейку и поиск всегда уходит исходное имя без префикса.
	function rawLabel(s: string): string {
		return s.replace(/^(?:\u00a0| )*(?:└\s*)?/, '');
	}

	const all = $derived((items ?? []).map((i) => i.text));

	// Начальное значение задаётся один раз при открытии попапа:
	// список показывается целиком, курсор — на текущем значении.
	$effect(() => {
		text = value;
		typed = false;
		const idx = all.findIndex((t) => rawLabel(t) === value);
		active = Math.max(0, idx + (allowEmpty ? 1 : 0));
	});

	// Пока пользователь не начал печатать, список не фильтруется по исходному значению.
	const options = $derived.by(() => {
		const q = typed ? text.trim().toLowerCase() : '';
		const list = q ? all.filter((t) => rawLabel(t).toLowerCase().includes(q)) : all;
		return allowEmpty ? [EMPTY, ...list] : list;
	});

	function focusOnMount(node: HTMLInputElement) {
		node.focus();
		node.select();
	}

	function choose(v: string) {
		onpick(v === EMPTY ? '' : rawLabel(v));
	}

	function commit() {
		const v = options[active] ?? text.trim();
		if (allowEmpty && !v) choose(EMPTY);
		else if (v) choose(v);
		else onclose();
	}

	function move(step: number) {
		if (!options.length) return;
		active = (active + step + options.length) % options.length;
		const el = listEl?.children[active] as HTMLElement | undefined;
		el?.scrollIntoView({ block: 'nearest' });
	}
</script>

<div
	class="popover combo-popup"
	role="dialog"
	aria-label="Выбор значения"
	tabindex="-1"
	style="left:{x}px; top:{y}px"
	onclick={(e) => e.stopPropagation()}
	onkeydown={(e) => {
		if (e.key === 'Escape') onclose();
	}}
>
	<input
		class="cell-input"
		use:focusOnMount
		bind:value={text}
		aria-label="Поиск по справочнику"
		oninput={() => {
					typed = true;
					active = 0;
				}}
		onkeydown={(e) => {
			if (e.key === 'ArrowDown') {
				e.preventDefault();
				move(1);
			} else if (e.key === 'ArrowUp') {
				e.preventDefault();
				move(-1);
			} else if (e.key === 'Enter') {
				e.preventDefault();
				commit();
			} else if (e.key === 'Tab') {
				commit();
			}
		}}
	/>
	<div class="combo-list" role="listbox" tabindex="-1" bind:this={listEl}>
		{#each options as opt, i (opt + i)}
			<button
				type="button"
				class="combo-item"
				class:active={i === active}
				role="option"
				aria-selected={i === active}
				onmouseenter={() => (active = i)}
				onmousedown={(e) => e.preventDefault()}
				onclick={() => choose(opt)}
			>
				{opt}
			</button>
		{:else}
			<div class="combo-empty">Нет совпадений</div>
		{/each}
	</div>
</div>
