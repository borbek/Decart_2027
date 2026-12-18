<script lang="ts">
	import { appState, send } from '$lib/state/store.svelte';
	import { icon } from '$lib/icons';
	import { confirmAction } from '$lib/confirm.svelte';
	import ContextMenu from './ContextMenu.svelte';
	import type { CtxMenuItem } from '$lib/context-menu';

	type Btn = { id: string; icon: string; tip: string; enabled?: boolean } | 'sep';

	const BUTTONS: Btn[] = [
		{ id: 'new-doc', icon: 'new-doc', tip: 'Новая база...' },
		{ id: 'open', icon: 'open', tip: 'Открыть базу...' },
		{ id: 'save', icon: 'save', tip: 'Создать резервную копию...' },
		'sep',
		{ id: 'print', icon: 'print', tip: 'Напечатать текущий документ', enabled: false },
		{ id: 'preview', icon: 'preview', tip: 'Предварительный просмотр', enabled: false },
		'sep',
		{ id: 'copy', icon: 'copy', tip: 'Скопировать в Буфер' },
		{ id: 'cut', icon: 'cut', tip: 'Вырезать в Буфер' },
		{ id: 'paste', icon: 'paste', tip: 'Вставить из Буфера' },
		'sep',
		{ id: 'add-op', icon: 'add-op', tip: 'Добавить операцию' },
		{ id: 'delete-op', icon: 'delete-op', tip: 'Удалить операцию' },
		{ id: 'detail-op', icon: 'detail', tip: 'Детализировать операцию' },
		{ id: 'undetail-op', icon: 'undetail', tip: 'Удалить детализацию' },
		'sep',
		{ id: 'filter-toggle', icon: 'filter', tip: 'Включение/отключение фильтра' },
		{ id: 'filter-settings', icon: 'props', tip: 'Настройка фильтра...' },
		{ id: 'reports', icon: 'reports', tip: 'Формирование отчетов...' },
		{ id: 'masters', icon: 'masters', tip: 'Мастера...' },
		{ id: 'op-props', icon: 'settings', tip: 'Свойства текущей операции...' },
		{ id: 'statement', icon: 'statement', tip: 'Получить выписку по счету...', enabled: false },
		{ id: 'declaration', icon: 'declaration', tip: 'Налоговая декларация' },
	];

	let ctx = $state<{ x: number; y: number } | null>(null);

	const ctxItems = $derived.by((): CtxMenuItem[] => [
		{ id: 'view-tabs-top', label: 'Панель закладок вверху', checked: !!appState.viewTabsTop },
		{ separator: true },
		{ id: 'view-toolbar', label: 'Панель инструментов', checked: !!appState.viewToolbar },
		{ id: 'view-info', label: 'Информационная панель', checked: !!appState.viewInfo },
	]);

	function onContext(e: MouseEvent) {
		e.preventDefault();
		e.stopPropagation();
		ctx = {
			x: Math.max(4, Math.min(e.clientX, window.innerWidth - 230)),
			y: Math.max(4, Math.min(e.clientY, window.innerHeight - 130)),
		};
	}

	function ctxPick(id: string) {
		ctx = null;
		if (id) void send('on_menu_action', { menu: 'view', action: id });
	}

	function act(id: string) {
		// «Мастера» — подменю «Настройка → Мастера»: открываем его как из меню.
		// Откладываем на микрозадачу, чтобы клик по кнопке не закрыл меню
		// обработчиком клика вне меню в AppMenu.
		if (id === 'masters') {
			queueMicrotask(() =>
				window.dispatchEvent(
					new CustomEvent('app-open-menu', { detail: { menu: 'conf', submenu: 'masters' } }),
				),
			);
			return;
		}
		const run = () => void send('on_toolbar_action', { id });
		if (id === 'delete-op') {
			confirmAction('Удалить операцию?', 'Операция будет удалена без возможности отмены.', run);
			return;
		}
		run();
	}
</script>

<svelte:window onclick={() => (ctx = null)} />

<div
	class="app-toolbar"
	class:big={appState.viewBigButtons}
	role="toolbar"
	tabindex="-1"
	oncontextmenu={onContext}
>
	{#each BUTTONS as b, i (b === 'sep' ? `sep-${i}` : b.id)}
		{#if b === 'sep'}
			<span class="app-toolbar-sep"></span>
		{:else}
			<button
				class="app-tool-btn"
				class:big={appState.viewBigButtons}
				class:bw={appState.viewBwButtons}
				disabled={b.enabled === false}
				title={appState.viewTooltips ? b.tip : ''}
				onclick={() => act(b.id)}
			>
				<img src={icon(b.icon)} alt="" />
			</button>
		{/if}
	{/each}
	<span class="spacer"></span>
	<button
		class="app-tool-btn"
		title={appState.viewTooltips ? 'О программе' : ''}
		onclick={() => act('about')}
	>
		<img src={icon('about')} alt="" />
	</button>
</div>

{#if ctx}
	<ContextMenu x={ctx.x} y={ctx.y} items={ctxItems} onselect={ctxPick} />
{/if}
