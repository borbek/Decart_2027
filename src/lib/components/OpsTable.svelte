<script lang="ts">
	import { createVirtualizer } from '@tanstack/svelte-virtual';
	import { get } from 'svelte/store';
	import type { AppState, OperationRow } from '$lib/generated/types';
	import { appState, send, patchOne } from '$lib/state/store.svelte';
	import FlagGlyph from './FlagGlyph.svelte';
	import CalcPad from './CalcPad.svelte';
	import CellDate from './CellDate.svelte';
	import CellCombo from './CellCombo.svelte';
	import ContextMenu from './ContextMenu.svelte';
	import type { CtxMenuItem } from '$lib/context-menu';
	import type { ComboItem } from '$lib/generated/types';

	type ColKey =
		| 'date' | 'account' | 'category' | 'contents' | 'address' | 'destination'
		| 'expense' | 'income' | 'currency' | 'rub' | 'balance' | 'remainPct' | 'flags' | 'notes';

	type ColDef = { key: ColKey; col: number; title: string; width: number; right?: boolean };

	const DEFAULT_COLS: ColDef[] = [
		{ key: 'date', col: 0, title: 'Дата', width: 110 },
		{ key: 'account', col: 10, title: 'Счет/Карта', width: 110 },
		{ key: 'category', col: 1, title: 'Категория', width: 120 },
		{ key: 'contents', col: 2, title: 'Содержание', width: 170 },
		{ key: 'address', col: 3, title: 'Адресат', width: 110 },
		{ key: 'destination', col: 4, title: 'Назначение', width: 110 },
		{ key: 'expense', col: 5, title: 'Расход', width: 96, right: true },
		{ key: 'income', col: 6, title: 'Приход', width: 96, right: true },
		{ key: 'balance', col: 7, title: 'Баланс', width: 96, right: true },
		{ key: 'remainPct', col: 13, title: 'Остаток%', width: 96, right: true },
		{ key: 'currency', col: 11, title: 'Валюта', width: 68 },
		{ key: 'rub', col: 12, title: 'Рубли', width: 96, right: true },
		{ key: 'flags', col: 8, title: 'Метки', width: 90 },
		{ key: 'notes', col: 9, title: 'Примечание', width: 150 },
	];

	const VISIBILITY: Record<ColKey, keyof AppState> = {
		date: 'tableColDate',
		account: 'tableColAccount',
		category: 'tableColCategory',
		contents: 'tableColContents',
		address: 'tableColAddress',
		destination: 'tableColDestination',
		expense: 'tableColExpense',
		income: 'tableColIncome',
		currency: 'tableColCurrency',
		rub: 'tableColRub',
		balance: 'tableColBalance',
		remainPct: 'tableColRemainPct',
		flags: 'tableColFlags',
		notes: 'tableColNotes',
	};

	let widths = $state<Record<string, number>>(
		Object.fromEntries(DEFAULT_COLS.map((c) => [c.key, c.width])),
	);
	let bodyEl = $state<HTMLDivElement | null>(null);
	// Прокручивается обёртка шапки (overflow: hidden), а не сам ряд .table-head.
	let headWrapEl = $state<HTMLDivElement | null>(null);
	let flagPop = $state<{ idx: number; x: number; y: number } | null>(null);
	let headCtx = $state<{ x: number; y: number } | null>(null);
	let rowCtx = $state<{ x: number; y: number; idx: number } | null>(null);
	let calcPop = $state<{ row: number; col: number; x: number; y: number } | null>(null);
	// Дата правится календарём, справочники — попапом с поиском.
	let datePop = $state<{ row: number; x: number; y: number; value: string } | null>(null);
	let comboPop = $state<{
		row: number;
		col: number;
		x: number;
		y: number;
		value: string;
		items: ComboItem[];
		allowEmpty: boolean;
	} | null>(null);

	const rows = $derived((appState.ops ?? []) as OperationRow[]);
	const activeTab = $derived((appState.tabs ?? []).find((t) => t.isSelected));
	const debtTab = $derived(!!activeTab?.isBookmark && (activeTab.icon === 2 || activeTab.icon === 3));
	const accountTab = $derived(!!activeTab && !activeTab.isBookmark);
	const visibleCols = $derived(DEFAULT_COLS.filter((c) => !!appState[VISIBILITY[c.key]]));

	function colTitle(def: ColDef): string {
		if (def.key === 'account' && (debtTab || accountTab)) return 'Карта';
		if (def.key === 'balance' && debtTab) return 'Остаток';
		return def.title;
	}

	/** Кнопка «+» у долга/ссуды на соответствующей закладке: добавить возврат. */
	function canAddDebtReturn(r: OperationRow): boolean {
		if (!activeTab?.isBookmark || r.detailRole === 2) return false;
		return (
			(activeTab.icon === 2 && r.category === 'Долг') ||
			(activeTab.icon === 3 && r.category === 'Ссуда')
		);
	}

	function addDebtReturn(e: MouseEvent, r: OperationRow) {
		e.stopPropagation();
		e.preventDefault();
		void send('on_debt_return_add', { id: r.id });
	}

	const headCtxItems = $derived.by((): CtxMenuItem[] =>
		DEFAULT_COLS.map((def) => ({
			id: `col-${def.col}`,
			label: colTitle(def),
			checked: !!appState[VISIBILITY[def.key]],
		})),
	);

	const rowCtxItems = $derived.by((): CtxMenuItem[] => {
		const r = rowCtx ? rows[rowCtx.idx] : undefined;
		const detailed = !!r && r.detailRole !== 0;
		const periodic = !!r && !!r.isPeriodic;
		const debtRow = !!r && (
			r.category === 'Долг' ||
			r.category === 'Ссуда' ||
			r.category.startsWith('Возврат ') ||
			r.category.startsWith('Начисление %')
		);
		const noDetail = debtTab || debtRow;
		return [
			{ id: 'cut', label: 'Вырезать' },
			{ id: 'copy', label: 'Скопировать' },
			{ id: 'paste', label: 'Вставить' },
			{ separator: true },
			{ id: 'add', label: 'Добавить' },
			{ id: 'delete', label: 'Удалить' },
			{ separator: true },
			{ id: 'detail', label: 'Детализировать', disabled: noDetail || detailed },
			{ id: 'undetail', label: 'Удалить детализацию', disabled: noDetail || !detailed },
			{ separator: true },
			{ id: 'period', label: 'Периодичность...' },
			{ id: 'period-cancel', label: 'Отменить периодичность', disabled: !periodic },
			{ separator: true },
			{
				id: 'bank',
				label: 'Банк',
				children: [
					{ id: 'bank-load', label: 'Загрузить выписку' },
					{ id: 'bank-send', label: 'Отправить платежи' },
				],
			},
			{ separator: true },
			{ id: 'props', label: 'Свойства...' },
		];
	});

	function openHeadCtx(e: MouseEvent) {
		e.preventDefault();
		e.stopPropagation();
		headCtx = {
			x: Math.max(4, Math.min(e.clientX, window.innerWidth - 230)),
			y: Math.max(4, Math.min(e.clientY, window.innerHeight - 360)),
		};
	}

	function headPick(id: string) {
		headCtx = null;
		if (!id) return;
		const col = Number(id.replace('col-', ''));
		if (Number.isFinite(col)) void send('on_menu_action', { menu: 'bm-cols', action: `bm-col-${col}` });
	}

	function openRowCtx(e: MouseEvent, idx: number) {
		e.preventDefault();
		e.stopPropagation();
		void send('on_row_selected', { idx });
		rowCtx = {
			x: Math.max(4, Math.min(e.clientX, window.innerWidth - 230)),
			y: Math.max(4, Math.min(e.clientY, window.innerHeight - 420)),
			idx,
		};
	}

	function rowPick(id: string) {
		rowCtx = null;
		if (!id) return;
		switch (id) {
			case 'cut':
				void send('on_menu_action', { menu: 'edit', action: 'op-cut' });
				break;
			case 'copy':
				void send('on_menu_action', { menu: 'edit', action: 'op-copy' });
				break;
			case 'paste':
				void send('on_menu_action', { menu: 'edit', action: 'op-paste' });
				break;
			case 'add':
				void send('on_add_op_row');
				break;
			case 'delete':
				void send('on_menu_action', { menu: 'ops', action: 'delete-op' });
				break;
			case 'detail':
				void send('on_menu_action', { menu: 'ops', action: 'detail-op' });
				break;
			case 'undetail':
				void send('on_menu_action', { menu: 'ops', action: 'undetail-op' });
				break;
			case 'period':
				void send('on_menu_action', { menu: 'ops', action: 'op-period' });
				break;
			case 'period-cancel':
				void send('on_menu_action', { menu: 'ops', action: 'op-period-cancel' });
				break;
			case 'bank-load':
				void send('on_menu_action', { menu: 'ops-bank', action: 'bank-load' });
				break;
			case 'bank-send':
				void send('on_menu_action', { menu: 'ops-bank', action: 'bank-send' });
				break;
			case 'props':
				void send('on_menu_action', { menu: 'ops', action: 'op-props' });
				break;
		}
	}
	const totalWidth = $derived(
		32 + visibleCols.reduce((sum, c) => sum + (widths[c.key] ?? c.width), 0),
	);

	const virtualizer = createVirtualizer({
		count: 0,
		getScrollElement: () => bodyEl,
		estimateSize: () => 27,
		overscan: 12,
	});

	// Svelte-адаптер TanStack отдаёт readable-хранилище: читаем его через $virtualizer,
	// иначе обновления диапазона не вызывают перерисовку.
	const totalSize = $derived($virtualizer.getTotalSize());
	const virtualItems = $derived($virtualizer.getVirtualItems());

	$effect(() => {
		const count = rows.length;
		// get() намеренно: подписка на хранилище здесь создала бы цикл «чтение-запись».
		get(virtualizer).setOptions({ count });
	});

	$effect(() => {
		const idx = appState.opEnsureRow;
		if (idx >= 0 && idx < rows.length) {
			requestAnimationFrame(() => {
				get(virtualizer).scrollToIndex(idx, { align: 'end' });
			});
		}
	});

	function headClass(r: OperationRow): string {
		return [
			r.isSelected ? 'row-selected' : '',
			r.detailRole === 1 ? 'row-head' : '',
			r.detailRole === 2 ? 'row-child' : '',
			appState.viewStripes ? 'row-striped' : '',
		]
			.filter(Boolean)
			.join(' ');
	}

	function isEditable(r: OperationRow): boolean {
		const isDebt = r.detailRole === 1 && (r.category === 'Долг' || r.category === 'Ссуда');
		return r.detailRole !== 1 || isDebt;
	}

	function editing(idx: number, col: number): boolean {
		return appState.opEditRow === idx && appState.opEditCol === col;
	}

	/** Можно ли открыть эту ячейку на правку (те же правила, что в startEdit). */
	function cellEditable(r: OperationRow, def: ColDef): boolean {
		if (!isEditable(r)) return false;
		if (def.key === 'flags') return false;
		if (
			def.key === 'account' ||
			def.key === 'currency' ||
			def.key === 'rub' ||
			def.key === 'balance' ||
			def.key === 'remainPct'
		) return false;
		const head = r.detailRole === 1;
		const isDebt = head && (r.category === 'Долг' || r.category === 'Ссуда');
		if (def.key === 'date' && head && !isDebt) return false;
		if (def.key === 'expense' || def.key === 'income') return canEditAmount(r, def);
		return (
			def.key === 'date' ||
			def.key === 'category' ||
			def.key === 'contents' ||
			def.key === 'address' ||
			def.key === 'destination' ||
			def.key === 'notes'
		);
	}

	/** Следующая редактируемая ячейка в той же строке после col. */
	function nextEditableCell(rowIdx: number, col: number, opId: number | undefined) {
		const idx = opId !== undefined ? rows.findIndex((r) => r.id === opId) : rowIdx;
		if (idx < 0) return null;
		const r = rows[idx];
		if (!r) return null;
		const cur = visibleCols.findIndex((c) => c.col === col);
		if (cur < 0) return null;
		for (let i = cur + 1; i < visibleCols.length; i++) {
			const def = visibleCols[i];
			if (cellEditable(r, def)) return { row: idx, col: def.col };
		}
		return null;
	}

	function cellAnchor(e: MouseEvent): HTMLElement | null {
		const t = e.target as HTMLElement | null;
		return t?.closest('.td') as HTMLElement | null;
	}

	/** Координаты попапа по левому краю ячейки (якорь — ячейка). */
	function popPosForCell(cell: HTMLElement | null, w: number, h: number, fallback: MouseEvent) {
		if (cell) {
			const r = cell.getBoundingClientRect();
			return {
				x: Math.max(4, Math.min(r.left, window.innerWidth - w - 12)),
				y: Math.max(4, Math.min(r.bottom + 2, window.innerHeight - h - 12)),
			};
		}
		return {
			x: Math.max(4, Math.min(fallback.clientX, window.innerWidth - w - 12)),
			y: Math.max(4, Math.min(fallback.clientY + 2, window.innerHeight - h - 12)),
		};
	}

	function closeAllPops() {
		flagPop = null;
		calcPop = null;
		datePop = null;
		comboPop = null;
		headCtx = null;
		rowCtx = null;
	}
	function openDatePop(e: MouseEvent, idx: number, value: string) {
		closeAllPops();
		const p = popPosForCell(cellAnchor(e), 296, 372, e);
		datePop = { row: idx, value, ...p };
	}

	function categoryAllowsExpense(cat: string): boolean {
		return !['Долг', 'Приход', 'Возврат ссуды'].includes(cat);
	}
	function categoryAllowsIncome(cat: string): boolean {
		return !['Перевод со счета', 'Ссуда', 'Расход', 'Возврат долга'].includes(cat);
	}
	function canEditAmount(r: OperationRow, def: ColDef): boolean {
		if (def.key === 'expense') return categoryAllowsExpense(r.category);
		if (def.key === 'income') return categoryAllowsIncome(r.category);
		return true;
	}

	function cellClick(e: MouseEvent, idx: number, def: ColDef) {
		e.stopPropagation();
		// Клик по другой ячейке — это щелчок вне попапа: закрываем открытые попапы.
		closeAllPops();
		const r = rows[idx];
		if (!r) return;
		// Метки открываются попапом.
		if (def.key === 'flags') {
			openFlags(e, idx);
			return;
		}
		void send('on_row_selected', { idx });
		// Один клик — сразу вход в редактирование (кроме не-редактируемых колонок).
		if (editing(idx, def.col)) return;
		startEdit(e, idx, def);
	}

	function commitDate(v: string) {
		if (!datePop) return;
		const row = datePop.row;
		datePop = null;
		if (v && v !== appState.ops?.[row]?.date) void send('on_cell_committed', { row, col: 0, val: v });
	}

	function openComboPop(e: MouseEvent, idx: number, def: ColDef, value: string, category?: string) {
		closeAllPops();
		let items: ComboItem[] =
			def.key === 'category'
				? appState.categories ?? []
				: def.key === 'address'
					? appState.addresses ?? []
					: appState.destinations ?? [];
		// Для "Перевод со счета" адресат выбирается только из счетов.
		if (def.key === 'address' && (category ?? rows[idx]?.category) === 'Перевод со счета') {
			items = (appState.accounts ?? []).map((a) => ({ id: a.id, text: a.text }));
		}
		const p = popPosForCell(cellAnchor(e), 248, 300, e);
		comboPop = { row: idx, col: def.col, value, items, allowEmpty: def.key !== 'category', ...p };
	}

	function commitCombo(v: string) {
		if (!comboPop) return;
		const { row, col } = comboPop;
		comboPop = null;
		void send('on_cell_committed', { row, col, val: v });
	}

	function startEdit(e: MouseEvent, idx: number, def: ColDef) {
		const r = rows[idx];
		if (!r) return;
		const head = r.detailRole === 1;
		const isDebt = head && (r.category === 'Долг' || r.category === 'Ссуда');
		// У обычных строк-заголовков дата не редактируется, метки — только кликом по меткам.
		if (def.key === 'date' && head && !isDebt) return;
		if (def.key === 'flags') return;
		if (def.key === 'account' || def.key === 'currency' || def.key === 'rub' || def.key === 'balance' || def.key === 'remainPct') return;
		if (!isEditable(r)) return;
		if ((def.key === 'expense' || def.key === 'income') && !canEditAmount(r, def)) return;
		ignoreBlur = false;
		// Дата/справочники редактируются через inline input + кнопку попапа (п.2).
		if (def.key === 'date' || def.key === 'category' || def.key === 'address' || def.key === 'destination') {
			void send('on_cell_clicked', { row: idx, col: def.col });
			return;
		}
		void send('on_cell_clicked', { row: idx, col: def.col });
	}

	function cellDblClick(e: MouseEvent, idx: number, def: ColDef) {
		e.stopPropagation();
		// Один клик уже запускает редактирование; dblclick оставляем как совместимый no-op.
		if (!editing(idx, def.col)) startEdit(e, idx, def);
	}

	function openFlags(e: MouseEvent, idx: number) {
		closeAllPops();
		flagPop = { idx, x: Math.min(e.clientX, window.innerWidth - 280), y: e.clientY };
		void send('on_cell_clicked', { row: idx, col: 8 });
	}

	function openCalc(e: MouseEvent, idx: number, col: number) {
		closeAllPops();
		const p = popPosForCell(cellAnchor(e), 250, 360, e);
		calcPop = { row: idx, col, ...p };
		void send('on_tcalc_open', { row: idx, col });
	}

	// Гасим blur, который возникает при размонтировании редактора после
	// «Применить»/«Закрыть» в калькуляторе: иначе старое значение ячейки затрёт новое.
	// Пауза с запасом: размонтирование приходит уже после ответа бэкенда.
	let ignoreBlur = false;

	function muteBlur() {
		ignoreBlur = true;
		window.setTimeout(() => (ignoreBlur = false), 500);
	}

	function commit(row: number, col: number, val: string) {
		if (ignoreBlur) return;
		void send('on_cell_committed', { row, col, val });
	}

	let tabBusy = false;

	async function commitAdvance(row: number, col: number, val: string) {
		if (tabBusy) return;
		tabBusy = true;
		try {
			muteBlur();
			const opId = rows[row]?.id;
			await send('on_cell_committed', { row, col, val });
			const next = nextEditableCell(row, col, opId);
			if (!next) return;
			await send('on_row_selected', { idx: next.row });
			await send('on_cell_clicked', { row: next.row, col: next.col });
		} finally {
			tabBusy = false;
		}
	}

	function commitFinish(row: number, col: number, val: string) {
		muteBlur();
		void send('on_cell_committed', { row, col, val });
	}

	function cancelCellEdit() {
		muteBlur();
		closeAllPops();
		if (appState.opEditRow >= 0) {
			patchOne('opEditRow', -1);
			patchOne('opEditCol', -1);
		}
	}

	function cellKeyDown(e: KeyboardEvent, row: number, col: number, val: string) {
		if (e.key === 'Escape') {
			e.preventDefault();
			e.stopPropagation();
			cancelCellEdit();
			return;
		}
		if (e.key === 'Enter') {
			e.preventDefault();
			if (!e.repeat) commitFinish(row, col, val);
			return;
		}
		if (e.key === 'Tab' && !e.shiftKey) {
			e.preventDefault();
			if (!e.repeat) void commitAdvance(row, col, val);
		}
	}

	function cancelFlags() {
		flagPop = null;
		patchOne('opEditRow', -1);
		patchOne('opEditCol', -1);
	}

	function saveFlags() {
		void send('on_op_table_flag_save');
		flagPop = null;
	}

	function closeCalc() {
		muteBlur();
		calcPop = null;
		void send('on_tcalc_close');
	}

	function acceptCalc() {
		muteBlur();
		void send('on_tcalc_accept');
		calcPop = null;
	}

	function focusOnMount(node: HTMLInputElement | HTMLSelectElement) {
		node.focus();
		if (node instanceof HTMLInputElement) node.select();
	}

	function startResize(e: PointerEvent, key: string) {
		e.preventDefault();
		const startX = e.clientX;
		const startW = widths[key] ?? DEFAULT_COLS.find((c) => c.key === key)?.width ?? 100;
		const move = (ev: PointerEvent) => {
			widths[key] = Math.max(40, startW + ev.clientX - startX);
		};
		const up = () => {
			window.removeEventListener('pointermove', move);
			window.removeEventListener('pointerup', up);
		};
		window.addEventListener('pointermove', move);
		window.addEventListener('pointerup', up);
	}

	function syncScroll() {
		if (headWrapEl && bodyEl) headWrapEl.scrollLeft = bodyEl.scrollLeft;
	}

	function closePops(e: MouseEvent) {
		const t = e.target as HTMLElement | null;
		// Любой клик вне попапа закрывает попапы. Клик по триггеру/ячейке может открыть новый попап после этого.
		if (!t?.closest('.ctx-menu')) {
			headCtx = null;
			rowCtx = null;
		}
		if (t?.closest('.flags-popup, .calc-popup, .date-popup, .combo-popup')) return;
		flagPop = null;
		calcPop = null;
		datePop = null;
		comboPop = null;
	}

	function onWindowKeyDown(e: KeyboardEvent) {
		if (e.key !== 'Escape') return;
		headCtx = null;
		rowCtx = null;
		flagPop = null;
		calcPop = null;
		datePop = null;
		comboPop = null;
		if (appState.opEditRow >= 0) {
			muteBlur();
			patchOne('opEditRow', -1);
			patchOne('opEditCol', -1);
		}
	}
</script>

<svelte:window onclick={closePops} onkeydown={onWindowKeyDown} />

<div class="ops-table" role="grid" aria-label="Таблица операций">
	<div class="table-head-wrap" role="rowgroup" bind:this={headWrapEl}>
		<div class="table-head" role="row" style="min-width:{totalWidth}px">
			<div class="th th-marker" role="columnheader" style="width:32px; flex:0 0 32px"></div>
			{#each visibleCols as def (def.key)}
				<div
					class="th"
					class:cell-right={def.right}
					style="width:{widths[def.key] ?? def.width}px; flex:0 0 {widths[def.key] ?? def.width}px"
					role="columnheader"
					tabindex="0"
					oncontextmenu={openHeadCtx}
					onclick={() => void send('on_header_clicked', { col: def.col })}
					onkeydown={(e) => {
						if (e.key === 'Enter' || e.key === ' ') {
							e.preventDefault();
							void send('on_header_clicked', { col: def.col });
						}
					}}
				>
					<span class="th-title">
						{colTitle(def)}
						<span class="th-arrow">{appState.sortArrows?.[def.col] ?? ''}</span>
					</span>
					<button
						type="button"
						class="resize-handle"
						title="Изменить ширину колонки"
						aria-label="Изменить ширину колонки"
						onpointerdown={(e) => startResize(e, def.key)}
						onclick={(e) => e.stopPropagation()}
					></button>
				</div>
			{/each}
		</div>
	</div>

	<div class="table-body" role="rowgroup" bind:this={bodyEl} onscroll={syncScroll}>
		<div class="table-canvas" style="height:{totalSize}px; min-width:{totalWidth}px">
			{#each virtualItems as vi (vi.key)}
				{@const r = rows[vi.index]}
				{#if r}
					<div
						class="tr {headClass(r)} {r.isAuto ? 'row-auto' : ''}"
						style="top:{vi.start}px; height:27px; min-width:{totalWidth}px"
						role="row"
						tabindex="-1"
						aria-selected={r.isSelected}
						oncontextmenu={(e) => openRowCtx(e, vi.index)}
						onclick={() => void send('on_row_selected', { idx: vi.index })}
						onkeydown={(e) => {
							if (e.key === 'Enter') void send('on_row_selected', { idx: vi.index });
						}}
					>
						<div class="td td-marker" role="gridcell" tabindex="-1" style="width:32px; flex:0 0 32px" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.stopPropagation()}>
							{#if r.detailRole === 1}
								<button
									class="row-expand"
									onclick={() => void send('on_row_expand', { idx: vi.index })}
								>{r.isExpanded ? '−' : '+'}</button>
							{:else}
								<input
									class="row-check"
									type="checkbox"
									checked={r.isChecked}
									onclick={(e) => e.stopPropagation()}
									onchange={(e) =>
										void send('on_row_toggled', {
											idx: vi.index,
											checked: (e.currentTarget as HTMLInputElement).checked,
										})}
								/>
							{/if}
						</div>

						{#each visibleCols as def (def.key)}
							{@const edit = isEditable(r) && editing(vi.index, def.col)}
							<div
								class="td"
								class:cell-right={def.right}
								class:child-cell={r.detailRole === 2}
								style="width:{widths[def.key] ?? def.width}px; flex:0 0 {widths[def.key] ?? def.width}px"
								role="gridcell"
								tabindex="-1"
								onclick={(e) => cellClick(e, vi.index, def)}
								ondblclick={(e) => cellDblClick(e, vi.index, def)}
								onkeydown={(e) => {
									if (e.key === 'Enter') cellDblClick(e as unknown as MouseEvent, vi.index, def);
								}}
							>
								{#if def.key === 'date'}
									{#if edit}
										<span class="cell-edit">
											<input class="cell-input" use:focusOnMount value={r.date} onblur={(e) => commit(vi.index, 0, e.currentTarget.value)} onkeydown={(e) => cellKeyDown(e, vi.index, 0, e.currentTarget.value)} />
											<button class="calc-trigger" title="Календарь" onmousedown={(e) => e.preventDefault()} onclick={(e) => { e.stopPropagation(); openDatePop(e, vi.index, r.date); }}>▾</button>
										</span>
									{:else}
										<span>{r.date}</span>
									{/if}
								{:else if def.key === 'category'}
									{#if edit}
										<span class="cell-edit">
											<input class="cell-input" use:focusOnMount value={r.category} onblur={(e) => commit(vi.index, 1, e.currentTarget.value)} onkeydown={(e) => cellKeyDown(e, vi.index, 1, e.currentTarget.value)} />
											<button class="calc-trigger" title="Список" onmousedown={(e) => e.preventDefault()} onclick={(e) => { e.stopPropagation(); openComboPop(e, vi.index, def, r.category); }}>▾</button>
										</span>
									{:else if canAddDebtReturn(r)}
										<span class="cell-debt-head">
											<span class="cell-head">{r.category}</span>
											<button
												type="button"
												class="cat-add"
												title={r.category === 'Долг' ? 'Добавить возврат долга' : 'Добавить возврат ссуды'}
												onmousedown={(e) => e.preventDefault()}
												onclick={(e) => addDebtReturn(e, r)}
											>+</button>
										</span>
									{:else}
										<span class:cell-head={r.detailRole === 1}>{r.category}</span>
									{/if}
								{:else if def.key === 'contents'}
									{#if edit}
										<input class="cell-input" use:focusOnMount value={r.contents} onblur={(e) => commit(vi.index, 2, e.currentTarget.value)} onkeydown={(e) => cellKeyDown(e, vi.index, 2, e.currentTarget.value)} />
									{:else}
										<span class:muted={r.isUnconfirmed}>{r.contents}</span>
									{/if}
								{:else if def.key === 'address'}
									{#if edit}
										<span class="cell-edit">
											<input class="cell-input" use:focusOnMount value={r.address} onblur={(e) => commit(vi.index, 3, e.currentTarget.value)} onkeydown={(e) => cellKeyDown(e, vi.index, 3, e.currentTarget.value)} />
											<button class="calc-trigger" title="Список" onmousedown={(e) => e.preventDefault()} onclick={(e) => { e.stopPropagation(); openComboPop(e, vi.index, def, r.address, r.category); }}>▾</button>
										</span>
									{:else}
										<span>{r.address}</span>
									{/if}
								{:else if def.key === 'destination'}
									{#if edit}
										<span class="cell-edit">
											<input class="cell-input" use:focusOnMount value={r.destination} onblur={(e) => commit(vi.index, 4, e.currentTarget.value)} onkeydown={(e) => cellKeyDown(e, vi.index, 4, e.currentTarget.value)} />
											<button class="calc-trigger" title="Список" onmousedown={(e) => e.preventDefault()} onclick={(e) => { e.stopPropagation(); openComboPop(e, vi.index, def, r.destination); }}>▾</button>
										</span>
									{:else}
										<span>{r.destination}</span>
									{/if}
								{:else if def.key === 'expense' || def.key === 'income'}
									{@const col = def.key === 'expense' ? 5 : 6}
									{@const value = def.key === 'expense' ? r.expense : r.income}
									{#if edit}
										<span class="cell-edit">
											<input class="cell-input" use:focusOnMount value={value} onblur={(e) => commit(vi.index, col, e.currentTarget.value)} onkeydown={(e) => cellKeyDown(e, vi.index, col, e.currentTarget.value)} />
											<button
												class="calc-trigger"
												title="Калькулятор"
												onmousedown={(e) => e.preventDefault()}
												onclick={(e) => { e.stopPropagation(); openCalc(e, vi.index, col); }}
											>🧮</button>
										</span>
									{:else}
										<span class={def.key === 'expense' ? 'amount-expense' : 'amount-income'}>{value}</span>
									{/if}
								{:else if def.key === 'flags'}
									<span class="cell-flags">
										{#each (r.flagsList ?? []).slice(0, 8) as f, i (f.id + '-' + i)}
											<FlagGlyph icon={f.icon} color={f.color} />
										{/each}
									</span>
								{:else if def.key === 'notes'}
									{#if edit}
										<input class="cell-input" use:focusOnMount value={r.notes} onblur={(e) => commit(vi.index, 9, e.currentTarget.value)} onkeydown={(e) => cellKeyDown(e, vi.index, 9, e.currentTarget.value)} />
									{:else}
										<span class="muted">{r.notes}</span>
									{/if}
								{:else if def.key === 'account'}
									<span>{r.account}</span>
								{:else if def.key === 'currency'}
									<span>{r.detailRole === 2 ? '' : r.currency}</span>
								{:else if def.key === 'rub'}
									<span>{r.detailRole === 2 ? '' : r.rub}</span>
								{:else if def.key === 'balance'}
									<span>{r.detailRole === 2 ? '' : debtTab ? r.remain : r.balance}</span>
								{:else if def.key === 'remainPct'}
									<span>{r.detailRole === 2 ? '' : r.remainPct}</span>
								{/if}
							</div>
						{/each}
					</div>
				{/if}
			{/each}
		</div>
	</div>

	{#if !rows.length}
		<div class="table-hint">Нет операций. Добавьте операцию панелью инструментов.</div>
	{/if}
</div>

{#if headCtx}
	<ContextMenu x={headCtx.x} y={headCtx.y} items={headCtxItems} onselect={headPick} />
{/if}

{#if rowCtx}
	<ContextMenu x={rowCtx.x} y={rowCtx.y} items={rowCtxItems} onselect={rowPick} />
{/if}

{#if datePop}
	<CellDate
		value={datePop.value}
		x={datePop.x}
		y={datePop.y}
		onpick={commitDate}
		onclose={() => (datePop = null)}
	/>
{/if}

{#if comboPop}
	<CellCombo
		items={comboPop.items}
		value={comboPop.value}
		x={comboPop.x}
		y={comboPop.y}
		allowEmpty={comboPop.allowEmpty}
		onpick={commitCombo}
		onclose={() => (comboPop = null)}
	/>
{/if}

{#if flagPop}
	<div
		class="popover flags-popup"
		role="dialog"
		aria-label="Метки операции"
		tabindex="-1"
		style="left:{flagPop.x}px; top:{flagPop.y}px"
		onclick={(e) => e.stopPropagation()}
		onkeydown={(e) => {
			if (e.key === 'Escape') cancelFlags();
		}}
	>
		{#each appState.flagItems ?? [] as f, i (f.id)}
			<label class="check-row">
				<input
					type="checkbox"
					checked={!!appState.opTableFlagsChecked?.[i]}
					onchange={(e) =>
						void send('on_op_table_flag_toggled', {
							idx: i,
							val: (e.currentTarget as HTMLInputElement).checked,
						})}
				/>
				<span><FlagGlyph icon={f.icon} color={f.color} /> {f.name}</span>
			</label>
		{/each}
		<div class="flags-actions">
			<button class="btn primary" onclick={saveFlags}>Сохранить</button>
			<button class="btn" onclick={cancelFlags}>Отмена</button>
		</div>
	</div>
{/if}

{#if calcPop}
	<div
		class="popover calc-popup"
		role="dialog"
		aria-label="Калькулятор"
		tabindex="-1"
		style="left:{calcPop.x}px; top:{calcPop.y}px"
		onclick={(e) => e.stopPropagation()}
		onkeydown={(e) => {
			if (e.key === 'Escape') closeCalc();
		}}
	>
		<div class="calc-expr">{appState.tcalcExpr}</div>
		<CalcPad onKey={(k) => void send('on_tcalc_key', { k })} />
		<button class="btn block" onmousedown={(e) => e.preventDefault()} onclick={acceptCalc}>Применить</button>
		<button class="btn text" onclick={closeCalc}>Закрыть</button>
	</div>
{/if}
