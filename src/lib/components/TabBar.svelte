<script lang="ts">
	import { appState, send } from '$lib/state/store.svelte';

	const CTX = [
		{ key: 'delete', label: 'Удалить' },
		{ key: 'add', label: 'Добавить' },
		{ key: 'group', label: 'Добавить в группу…' },
		{ key: 'delete-marked', label: 'Удалить выделенные' },
		{ key: 'group-marked', label: 'Поместить в группу выделенные…' },
		{ key: 'toggle-debts', label: 'Долги/Ссуды (показать/скрыть)' },
		{ key: 'toggle-visible', label: 'Показать/скрыть закладку' },
	];

	let menu = $state<{ x: number; y: number; idx: number } | null>(null);
	let ctrl = $state(false);

	function select(idx: number, ctrlKey: boolean) {
		void send(ctrlKey ? 'on_tab_ctrl_clicked' : 'on_tab_selected', { idx });
	}

	function onContext(e: MouseEvent, idx: number) {
		e.preventDefault();
		menu = { x: e.clientX, y: e.clientY, idx };
	}

	function ctxPick(key: string) {
		if (!menu) return;
		void send('on_tab_context', { idx: menu.idx, action: key });
		menu = null;
	}

	function closeMenu(e: MouseEvent) {
		const t = e.target as HTMLElement | null;
		if (!t?.closest?.('.tab-context')) menu = null;
	}
</script>

<svelte:window onclick={closeMenu} />

<div class="app-tabbar">
	{#each appState.tabs ?? [] as t, idx (idx)}
		{#if t.visible !== false}
			<div
				class="app-tab"
				class:active={t.isSelected}
				class:marked={t.marked}
				class:tab-group={t.isGroup}
				title={t.isGroup ? 'Группа закладок' : undefined}
				draggable={ctrl}
				role="tab"
				tabindex="0"
				aria-selected={t.isSelected}
				onmousedown={(e) => (ctrl = e.ctrlKey)}
				onclick={(e) => select(idx, e.ctrlKey)}
				onkeydown={(e) => {
					if (e.key === 'Enter' || e.key === ' ') {
						e.preventDefault();
						select(idx, e.ctrlKey);
					}
				}}
				oncontextmenu={(e) => onContext(e, idx)}
				ondragend={(e) => {
					if (e.clientX > 0) void send('on_tab_drag_drop', { idx, x: e.clientX });
				}}
			>
				{#if appState.viewTabIcons}
					{#if t.isGroup}
						<span class="tab-dot group" aria-hidden="true">
							<svg viewBox="0 0 12 12" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round">
								<path d="M1.5 3.4h3.1l1.1 1.2h4.8v4.7h-9z" />
							</svg>
						</span>
					{:else}
						<span class="tab-dot" class:typed={t.icon >= 0} class:empty={t.icon < 0}></span>
					{/if}
				{/if}
				<span class="tab-title">{t.title}</span>
				{#if t.isBookmark && t.icon < 2}
					<button
						class="tab-close"
						title="Закрыть закладку"
						onclick={(e) => {
							e.stopPropagation();
							void send('on_tab_close', { idx });
						}}
					>×</button>
				{/if}
			</div>
		{/if}
	{/each}
	<button class="app-tab-add" title="Добавить закладку" onclick={() => void send('on_tab_add')}>+</button>
</div>

{#if menu}
	<div class="tab-context" style="left:{menu.x}px; top:{menu.y}px">
		{#each CTX as m (m.key)}
			<button class="menu-item" onclick={() => ctxPick(m.key)}>
				<span class="menu-title">{m.label}</span>
			</button>
		{/each}
	</div>
{/if}
