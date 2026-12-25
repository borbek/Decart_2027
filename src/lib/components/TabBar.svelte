<script lang="ts">
	import { appState, send, patchOne } from '$lib/state/store.svelte';
	import ContextMenu from './ContextMenu.svelte';
	import type { CtxMenuItem } from '$lib/context-menu';

	let menu = $state<{ x: number; y: number; idx: number } | null>(null);
	let bar = $state<HTMLDivElement | null>(null);

	/** Перетаскивание указателем: нативный HTML5-drag даёт «запрет» и не
	 *  показывает, куда встанет вкладка, поэтому рисуем плавающую копию и
	 *  линию места вставки сами. */
	interface PendingDrag {
		idx: number;
		pointerId: number;
		startX: number;
		startY: number;
		el: HTMLElement;
		offsetX: number;
		offsetY: number;
		title: string;
		icon: number;
		isGroup: boolean;
		dragging: boolean;
	}

	interface DragGhost {
		title: string;
		icon: number;
		isGroup: boolean;
		x: number;
		y: number;
		offsetX: number;
		offsetY: number;
	}

	let dragIdx = $state<number | null>(null);
	let dragGhost = $state<DragGhost | null>(null);
	let dropMark = $state<{ idx: number; side: 'before' | 'after' } | null>(null);
	let pending: PendingDrag | null = null;
	let suppressClickUntil = 0;

	const DRAG_THRESHOLD = 5;

	// Заголовок группы (первая вкладка внутри открытой группы) и «Все счета»
	// остаются на месте — их не перетаскиваем.
	function isFixedTab(t: { id: number; isGroup: boolean }, idx: number): boolean {
		return t.id === -1 || (idx === 0 && t.isGroup);
	}

	// Сообщаем бэкенду положение вкладок: по нему считается место вставки
	// при перетаскивании.
	function reportGeometry() {
		if (!bar) return;
		const nodes = bar.querySelectorAll<HTMLElement>('.app-tab');
		let n = 0;
		for (const [idx, t] of (appState.tabs ?? []).entries()) {
			if (t.visible === false) continue;
			const el = nodes[n++];
			if (!el) continue;
			const r = el.getBoundingClientRect();
			void send('on_tab_geometry', { idx, x: r.left, w: r.width });
		}
	}

	$effect(() => {
		appState.tabs;
		reportGeometry();
	});

	function onTabPointerDown(e: PointerEvent, idx: number) {
		if (e.button !== 0) return;
		const t = (appState.tabs ?? [])[idx];
		if (!t || isFixedTab(t, idx)) return;
		if ((e.target as HTMLElement | null)?.closest('.tab-close')) return;
		const el = e.currentTarget as HTMLElement;
		const r = el.getBoundingClientRect();
		pending = {
			idx,
			pointerId: e.pointerId,
			startX: e.clientX,
			startY: e.clientY,
			el,
			offsetX: e.clientX - r.left,
			offsetY: e.clientY - r.top,
			title: t.title,
			icon: t.icon,
			isGroup: t.isGroup,
			dragging: false,
		};
	}

	function updateDropMark(clientX: number) {
		if (!pending || dragIdx === null || !bar) {
			dropMark = null;
			return;
		}
		const tabs = appState.tabs ?? [];
		const nodes = bar.querySelectorAll<HTMLElement>('.app-tab');
		let n = 0;
		const others: { idx: number; center: number }[] = [];
		for (const [idx, t] of tabs.entries()) {
			if (t.visible === false) continue;
			const el = nodes[n++];
			if (!el) continue;
			if (idx === dragIdx || isFixedTab(t, idx)) continue;
			const r = el.getBoundingClientRect();
			others.push({ idx, center: r.left + r.width / 2 });
		}
		const before = others.find((o) => clientX < o.center);
		if (before) {
			dropMark = { idx: before.idx, side: 'before' };
		} else if (others.length > 0) {
			dropMark = { idx: others[others.length - 1].idx, side: 'after' };
		} else {
			dropMark = null;
		}
	}

	function beginDrag(e: PointerEvent) {
		if (!pending) return;
		pending.dragging = true;
		try {
			pending.el.setPointerCapture(pending.pointerId);
		} catch {
			// захват указателя необязателен
		}
		dragIdx = pending.idx;
		document.body.classList.add('tab-dragging');
		dragGhost = {
			title: pending.title,
			icon: pending.icon,
			isGroup: pending.isGroup,
			x: e.clientX,
			y: e.clientY,
			offsetX: pending.offsetX,
			offsetY: pending.offsetY,
		};
		updateDropMark(e.clientX);
	}

	function onWindowPointerMove(e: PointerEvent) {
		const p = pending;
		if (!p || e.pointerId !== p.pointerId) return;
		if (!p.dragging) {
			const dx = e.clientX - p.startX;
			const dy = e.clientY - p.startY;
			if (dx * dx + dy * dy < DRAG_THRESHOLD * DRAG_THRESHOLD) return;
			beginDrag(e);
			return;
		}
		e.preventDefault();
		if (dragGhost) {
			dragGhost.x = e.clientX;
			dragGhost.y = e.clientY;
		}
		updateDropMark(e.clientX);
	}

	function endDrag(e: PointerEvent, commit: boolean) {
		const p = pending;
		if (!p || e.pointerId !== p.pointerId) return;
		const wasDragging = p.dragging;
		const idx = p.idx;
		if (wasDragging) {
			try {
				p.el.releasePointerCapture(p.pointerId);
			} catch {
				// уже отпущен
			}
			document.body.classList.remove('tab-dragging');
			dragIdx = null;
			dragGhost = null;
			dropMark = null;
			// клик после перетаскивания не должен переключать вкладку
			suppressClickUntil = performance.now() + 300;
			if (commit) void send('on_tab_drag_drop', { idx, x: e.clientX });
		}
		pending = null;
	}

	function onWindowPointerUp(e: PointerEvent) {
		endDrag(e, true);
	}

	function onWindowPointerCancel(e: PointerEvent) {
		endDrag(e, false);
	}

	function onTabClick(e: MouseEvent, idx: number) {
		if (performance.now() < suppressClickUntil) {
			e.preventDefault();
			e.stopPropagation();
			return;
		}
		select(idx, e.ctrlKey);
	}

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

<svelte:window
	onclick={closeMenu}
	onresize={reportGeometry}
	onpointermove={onWindowPointerMove}
	onpointerup={onWindowPointerUp}
	onpointercancel={onWindowPointerCancel}
/>

<div class="app-tabbar" bind:this={bar} onscroll={reportGeometry}>
	{#each appState.tabs ?? [] as t, idx (idx)}
		{#if t.visible !== false}
			<div
				class="app-tab"
				class:active={t.isSelected}
				class:marked={t.marked}
				class:tab-group={t.isGroup}
				class:dragging={dragIdx === idx}
				class:drop-before={dropMark?.idx === idx && dropMark.side === 'before'}
				class:drop-after={dropMark?.idx === idx && dropMark.side === 'after'}
				title={t.isGroup ? 'Группа закладок' : 'Перетащите вкладку, чтобы изменить порядок'}
				role="tab"
				tabindex="0"
				aria-selected={t.isSelected}
				onpointerdown={(e) => onTabPointerDown(e, idx)}
				onclick={(e) => onTabClick(e, idx)}
				onkeydown={(e) => {
					if (e.key === 'Enter' || e.key === ' ') {
						e.preventDefault();
						select(idx, e.ctrlKey);
					}
				}}
				oncontextmenu={(e) => onContext(e, idx)}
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

{#if dragGhost}
	<div
		class="tab-drag-ghost"
		class:tab-group={dragGhost.isGroup}
		style="left:{dragGhost.x - dragGhost.offsetX}px; top:{dragGhost.y - dragGhost.offsetY}px"
	>
		{#if appState.viewTabIcons}
			{#if dragGhost.isGroup}
				<span class="tab-dot group" aria-hidden="true">
					<svg viewBox="0 0 12 12" width="12" height="12" fill="none" stroke="currentColor" stroke-width="1.2" stroke-linejoin="round">
						<path d="M1.5 3.4h3.1l1.1 1.2h4.8v4.7h-9z" />
					</svg>
				</span>
			{:else}
				<span class="tab-dot" class:typed={dragGhost.icon >= 0} class:empty={dragGhost.icon < 0}></span>
			{/if}
		{/if}
		<span class="tab-title">{dragGhost.title}</span>
	</div>
{/if}

{#if menu}
	<ContextMenu x={menu.x} y={menu.y} {items} onselect={onPick} />
{/if}
