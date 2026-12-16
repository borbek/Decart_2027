<script lang="ts">
	import { appState } from '$lib/state/store.svelte';
</script>

<div class="app-statusbar">
	<span class="muted">База: {appState.dbTitle}</span>
	<span class="spacer"></span>
	<b>Баланс: {appState.status?.balance ?? ''}</b>
	<span>{appState.status?.currency ?? ''}</span>
	<span class="app-vsep"></span>
	<span class="muted">ФИЛЬТР</span>
	<span class="filter-box">{appState.status?.filter ?? ''}</span>
</div>
