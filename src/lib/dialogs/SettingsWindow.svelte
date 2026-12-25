<script lang="ts">
	import { appState, send, patch, patchOne } from '$lib/state/store.svelte';
	import DialogShell from '$lib/components/DialogShell.svelte';
	import Field from '$lib/components/Field.svelte';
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
	function setAcc(p: Partial<AccSettingsDraft>) {
		void patchOne('settingsAccDraft', { ...acc, ...p });
	}
	function setCat(p: Partial<CatSettingsDraft>) {
		void patchOne('settingsCatDraft', { ...cat, ...p });
	}
	function setDest(p: Partial<DestSettingsDraft>) {
		void patchOne('settingsDestDraft', { ...dest, ...p });
	}
	function setAddr(p: Partial<typeof addr>) {
		void patchOne('settingsAddrDraft', { ...addr, ...p });
	}
	function setCur(p: Partial<CurrencyDraft>) {
		void patchOne('settingsCurDraft', { ...cur, ...p });
	}
	function setFlag(p: Partial<FlagSettingsDraft>) {
		void patchOne('settingsFlagDraft', { ...flag, ...p });
	}

	function pickAccCurrency(i: number) {
		const id = appState.currencies[i]?.id ?? 0;
		void patch({ settingsAccIdxCurrency: i, settingsAccDraft: { ...acc, currencyId: id } });
	}
	function pickAccOwner(i: number) {
		const id = appState.accounts[i]?.id ?? 0;
		void patch({
			settingsAccIdxOwner: i,
			settingsAccDraft: { ...acc, belongsTo: appState.accounts[i]?.text ?? '' },
		});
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
			<div class="pane-form scroll-y">
				<div class="dialog-form">
					<Field label="Название:"><input class="input" value={acc.name} oninput={(e) => setAcc({ name: e.currentTarget.value })} /></Field>
					<Field label="Дата открытия:"><input class="input w110" value={acc.openDate} oninput={(e) => setAcc({ openDate: e.currentTarget.value })} /></Field>
					<Field label="Начальная сумма:"><input class="input w130" value={acc.openSum} oninput={(e) => setAcc({ openSum: e.currentTarget.value })} /></Field>
					<Field label="Валюта:">
						<div class="inline">
							<select class="input w230" value={appState.settingsAccIdxCurrency} onchange={(e) => pickAccCurrency(Number(e.currentTarget.value))}>
								{#each appState.currencies ?? [] as c, i (c.id)}<option value={i}>{c.text}</option>{/each}
							</select>
							<label class="check-row"><input type="checkbox" checked={acc.isCard} onchange={(e) => setAcc({ isCard: e.currentTarget.checked })} />карта</label>
						</div>
					</Field>
					<Field label="Относится к:">
						<select class="input w230" value={appState.settingsAccIdxOwner} onchange={(e) => pickAccOwner(Number(e.currentTarget.value))}>
							{#each appState.accounts ?? [] as c, i (c.id)}<option value={i}>{c.text}</option>{/each}
						</select>
					</Field>
					<Field label="Примечание:"><input class="input" value={acc.notes} oninput={(e) => setAcc({ notes: e.currentTarget.value })} /></Field>
					<Field label="Номер счета:"><input class="input" value={acc.number} oninput={(e) => setAcc({ number: e.currentTarget.value })} /></Field>
					<Field label="корр/с:"><input class="input" value={acc.korr} oninput={(e) => setAcc({ korr: e.currentTarget.value })} /></Field>
					<Field label="БИК:"><input class="input w140" value={acc.bik} oninput={(e) => setAcc({ bik: e.currentTarget.value })} /></Field>
					<Field label="Банк:"><input class="input" value={acc.bank} oninput={(e) => setAcc({ bank: e.currentTarget.value })} /></Field>
					<Field label=" ">
						<label class="check-row"><input type="checkbox" checked={acc.accrue} onchange={(e) => setAcc({ accrue: e.currentTarget.checked })} />начислять проценты</label>
					</Field>
					<Field label="Процентная ставка:">
						<div class="inline">
							<input class="input w100" value={acc.rate} oninput={(e) => setAcc({ rate: e.currentTarget.value })} />
							<select class="input w150" value={acc.ratePeriod} onchange={(e) => setAcc({ ratePeriod: Number(e.currentTarget.value) })}>
								{#each RATE_PERIODS as p, i (p)}<option value={i}>{p}</option>{/each}
							</select>
						</div>
					</Field>
					<Field label="Период начисления:">
						<div class="inline">
							<input class="input w100" value={acc.accrueNum} oninput={(e) => setAcc({ accrueNum: e.currentTarget.value })} />
							<select class="input w150" value={acc.accruePeriod} onchange={(e) => setAcc({ accruePeriod: Number(e.currentTarget.value) })}>
								{#each ACCRUE_PERIODS as p, i (p)}<option value={i}>{p}</option>{/each}
							</select>
						</div>
					</Field>
				</div>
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
			<div class="pane-form">
				<div class="dialog-form">
					<Field label="Название:"><input class="input" value={cat.name} oninput={(e) => setCat({ name: e.currentTarget.value })} /></Field>
					<Field label="Принадлежность:"><input class="input" value={cat.belongsTo} oninput={(e) => setCat({ belongsTo: e.currentTarget.value })} /></Field>
					<Field label="Примечание:"><input class="input" value={cat.notes} oninput={(e) => setCat({ notes: e.currentTarget.value })} /></Field>
				</div>
				<label class="check-row"><input type="checkbox" checked={cat.sublevel} onchange={(e) => setCat({ sublevel: e.currentTarget.checked })} />признак подотчетных средств</label>
				<div class="section-label">Направление</div>
				<div class="radio-col">
					{#each ['расходная', 'приходная', 'перевод со счета'] as label, i (label)}
						<label class="check-row"><input type="radio" name="cat-direction" checked={cat.direction === i} onchange={() => void send('on_settings_cat_direction_changed', { d: i })} />{label}</label>
					{/each}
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
			<div class="pane-form">
				<div class="dialog-form">
					<Field label="Название:"><input class="input" value={dest.name} oninput={(e) => setDest({ name: e.currentTarget.value })} /></Field>
					<Field label="Принадлежность:"><input class="input" value={dest.belongsTo} oninput={(e) => setDest({ belongsTo: e.currentTarget.value })} /></Field>
					<Field label="Примечание:"><input class="input" value={dest.notes} oninput={(e) => setDest({ notes: e.currentTarget.value })} /></Field>
				</div>
				<label class="check-row"><input type="checkbox" checked={dest.sublevel} onchange={(e) => setDest({ sublevel: e.currentTarget.checked })} />признак подразделения</label>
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
			<div class="pane-form scroll-y">
				<div class="dialog-form">
					<Field label="Название:"><input class="input" value={addr.name} oninput={(e) => setAddr({ name: e.currentTarget.value })} /></Field>
					<Field label="Принадлежность:"><input class="input" value={addr.belongsTo} oninput={(e) => setAddr({ belongsTo: e.currentTarget.value })} /></Field>
					<Field label="Примечание:"><input class="input" value={addr.notes} oninput={(e) => setAddr({ notes: e.currentTarget.value })} /></Field>
					<Field label="Полное название:"><input class="input" value={addr.fullName} oninput={(e) => setAddr({ fullName: e.currentTarget.value })} /></Field>
					<Field label="Номер счета:"><input class="input" value={addr.number} oninput={(e) => setAddr({ number: e.currentTarget.value })} /></Field>
					<Field label="ИНН:"><input class="input w140" value={addr.inn} oninput={(e) => setAddr({ inn: e.currentTarget.value })} /></Field>
					<Field label="Корр/с:"><input class="input" value={addr.korr} oninput={(e) => setAddr({ korr: e.currentTarget.value })} /></Field>
					<Field label="БИК:"><input class="input w140" value={addr.bik} oninput={(e) => setAddr({ bik: e.currentTarget.value })} /></Field>
					<Field label="Банк:"><input class="input" value={addr.bank} oninput={(e) => setAddr({ bank: e.currentTarget.value })} /></Field>
					<Field label="ОКОНХ:"><input class="input" value={addr.okonh} oninput={(e) => setAddr({ okonh: e.currentTarget.value })} /></Field>
					<Field label="ОКПО:"><input class="input w140" value={addr.okpo} oninput={(e) => setAddr({ okpo: e.currentTarget.value })} /></Field>
					<Field label="Юр. адрес:"><input class="input" value={addr.legalAddress} oninput={(e) => setAddr({ legalAddress: e.currentTarget.value })} /></Field>
					<Field label="Телефон:"><input class="input" value={addr.phone} oninput={(e) => setAddr({ phone: e.currentTarget.value })} /></Field>
					<Field label="Факс:"><input class="input w140" value={addr.fax} oninput={(e) => setAddr({ fax: e.currentTarget.value })} /></Field>
				</div>
				<label class="check-row"><input type="checkbox" checked={addr.sublevel} onchange={(e) => setAddr({ sublevel: e.currentTarget.checked })} />признак подразделения</label>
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
			<div class="pane-form scroll-y">
				<div class="dialog-form">
					<Field label="Название:"><input class="input" value={cur.name} oninput={(e) => setCur({ name: e.currentTarget.value })} /></Field>
					<Field label="Обозначение:">
						<div class="inline">
							<input class="input w160" value={cur.symbol} oninput={(e) => setCur({ symbol: e.currentTarget.value })} />
							<span>ISO</span>
							<input class="input w100" value={cur.iso} oninput={(e) => setCur({ iso: e.currentTarget.value })} />
							<span>знаков</span>
							<input class="input w90" value={cur.digits} oninput={(e) => setCur({ digits: e.currentTarget.value })} />
						</div>
					</Field>
					<Field label="Примечание:"><input class="input" value={cur.notes} oninput={(e) => setCur({ notes: e.currentTarget.value })} /></Field>
				</div>
				<div class="check-col">
					<label class="check-row"><input type="checkbox" checked={cur.disabled} onchange={(e) => setCur({ disabled: e.currentTarget.checked })} />не использовать</label>
					<label class="check-row"><input type="checkbox" checked={cur.isNational} onchange={(e) => setCur({ isNational: e.currentTarget.checked })} />национальная валюта</label>
					<label class="check-row"><input type="checkbox" checked={cur.denominate} onchange={(e) => setCur({ denominate: e.currentTarget.checked })} />деноминировать</label>
				</div>

				<div class="inline">
					<label class="check-row"><input type="checkbox" checked={appState.settingsRates} onchange={(e) => void send('on_settings_rates_toggled', { v: e.currentTarget.checked })} />курс валюты</label>
					<button class="btn small" onclick={() => void send('on_settings_cur_rate_add')}>Добавить</button>
					<button class="btn small" onclick={() => void send('on_settings_cur_rate_delete')}>Удалить</button>
					<button class="btn small" onclick={() => void send('on_settings_cur_rate_load')}>Загрузить</button>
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

				<div class="inline">
					<button class="btn small" disabled={appState.settingsCurAdding} onclick={() => void send('on_settings_cur_add')}>Добавить...</button>
					<button class="btn small" disabled={appState.settingsCurAdding} onclick={() => void send('on_settings_cur_delete')}>Удалить...</button>
					{#if appState.settingsCurAdding}
						<button class="btn small primary" onclick={() => void send('on_settings_cur_save')}>Сохранить</button>
						<button class="btn small" onclick={() => void send('on_settings_cur_cancel')}>Не сохранять</button>
					{/if}
				</div>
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
