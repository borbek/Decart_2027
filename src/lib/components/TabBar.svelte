<script lang="ts">
	import { appState, send, patchOne } from '$lib/state/store.svelte';
	import ContextMenu from './ContextMenu.svelte';
	import type { CtxMenuItem } from '$lib/context-menu';

	let menu = $state<{ x: number; y: number; idx: number } | null>(null);
	let ctrl = $state(false);

	const items = $derived.by((): CtxMenuItem[] => {
		if (!menu) return [];
		const tabs = appState.tabs ?? [];
		const t = tabs[menu.idx];
		const isRegular = !!t && t.isBookmark && t.icon === 0;
		const isDecl = !!t && t.isBookmark && t.icon === 4;
		const gotoChildren: CtxMenuItem[] = tabs.map((tab, i) => ({
			id: `goto-${i}`,
			label: tab.title,
			checked: tab.isSelected,
		}));
		const hasDebts = tabs.some((tab) => tab.isBookmark && (tab.icon === 2 || tab.icon === 3));
		const declChildren: CtxMenuItem[] = [
			{ id: 'decl-open', label: 'Просмотр' },
			{ id: 'decl-sections', label: 'Настройка разделов', checked: !!appState.declSectionsSetup },
			{ separator: true },
			{ id: 'decl-save', label: 'Сохранить...' },
			{ id: 'decl-print', label: 'Печать на бланке...' },
			{ separator: true },
			{ id: 'decl-master', label: 'Мастер...' },
		];
		return [
			{ id: 'goto', label: 'Перейти к', children: gotoChildren },
			{ separator: true },
			{ id: 'add', label: 'Добавить закладку' },
			{ id: 'delete', label: 'Удалить закладку', disabled: !isRegular },
			{ id: 'copy', label: 'Создать копию', disabled: !isRegular },
			{ separator: true },
			{ id: 'decl', label: 'Декларация', disabled: !isDecl, children: declChildren },
			{ separator: true },
			{ id: 'toggle-debts', label: 'Долги/ссуды', checked: hasDebts },
		];
	});

	function select(idx: number, ctrlKey: boolean) {
		void send(ctrlKey ? 'on_tab_ctrl_clicked' : 'on_tab_selected', { idx });
	}

	function onContext(e: MouseEvent, idx: number) {
		e.preventDefault();
		e.stopPropagation();
		menu = {
			x: Math.max(4, Math.min(e.clientX, window.innerWidth - 230)),
			y: Math.max(4, Math.min(e.clientY, window.innerHeight - 320)),
			idx,
		};
	}

	function onPick(id: string) {
		if (!menu) return;
		const idx = menu.idx;
		menu = null;
		if (!id) return;
		if (id.startsWith('goto-')) {
			const i = Number(id.slice(5));
			if (Number.isFinite(i)) void send('on_tab_selected', { idx: i });
			return;
		}
		if (id === 'add' || id === 'delete' || id === 'copy' || id === 'toggle-debts') {
			void send('on_tab_context', { idx, action: id });
			return;
		}
		if (id === 'decl-open' || id === 'decl-master') {
			void send('on_menu_action', { menu: 'masters', action: 'master-tax' });
			return;
		}
		if (id === 'decl-save') {
			void send('on_declaration_save_xml');
			return;
		}
		if (id === 'decl-print') {
			void send('on_declaration_save');
			return;
		}
		if (id === 'decl-sections') {
			const next = !appState.declSectionsSetup;
			void patchOne('declSectionsSetup', next);
			if (next) void send('on_menu_action', { menu: 'conf', action: 'settings-sections' });
		}
	}

	function closeMenu() {
		menu = null;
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
	<ContextMenu x={menu.x} y={menu.y} {items} onselect={onPick} />
{/if}
