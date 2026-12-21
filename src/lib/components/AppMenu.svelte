<script lang="ts">
	import { onMount } from 'svelte';
	import { appState } from '$lib/state/store.svelte';
	import { send } from '$lib/state/store.svelte';
	import type { MenuAction } from '$lib/generated/types';
	import { confirmAction } from '$lib/confirm.svelte';

	const LABELS: { id: string; label: string }[] = [
		{ id: 'file', label: 'Документ' },
		{ id: 'edit', label: 'Правка' },
		{ id: 'view', label: 'Вид' },
		{ id: 'conf', label: 'Настройка' },
		{ id: 'bookmarks', label: 'Закладки' },
		{ id: 'ops', label: 'Операции' },
		{ id: 'report', label: 'Отчеты' },
		{ id: 'internet', label: 'Интернет' },
		{ id: 'help', label: '?' },
	];

	let openId = $state('');
	let subFor = $state('');

	function open(id: string) {
		openId = id;
		subFor = '';
		void send('on_menu_action', { menu: '_open', action: id });
	}

	function close() {
		openId = '';
		subFor = '';
	}

	function toggle(id: string) {
		if (openId === id) close();
		else open(id);
	}

	function hover(id: string) {
		if (openId && openId !== id) open(id);
	}

	function childItems(a: MenuAction): MenuAction[] {
		if (!a.submenu) return [];
		return (appState.menuAll ?? []).filter((x) => x.menu === a.submenu && x.visible);
	}

	// Пункты открытого меню берём сразу из общего списка, не дожидаясь
	// ответа бэкенда с отфильтрованным menuActions: иначе при первом открытии
	// на кадр показывался весь список всех меню (высокий попап до низа окна).
	function menuItems(menu: string): MenuAction[] {
		return (appState.menuAll ?? []).filter((x) => x.menu === menu && x.visible);
	}

	function pick(a: MenuAction) {
		if (a.separator || !a.enabled) return;
		if (a.submenu) return;
		const run = () => void send('on_menu_action', { menu: a.menu, action: a.id });
		if (a.id === 'delete-op') {
			confirmAction('Удалить операцию?', 'Операция будет удалена без возможности отмены.', run);
			if (openId !== 'view') close();
			return;
		}
		run();
		if (openId !== 'view') close();
		else open(openId);
	}

	function onDocClick(e: MouseEvent) {
		const t = e.target as HTMLElement | null;
		if (!t?.closest?.('.app-menubar')) close();
	}

	// Кнопка «Мастера» на панели инструментов открывает то же подменю
	// «Настройка → Мастера», что и пункт меню.
	onMount(() => {
		const onOpen = (e: Event) => {
			const d = (e as CustomEvent<{ menu?: string; submenu?: string }>).detail;
			if (!d?.menu) return;
			open(d.menu);
			if (d.submenu) subFor = d.submenu;
		};
		window.addEventListener('app-open-menu', onOpen);
		return () => window.removeEventListener('app-open-menu', onOpen);
	});
</script>

<svelte:window onclick={onDocClick} />

<div class="app-menubar">
	{#each LABELS as m (m.id)}
		<div class="menu-wrap">
			<button
				class="app-menu-label"
				class:open={openId === m.id}
				onclick={(e) => {
					e.preventDefault();
					toggle(m.id);
				}}
				onmouseenter={() => hover(m.id)}
			>
				{m.label}
			</button>
			{#if openId === m.id}
				<div class="app-menu-drop" role="menu">
					{#each menuItems(m.id) as a, i (`${a.id}#${i}`)}
						{#if a.separator}
							<div class="menu-sep"></div>
						{:else}
							<div class="menu-entry">
								<button
									class="menu-item"
									class:disabled={!a.enabled}
									class:has-sub={!!a.submenu}
									onclick={() => pick(a)}
									onmouseenter={() => (subFor = a.submenu || '')}
								>
									<span class="menu-check">{a.checked ? '✓' : ''}</span>
									<span class="menu-title">{a.title}</span>
									{#if a.submenu}<span class="menu-arrow">▸</span>{/if}
								</button>
								{#if a.submenu && subFor === a.submenu && childItems(a).length}
									<div class="app-submenu-drop">
										{#each childItems(a) as c, i (`${c.id}#${i}`)}
											{#if c.separator}
												<div class="menu-sep"></div>
											{:else}
												<button
													class="menu-item"
													class:disabled={!c.enabled}
													onclick={() => pick(c)}
												>
													<span class="menu-check">{c.checked ? '✓' : ''}</span>
													<span class="menu-title">{c.title}</span>
												</button>
											{/if}
										{/each}
									</div>
								{/if}
							</div>
						{/if}
					{/each}
				</div>
			{/if}
		</div>
	{/each}
</div>
