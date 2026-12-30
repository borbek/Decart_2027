<script lang="ts">
	import { onMount } from 'svelte';
	import { app, bootstrap, setErrorHandler, appState, tipsState } from '$lib/state/store.svelte';
	import AppMenu from '$lib/components/AppMenu.svelte';
	import Toolbar from '$lib/components/Toolbar.svelte';
	import TabBar from '$lib/components/TabBar.svelte';
	import StatusBar from '$lib/components/StatusBar.svelte';
	import OpsTable from '$lib/components/OpsTable.svelte';
	import ConfirmHost from '$lib/components/confirm-host.svelte';
	import OpDialog from '$lib/dialogs/OpDialog.svelte';
	import AccountDialog from '$lib/dialogs/AccountDialog.svelte';
	import OpPropsDialog from '$lib/dialogs/OpPropsDialog.svelte';
	import RefDialog from '$lib/dialogs/RefDialog.svelte';
	import CurrencyDialog from '$lib/dialogs/CurrencyDialog.svelte';
	import BookmarkDialog from '$lib/dialogs/BookmarkDialog.svelte';
	import BookmarkAddDialog from '$lib/dialogs/BookmarkAddDialog.svelte';
	import GroupDialog from '$lib/dialogs/GroupDialog.svelte';
	import FilterDialog from '$lib/dialogs/FilterDialog.svelte';
	import ReportDialog from '$lib/dialogs/ReportDialog.svelte';
	import ReportViewer from '$lib/dialogs/ReportViewer.svelte';
	import SettingsWindow from '$lib/dialogs/SettingsWindow.svelte';
	import GeneralSettingsWindow from '$lib/dialogs/GeneralSettingsWindow.svelte';
	import FilterSettingsDialog from '$lib/dialogs/FilterSettingsDialog.svelte';
	import DeclarationDialog from '$lib/dialogs/DeclarationDialog.svelte';
	import MessageDialog from '$lib/dialogs/MessageDialog.svelte';
	import TipsDialog from '$lib/dialogs/TipsDialog.svelte';

	let error = $state<string | null>(null);
	const LOAD_STAGES = [
		'Открываем базу данных…',
		'Проверяем периодические операции…',
		'Начисляем проценты…',
		'Загружаем таблицу операций…',
		'Почти готово…',
	];
	let loadStage = $state(LOAD_STAGES[0]);

	onMount(() => {
		setErrorHandler((text) => (error = text));
		void bootstrap();
	});

	$effect(() => {
		if (app.ready) return;
		let i = 0;
		loadStage = LOAD_STAGES[0];
		const timer = window.setInterval(() => {
			i = Math.min(i + 1, LOAD_STAGES.length - 1);
			loadStage = LOAD_STAGES[i];
		}, 450);
		return () => window.clearInterval(timer);
	});
</script>

<svelte:window oncontextmenu={(e) => e.preventDefault()} />

<div class="app">
	<svelte:boundary onerror={(e) => console.error('[render]', e)}>
		<AppMenu />
		<div class="app-body">
			{#if appState.viewToolbar}<Toolbar />{/if}
			{#if appState.viewTabsTop}<TabBar />{/if}
			<OpsTable />
			{#if !appState.viewTabsTop}<TabBar />{/if}
			{#if appState.viewInfo}<StatusBar />{/if}
		</div>

		{#if !app.ready}
			<div class="loading-overlay">
				<div class="loading-card">
					<div class="loading-title">Загрузка</div>
					<div class="loading-stage">{loadStage}</div>
					<div class="loading-bar"><span></span></div>
				</div>
			</div>
		{/if}

		{#if appState.opDialogVisible}<OpDialog />{/if}
		{#if appState.accountDialogVisible}<AccountDialog />{/if}
		{#if appState.opPropsVisible}<OpPropsDialog />{/if}
		{#if appState.groupDialogVisible}<GroupDialog />{/if}
		{#if appState.refDialogVisible}<RefDialog />{/if}
		{#if appState.currencyDialogVisible}<CurrencyDialog />{/if}
		{#if appState.filterDialogVisible}<FilterDialog />{/if}
		{#if appState.bookmarkDialogVisible}<BookmarkDialog />{/if}
		{#if appState.bookmarkAddVisible}<BookmarkAddDialog />{/if}
		{#if appState.reportDialogVisible}<ReportDialog />{/if}
		{#if appState.reportViewerVisible}<ReportViewer />{/if}
		{#if appState.generalSettingsVisible}<GeneralSettingsWindow />{/if}
		{#if appState.settingsVisible}<SettingsWindow />{/if}
		{#if appState.filterSettingsVisible}<FilterSettingsDialog />{/if}
		{#if appState.declarationDialogVisible}<DeclarationDialog />{/if}
		{#if tipsState().visible}<TipsDialog />{/if}
		{#if appState.messageVisible}<MessageDialog />{/if}

		<ConfirmHost />

		{#snippet failed(err, reset)}
			<div class="status-error">
				<div class="error-card">
					<span>Ошибка отрисовки: {err instanceof Error ? err.message : String(err)}</span>
					<button class="btn tiny" onclick={reset}>Перерисовать</button>
				</div>
			</div>
		{/snippet}
	</svelte:boundary>

	{#if error}
		<div class="status-error">
			<div class="error-card">
				<span>{error}</span>
				<button class="btn tiny" onclick={() => (error = null)}>×</button>
			</div>
		</div>
	{/if}
</div>
