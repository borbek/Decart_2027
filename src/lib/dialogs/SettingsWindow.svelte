<script lang="ts">
	import { appState, send, patch, patchOne } from '$lib/state/store.svelte';
	import DialogShell from '$lib/components/DialogShell.svelte';
	import Field from '$lib/components/Field.svelte';
	import CellDate from '$lib/components/CellDate.svelte';
	import FlagGlyph from '$lib/components/FlagGlyph.svelte';
	import { FLAG_COLORS } from '$lib/flags';
	import type {
		AccSettingsDraft,
		BookmarkDraft,
		CatSettingsDraft,
		ComboItem,
		CurrencyDraft,
		DestSettingsDraft,
		FlagSettingsDraft,
		SectionDraft,
	} from '$lib/generated/types';

	const TABS = [
		{ id: 0, label: 'Закладки' },
		{ id: 1, label: 'Разделы' },
		{ id: 2, label: 'Счета' },
		{ id: 3, label: 'Категории' },
		{ id: 5, label: 'Назначения' },
		{ id: 4, label: 'Адресаты' },
		{ id: 6, label: 'Валюты' },
		{ id: 7, label: 'Метки' },
	];
	const RATE_PERIODS = ['в год', 'в квартал', 'в месяц', 'в неделю', 'в день'];
	const ACCRUE_PERIODS = ['год', 'квартал', 'месяц', 'неделя', 'день'];
	const FLAG_ICONS = ['Галочка', 'Вопрос', 'Восклицание', 'Пирамида', 'Треугольник', 'Квадрат', 'Ромб', 'Флаг', 'Минус', 'Плюс', 'Рамка', 'Отметка'];

	const bookmark = $derived(appState.settingsBookmarkDraft as BookmarkDraft);
	const section = $derived(appState.settingsSectionDraft as SectionDraft);
	const acc = $derived(appState.settingsAccDraft as AccSettingsDraft);
	const cat = $derived(appState.settingsCatDraft as CatSettingsDraft);
	const dest = $derived(appState.settingsDestDraft as DestSettingsDraft);
	const addr = $derived(appState.settingsAddrDraft);
	const cur = $derived(appState.settingsCurDraft as CurrencyDraft);
	const flag = $derived(appState.settingsFlagDraft as FlagSettingsDraft);

	function setBookmark(p: Partial<BookmarkDraft>) {
		void patchOne('settingsBookmarkDraft', { ...bookmark, ...p });
	}
	function setSection(p: Partial<SectionDraft>) {
		void patchOne('settingsSectionDraft', { ...section, ...p });
	}
	async function setAcc(p: Partial<AccSettingsDraft>, field?: string) {
		await patch({ settingsAccDraft: { ...acc, ...p } });
		if (field && !appState.settingsAccAdding) {
			await send('on_settings_acc_field_changed', { f: field });
		}
	}

	let accReqOpen = $state(true);
	let accIntOpen = $state(false);
	let addrReqOpen = $state(false);
	let accWasCard = $state(false);
	let accWasAccrue = $state(false);
	let accDatePop = $state<{ x: number; y: number } | null>(null);
	let openDatePop = $state<{ x: number; y: number } | null>(null);

	$effect(() => {
		if (acc.isCard !== accWasCard) {
			accReqOpen = !acc.isCard;
			accWasCard = acc.isCard;
		}
	});
	$effect(() => {
		if (acc.accrue !== accWasAccrue) {
			accIntOpen = acc.accrue;
			accWasAccrue = acc.accrue;
		}
	});

	function popupPos(e: MouseEvent) {
		const r = (e.currentTarget as HTMLElement).getBoundingClientRect();
		return {
			x: Math.max(6, Math.min(r.left, window.innerWidth - 310)),
			y: Math.max(6, Math.min(r.bottom + 4, window.innerHeight - 360)),
		};
	}
	function openAccDate(e: MouseEvent) {
		e.stopPropagation();
		openDatePop = null;
		accDatePop = popupPos(e);
	}
	function pickAccDate(v: string) {
		accDatePop = null;
		void setAcc({ accrueFrom: v }, 'accrue-from');
	}
	function openOpenDate(e: MouseEvent) {
		e.stopPropagation();
		accDatePop = null;
		openDatePop = popupPos(e);
	}
	function pickOpenDate(v: string) {
		openDatePop = null;
		void setAcc({ openDate: v }, 'open-date');
	}
	async function setCat(p: Partial<CatSettingsDraft>, field?: string) {
		await patch({ settingsCatDraft: { ...cat, ...p } });
		if (field && !appState.settingsCatAdding) {
			await send('on_settings_cat_field_changed', { f: field });
		}
	}
	async function setDest(p: Partial<DestSettingsDraft>, field?: string) {
		await patch({ settingsDestDraft: { ...dest, ...p } });
		if (field && !appState.settingsDestAdding) {
			await send('on_settings_dest_field_changed', { f: field });
		}
	}
	async function setAddr(p: Partial<typeof addr>, field?: string) {
		await patch({ settingsAddrDraft: { ...addr, ...p } });
		if (field && !appState.settingsAddrAdding) {
			await send('on_settings_addr_field_changed', { f: field });
		}
	}
	async function setCur(p: Partial<CurrencyDraft>, field?: string) {
		await patch({ settingsCurDraft: { ...cur, ...p } });
		if (field && !appState.settingsCurAdding) {
			await send('on_settings_cur_field_changed', { f: field });
		}
	}

	function nameIndex(items: ComboItem[] | undefined, name: string): number {
		return (items ?? []).findIndex((c) => c.text === name);
	}
	function pickCatParent(i: number) {
		const name = i >= 0 ? appState.settingsCats[i]?.text ?? '' : '';
		void setCat({ belongsTo: name }, 'belongs-to');
	}
	function pickDestParent(i: number) {
		const name = i >= 0 ? appState.settingsDests[i]?.text ?? '' : '';
		void setDest({ belongsTo: name }, 'belongs-to');
	}
	function pickAddrParent(i: number) {
		const name = i >= 0 ? appState.settingsAddrs[i]?.text ?? '' : '';
		void setAddr({ belongsTo: name }, 'belongs-to');
	}
	function setFlag(p: Partial<FlagSettingsDraft>) {
		void patchOne('settingsFlagDraft', { ...flag, ...p });
	}

	async function pickAccCurrency(i: number) {
		const id = appState.currencies[i]?.id ?? 0;
		await patch({ settingsAccIdxCurrency: i, settingsAccDraft: { ...acc, currencyId: id } });
		if (!appState.settingsAccAdding) {
			await send('on_settings_acc_field_changed', { f: 'currency-id' });
		}
	}
	async function pickAccOwner(i: number) {
		const id = appState.accounts[i]?.id ?? 0;
		await patch({
			settingsAccIdxOwner: i,
			settingsAccDraft: { ...acc, belongsTo: id > 0 ? String(id) : '' },
		});
		if (!appState.settingsAccAdding) {
			await send('on_settings_acc_field_changed', { f: 'belongs-to' });
		}
	}
</script>

{#snippet refList(items: ComboItem[], selected: number, onSelect: (i: number) => void, width = 260)}
	<div class="list-pane" style="width:{width}px; flex:0 0 {width}px">
		{#each items ?? [] as item, i (`${item.id}#${i}`)}
			<button class="list-pane-row" data-selected={i === selected} title={item.text} onclick={() => onSelect(i)}>
				{item.text}
			</button>
		{/each}
	</div>
{/snippet}

{#snippet editActions(adding: boolean, onAdd: () => void, onDelete: () => void, onSave: () => void, onCancel: () => void)}
	<div class="edit-actions">
		<button class="btn block" disabled={adding} onclick={onAdd}>Добавить...</button>
		<button class="btn block" disabled={adding} onclick={onDelete}>Удалить...</button>
		{#if adding}
			<button class="btn primary block" onclick={onSave}>Сохранить</button>
			<button class="btn block" onclick={onCancel}>Не сохранять</button>
		{/if}
	</div>
{/snippet}

<svelte:window onclick={() => { accDatePop = null; openDatePop = null; }} onkeydown={(e) => { if (e.key === 'Escape') { accDatePop = null; openDatePop = null; } }} />

<DialogShell title="Настройка" width={1060}>
	<div class="tabs-strip">
		{#each TABS as t (t.id)}
			<button class="tabs-tab" class:active={appState.settingsTab === t.id} onclick={() => void send('on_settings_tab_selected', { idx: t.id })}>
				{t.label}
			</button>
		{/each}
	</div>

	<div class="settings-body">
		{#if appState.settingsTab === 0}
			{@render refList(appState.settingsBookmarks, appState.settingsBookmarkSelect, (i) => void send('on_settings_bookmark_selected', { idx: i }), 280)}
			<div class="vsep"></div>
			<div class="pane-form">
				<div class="dialog-form">
					<Field label="Название:">
						<input class="input" value={bookmark.name} oninput={(e) => setBookmark({ name: e.currentTarget.value })} />
					</Field>
				</div>
				<div class="section-label">Сортировать списки</div>
				<div class="radio-col">
					{#each ['по алфавиту', 'по частоте'] as label, i (label)}
						<label class="check-row"><input type="radio" name="bm-sort" checked={bookmark.sortMode === i} onchange={() => setBookmark({ sortMode: i })} />{label}</label>
					{/each}
				</div>
				<div class="inline">
					<button class="btn small" onclick={() => void send('on_settings_bookmark_filter_settings')}>Настройка фильтра...</button>
				</div>
				<label class="check-row"><input type="checkbox" checked={bookmark.applyFilter} onchange={(e) => setBookmark({ applyFilter: e.currentTarget.checked })} />применить фильтр</label>
				<label class="check-row"><input type="checkbox" checked={!bookmark.visible} onchange={(e) => setBookmark({ visible: !e.currentTarget.checked })} />не показывать</label>
				<div class="section-label">Колонки:</div>
				<div class="list-pane cols-pane">
					{#each appState.settingsBookmarkCols ?? [] as c, i (c)}
						<label class="check-row">
							<input type="checkbox" checked={!!appState.settingsBookmarkColChecked?.[i]} onchange={(e) => void send('on_settings_bookmark_col_toggled', { i, c: e.currentTarget.checked })} />
							{c}
						</label>
					{/each}
				</div>
			</div>
			{@render editActions(
				appState.settingsBookmarkAdding,
				() => void send('on_settings_bookmark_add'),
				() => void send('on_settings_bookmark_delete'),
				() => void send('on_settings_bookmark_save'),
				() => void send('on_settings_bookmark_cancel'),
			)}
		{:else if appState.settingsTab === 1}
			{@render refList(appState.settingsSections, appState.settingsSectionSelect, (i) => void send('on_settings_section_selected', { idx: i }), 280)}
			<div class="vsep"></div>
			<div class="pane-form">
				<div class="dialog-form">
					<Field label="Название:">
						<input class="input" value={section.name} oninput={(e) => setSection({ name: e.currentTarget.value })} />
					</Field>
				</div>
				<div class="inline">
					<button class="btn small" onclick={() => void send('on_settings_section_filter_settings')}>Настройка фильтра...</button>
				</div>
				<p class="dialog-note">Раздел хранит набор условий фильтра: его можно применить к закладке или отчёту.</p>
			</div>
			{@render editActions(
				appState.settingsSectionAdding,
				() => void send('on_settings_section_add'),
				() => void send('on_settings_section_delete'),
				() => void send('on_settings_section_save'),
				() => void send('on_settings_section_cancel'),
			)}
		{:else if appState.settingsTab === 2}
			{@render refList(appState.settingsAccs, appState.settingsAccSelect, (i) => void send('on_settings_acc_selected', { idx: i }))}
			<div class="vsep"></div>
			<div class="pane-form scroll-y acc-pane">
				<div class="dialog-form">
					<Field label="Название:"><input class="input" value={acc.name} oninput={(e) => void setAcc({ name: e.currentTarget.value }, 'name')} /></Field>
					<Field label="Дата открытия:">
						<div class="inline">
							<input class="input w110" value={acc.openDate} oninput={(e) => void setAcc({ openDate: e.currentTarget.value }, 'open-date')} />
							<button class="btn small" type="button" title="Календарь" aria-label="Выбрать дату открытия" onclick={openOpenDate}>▾</button>
						</div>
					</Field>
					<Field label="Начальная сумма:"><input class="input w130" value={acc.openSum} oninput={(e) => void setAcc({ openSum: e.currentTarget.value }, 'open-sum')} /></Field>
					<Field label="Валюта:">
						<div class="inline">
							<select class="input w230" value={appState.settingsAccIdxCurrency} onchange={(e) => void pickAccCurrency(Number(e.currentTarget.value))}>
								{#each appState.currencies ?? [] as c, i (c.id)}<option value={i}>{c.text}</option>{/each}
							</select>
							<label class="check-row"><input type="checkbox" checked={acc.isCard} onchange={(e) => void setAcc({ isCard: e.currentTarget.checked }, 'is-card')} />карта</label>
						</div>
					</Field>
					<Field label="Относится к:">
						<select class="input w230" disabled={!acc.isCard} value={appState.settingsAccIdxOwner} onchange={(e) => void pickAccOwner(Number(e.currentTarget.value))}>
							{#each appState.accounts ?? [] as c, i (c.id)}<option value={i}>{c.text}</option>{/each}
						</select>
					</Field>

					<div class="acc-section">
						<button class="acc-toggle" type="button" aria-expanded={accReqOpen} onclick={() => (accReqOpen = !accReqOpen)}>
							<span class="acc-chev">{accReqOpen ? '▾' : '▸'}</span>
							<span>Реквизиты</span>
							{#if acc.isCard}<span class="acc-hint">для карты не используются</span>{/if}
						</button>
						{#if accReqOpen}
							<div class="dialog-form acc-section-body">
								<Field label="Номер счета:"><input class="input" disabled={acc.isCard} value={acc.number} oninput={(e) => void setAcc({ number: e.currentTarget.value }, 'number')} /></Field>
								<Field label="корр/с:"><input class="input" disabled={acc.isCard} value={acc.korr} oninput={(e) => void setAcc({ korr: e.currentTarget.value }, 'korr')} /></Field>
								<Field label="БИК:"><input class="input w140" disabled={acc.isCard} value={acc.bik} oninput={(e) => void setAcc({ bik: e.currentTarget.value }, 'bik')} /></Field>
								<Field label="Банк:"><input class="input" disabled={acc.isCard} value={acc.bank} oninput={(e) => void setAcc({ bank: e.currentTarget.value }, 'bank')} /></Field>
							</div>
						{/if}
					</div>

					<div class="acc-section">
						<div class="acc-section-head">
							<button class="acc-toggle" type="button" aria-expanded={accIntOpen} onclick={() => (accIntOpen = !accIntOpen)}>
								<span class="acc-chev">{accIntOpen ? '▾' : '▸'}</span>
								<span>Проценты</span>
							</button>
							<label class="check-row"><input type="checkbox" checked={acc.accrue} onchange={(e) => void setAcc({ accrue: e.currentTarget.checked }, 'accrue')} />начислять проценты</label>
						</div>
						{#if accIntOpen}
							<div class="dialog-form acc-section-body">
								<Field label="Процентная ставка:">
									<div class="inline">
										<input class="input w100" disabled={!acc.accrue} value={acc.rate} oninput={(e) => void setAcc({ rate: e.currentTarget.value }, 'rate')} />
										<select class="input w150" disabled={!acc.accrue} value={acc.ratePeriod} onchange={(e) => void setAcc({ ratePeriod: Number(e.currentTarget.value) }, 'rate-period')}>
											{#each RATE_PERIODS as p, i (p)}<option value={i}>{p}</option>{/each}
										</select>
									</div>
								</Field>
								<Field label="Период начисления:">
									<div class="inline">
										<input class="input w100" disabled={!acc.accrue} value={acc.accrueNum} oninput={(e) => void setAcc({ accrueNum: e.currentTarget.value }, 'accrue-num')} />
										<select class="input w150" disabled={!acc.accrue} value={acc.accruePeriod} onchange={(e) => void setAcc({ accruePeriod: Number(e.currentTarget.value) }, 'accrue-period')}>
											{#each ACCRUE_PERIODS as p, i (p)}<option value={i}>{p}</option>{/each}
										</select>
									</div>
								</Field>
								<Field label="Начислять с:">
									<div class="inline">
										<input class="input w110" disabled={!acc.accrue} value={acc.accrueFrom} oninput={(e) => void setAcc({ accrueFrom: e.currentTarget.value }, 'accrue-from')} />
										<button class="btn small" type="button" title="Календарь" aria-label="Выбрать дату начала начисления" disabled={!acc.accrue} onclick={openAccDate}>▾</button>
									</div>
								</Field>
							</div>
						{/if}
					</div>
				</div>
				<div class="acc-notes">
					<Field label="Примечание:"><input class="input" value={acc.notes} oninput={(e) => void setAcc({ notes: e.currentTarget.value }, 'notes')} /></Field>
				</div>
				{#if accDatePop}
					<CellDate value={acc.accrueFrom} x={accDatePop.x} y={accDatePop.y} onpick={pickAccDate} onclose={() => (accDatePop = null)} />
				{/if}
				{#if openDatePop}
					<CellDate value={acc.openDate} x={openDatePop.x} y={openDatePop.y} onpick={pickOpenDate} onclose={() => (openDatePop = null)} />
				{/if}
			</div>
			{@render editActions(
				appState.settingsAccAdding,
				() => void send('on_settings_acc_add'),
				() => void send('on_settings_acc_delete'),
				() => void send('on_settings_acc_save'),
				() => void send('on_settings_acc_cancel'),
			)}
		{:else if appState.settingsTab === 3}
			{@render refList(appState.settingsCats, appState.settingsCatSelect, (i) => void send('on_settings_cat_selected', { idx: i }))}
			<div class="vsep"></div>
			<div class="pane-form settings-tab-pane">
				<div class="dialog-form">
					<Field label="Название:"><input class="input" value={cat.name} oninput={(e) => void setCat({ name: e.currentTarget.value }, 'name')} /></Field>
					<label class="check-row">
						<input type="checkbox" checked={cat.sublevel} onchange={(e) => void setCat({ sublevel: e.currentTarget.checked, ...(e.currentTarget.checked ? {} : { belongsTo: '' }) }, 'sublevel')} />
						признак подуровня
					</label>
					<Field label="Относится к:">
						<select class="input w260" disabled={!cat.sublevel} value={nameIndex(appState.settingsCats, cat.belongsTo)} onchange={(e) => pickCatParent(Number(e.currentTarget.value))}>
							<option value={-1}>—</option>
							{#each appState.settingsCats ?? [] as c, i (c.id)}
								<option value={i} disabled={c.id === cat.id}>{c.text}</option>
							{/each}
						</select>
					</Field>
				</div>
				<div class="section-block">
					<div class="section-label">Направление</div>
					<div class="radio-row">
						{#each ['расходная', 'приходная', 'перевод со счета'] as label, i (label)}
							<label class="check-row"><input type="radio" name="cat-direction" checked={cat.direction === i} onchange={() => void send('on_settings_cat_direction_changed', { d: i })} />{label}</label>
						{/each}
					</div>
				</div>
				<div class="notes-bottom">
					<Field label="Примечание:"><input class="input" value={cat.notes} oninput={(e) => void setCat({ notes: e.currentTarget.value }, 'notes')} /></Field>
				</div>
			</div>
			{@render editActions(
				appState.settingsCatAdding,
				() => void send('on_settings_cat_add'),
				() => void send('on_settings_cat_delete'),
				() => void send('on_settings_cat_save'),
				() => void send('on_settings_cat_cancel'),
			)}
		{:else if appState.settingsTab === 5}
			{@render refList(appState.settingsDests, appState.settingsDestSelect, (i) => void send('on_settings_dest_selected', { idx: i }))}
			<div class="vsep"></div>
			<div class="pane-form settings-tab-pane">
				<div class="dialog-form">
					<Field label="Название:"><input class="input" value={dest.name} oninput={(e) => void setDest({ name: e.currentTarget.value }, 'name')} /></Field>
					<label class="check-row">
						<input type="checkbox" checked={dest.sublevel} onchange={(e) => void setDest({ sublevel: e.currentTarget.checked, ...(e.currentTarget.checked ? {} : { belongsTo: '' }) }, 'sublevel')} />
						признак подуровня
					</label>
					<Field label="Относится к:">
						<select class="input w260" disabled={!dest.sublevel} value={nameIndex(appState.settingsDests, dest.belongsTo)} onchange={(e) => pickDestParent(Number(e.currentTarget.value))}>
							<option value={-1}>—</option>
							{#each appState.settingsDests ?? [] as c, i (c.id)}
								<option value={i} disabled={c.id === dest.id}>{c.text}</option>
							{/each}
						</select>
					</Field>
				</div>
				<div class="notes-bottom">
					<Field label="Примечание:"><input class="input" value={dest.notes} oninput={(e) => void setDest({ notes: e.currentTarget.value }, 'notes')} /></Field>
				</div>
			</div>
			{@render editActions(
				appState.settingsDestAdding,
				() => void send('on_settings_dest_add'),
				() => void send('on_settings_dest_delete'),
				() => void send('on_settings_dest_save'),
				() => void send('on_settings_dest_cancel'),
			)}
		{:else if appState.settingsTab === 4}
			{@render refList(appState.settingsAddrs, appState.settingsAddrSelect, (i) => void send('on_settings_addr_selected', { idx: i }))}
			<div class="vsep"></div>
			<div class="pane-form scroll-y settings-tab-pane">
				<div class="dialog-form">
					<Field label="Название:"><input class="input" value={addr.name} oninput={(e) => void setAddr({ name: e.currentTarget.value }, 'name')} /></Field>
					<Field label="Полное название:"><input class="input" value={addr.fullName} oninput={(e) => void setAddr({ fullName: e.currentTarget.value }, 'full-name')} /></Field>
					<label class="check-row">
						<input type="checkbox" checked={addr.sublevel} onchange={(e) => void setAddr({ sublevel: e.currentTarget.checked, ...(e.currentTarget.checked ? {} : { belongsTo: '' }) }, 'sublevel')} />
						признак подуровня
					</label>
					<Field label="Относится к:">
						<select class="input w260" disabled={!addr.sublevel} value={nameIndex(appState.settingsAddrs, addr.belongsTo)} onchange={(e) => pickAddrParent(Number(e.currentTarget.value))}>
							<option value={-1}>—</option>
							{#each appState.settingsAddrs ?? [] as c, i (c.id)}
								<option value={i} disabled={c.id === addr.id}>{c.text}</option>
							{/each}
						</select>
					</Field>
				</div>
				<div class="acc-section">
					<button class="acc-toggle" type="button" aria-expanded={addrReqOpen} onclick={() => (addrReqOpen = !addrReqOpen)}>
						<span class="acc-chev">{addrReqOpen ? '▾' : '▸'}</span>
						<span>Реквизиты</span>
					</button>
					{#if addrReqOpen}
						<div class="req-grid acc-section-body">
							<Field label="Номер счета:"><input class="input" value={addr.number} oninput={(e) => void setAddr({ number: e.currentTarget.value }, 'number')} /></Field>
							<Field label="ИНН:"><input class="input" value={addr.inn} oninput={(e) => void setAddr({ inn: e.currentTarget.value }, 'inn')} /></Field>
							<Field label="Корр/с:"><input class="input" value={addr.korr} oninput={(e) => void setAddr({ korr: e.currentTarget.value }, 'korr')} /></Field>
							<Field label="БИК:"><input class="input" value={addr.bik} oninput={(e) => void setAddr({ bik: e.currentTarget.value }, 'bik')} /></Field>
							<Field label="Банк:"><input class="input" value={addr.bank} oninput={(e) => void setAddr({ bank: e.currentTarget.value }, 'bank')} /></Field>
							<Field label="ОКОНХ:"><input class="input" value={addr.okonh} oninput={(e) => void setAddr({ okonh: e.currentTarget.value }, 'okonh')} /></Field>
							<Field label="ОКПО:"><input class="input" value={addr.okpo} oninput={(e) => void setAddr({ okpo: e.currentTarget.value }, 'okpo')} /></Field>
							<Field label="Юр. адрес:"><input class="input" value={addr.legalAddress} oninput={(e) => void setAddr({ legalAddress: e.currentTarget.value }, 'legal-address')} /></Field>
							<Field label="Телефон:"><input class="input" value={addr.phone} oninput={(e) => void setAddr({ phone: e.currentTarget.value }, 'phone')} /></Field>
							<Field label="Факс:"><input class="input" value={addr.fax} oninput={(e) => void setAddr({ fax: e.currentTarget.value }, 'fax')} /></Field>
						</div>
					{/if}
				</div>
				<div class="notes-bottom">
					<Field label="Примечание:"><input class="input" value={addr.notes} oninput={(e) => void setAddr({ notes: e.currentTarget.value }, 'notes')} /></Field>
				</div>
			</div>
			{@render editActions(
				appState.settingsAddrAdding,
				() => void send('on_settings_addr_add'),
				() => void send('on_settings_addr_delete'),
				() => void send('on_settings_addr_save'),
				() => void send('on_settings_addr_cancel'),
			)}
		{:else if appState.settingsTab === 6}
			{@render refList(appState.settingsCurList, appState.settingsCurSelect, (i) => void send('on_settings_cur_selected', { idx: i }), 240)}
			<div class="vsep"></div>
			<div class="pane-form scroll-y settings-tab-pane">
				<div class="dialog-form">
					<Field label="Название:"><input class="input" value={cur.name} oninput={(e) => void setCur({ name: e.currentTarget.value }, 'name')} /></Field>
					<Field label="Обозначение:">
						<div class="inline">
							<input class="input w160" value={cur.symbol} oninput={(e) => void setCur({ symbol: e.currentTarget.value }, 'symbol')} />
							<span>ISO</span>
							<input class="input w100" value={cur.iso} oninput={(e) => void setCur({ iso: e.currentTarget.value }, 'iso')} />
							<span>знаков</span>
							<input class="input w90" value={cur.digits} oninput={(e) => void setCur({ digits: e.currentTarget.value }, 'digits')} />
						</div>
					</Field>
				</div>
				<div class="check-col">
					<label class="check-row"><input type="checkbox" checked={cur.disabled} onchange={(e) => void setCur({ disabled: e.currentTarget.checked }, 'disabled')} />не использовать</label>
					<label class="check-row"><input type="checkbox" checked={cur.isNational} onchange={(e) => void setCur({ isNational: e.currentTarget.checked }, 'is-national')} />национальная валюта</label>
					<label class="check-row"><input type="checkbox" checked={cur.denominate} onchange={(e) => void setCur({ denominate: e.currentTarget.checked }, 'denominate')} />деноминировать</label>
				</div>

				<div class="inline">
					<label class="check-row"><input type="checkbox" checked={appState.settingsRates} onchange={(e) => void send('on_settings_rates_toggled', { v: e.currentTarget.checked })} />курс валюты</label>
					<button class="btn small" onclick={() => void send('on_settings_cur_rate_add')}>Добавить</button>
					<button class="btn small" onclick={() => void send('on_settings_cur_rate_delete')}>Удалить</button>
				</div>

				<table class="mini-table">
					<thead><tr><th>Дата</th><th>Номинал</th><th>Рубли</th></tr></thead>
					<tbody>
						{#each appState.settingsCurRates ?? [] as r, i (`${r.id}#${i}`)}
							<tr>
								<td><input class="cell-input" value={r.date} onfocus={() => void send('on_settings_cur_rate_selected', { idx: i })} oninput={(e) => void send('on_settings_cur_rate_cell_changed', { row: i, col: 0, val: e.currentTarget.value })} /></td>
								<td><input class="cell-input" value={r.nominal} oninput={(e) => void send('on_settings_cur_rate_cell_changed', { row: i, col: 1, val: e.currentTarget.value })} /></td>
								<td><input class="cell-input" value={r.rub} oninput={(e) => void send('on_settings_cur_rate_cell_changed', { row: i, col: 2, val: e.currentTarget.value })} /></td>
							</tr>
						{/each}
					</tbody>
				</table>
				<div class="muted tiny">{appState.settingsCurStatus}</div>
				<div class="notes-bottom">
					<Field label="Примечание:"><input class="input" value={cur.notes} oninput={(e) => void setCur({ notes: e.currentTarget.value }, 'notes')} /></Field>
				</div>
			</div>
			<div class="edit-actions">
				<button class="btn block" disabled={appState.settingsCurRateLoading} onclick={() => void send('on_settings_cur_rate_load')}>Загрузить</button>
				<button class="btn block" disabled={appState.settingsCurAdding} onclick={() => void send('on_settings_cur_add')}>Добавить...</button>
				<button class="btn block" disabled={appState.settingsCurAdding} onclick={() => void send('on_settings_cur_delete')}>Удалить...</button>
				{#if appState.settingsCurAdding}
					<button class="btn primary block" onclick={() => void send('on_settings_cur_save')}>Сохранить</button>
					<button class="btn block" onclick={() => void send('on_settings_cur_cancel')}>Не сохранять</button>
				{/if}
			</div>
		{:else if appState.settingsTab === 7}
			{@render refList(appState.settingsFlags, appState.settingsFlagSelect, (i) => void send('on_settings_flag_selected', { idx: i }))}
			<div class="vsep"></div>
			<div class="pane-form">
				<div class="dialog-form">
					<Field label="Название:"><input class="input" value={flag.name} oninput={(e) => setFlag({ name: e.currentTarget.value })} /></Field>
					<Field label="Значок:">
						<div class="inline">
							<select class="input w200" value={flag.icon} onchange={(e) => setFlag({ icon: Number(e.currentTarget.value) })}>
								{#each FLAG_ICONS as label, i (label)}<option value={i}>{label}</option>{/each}
							</select>
							<FlagGlyph icon={flag.icon} color={flag.color} size={18} />
						</div>
					</Field>
					<Field label="Цвет:">
						<div class="inline color-grid">
							{#each FLAG_COLORS as c, i (c)}
								<button class="color-swatch" class:active={flag.color === i + 1} style="background:{c}" title={c} onclick={() => setFlag({ color: i + 1 })}></button>
							{/each}
							<button class="btn tiny" onclick={() => setFlag({ color: 0 })}>без цвета</button>
						</div>
					</Field>
					<Field label="Примечание:"><input class="input" value={flag.notes} oninput={(e) => setFlag({ notes: e.currentTarget.value })} /></Field>
				</div>
			</div>
			{@render editActions(
				appState.settingsFlagAdding,
				() => void send('on_settings_flag_add'),
				() => void send('on_settings_flag_delete'),
				() => void send('on_settings_flag_save'),
				() => void send('on_settings_flag_cancel'),
			)}
		{/if}
	</div>

	{#snippet footer()}
		<div class="modal-footer">
			<button class="btn" onclick={() => void send('on_settings_cancel')}>Отменить</button>
			<button class="btn" onclick={() => void send('on_settings_help')}>Справка</button>
			<button class="btn primary" onclick={() => void send('on_settings_close')}>Да</button>
		</div>
	{/snippet}
</DialogShell>
