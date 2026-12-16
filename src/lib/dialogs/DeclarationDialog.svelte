<script lang="ts">
	import { appState, send, patchOne } from '$lib/state/store.svelte';
	import DialogShell from '$lib/components/DialogShell.svelte';
	import Field from '$lib/components/Field.svelte';
	import type { DeclarationDraft } from '$lib/generated/types';

	const d = $derived(appState.declarationDraft as DeclarationDraft);

	function setD(p: Partial<DeclarationDraft>) {
		void patchOne('declarationDraft', { ...d, ...p });
	}
</script>

{#snippet row(label: string, key: keyof DeclarationDraft, width = 0)}
	<Field {label}>
		<input
			class="input"
			class:w140={width === 140}
			class:w120={width === 120}
			class:w80={width === 80}
			value={String(d[key] ?? '')}
			oninput={(e) => setD({ [key]: e.currentTarget.value } as Partial<DeclarationDraft>)}
		/>
	</Field>
{/snippet}

<DialogShell title="Декларация 3-НДФЛ" width={800}>
	<p class="dialog-note">
		Форма по приказу ФНС России от 20.10.2025 № ЕД-7-11/913@. Генерирует печатную форму
		(титульный лист, Раздел 1, Раздел 2, Приложение 1).
	</p>
	<div class="dialog-form dialog-body-scroll">
		{@render row('Налоговый период (год):', 'period', 120)}
		{@render row('Код налогового органа (ИФНС):', 'taxCode')}
		{@render row('Код по ОКТМО:', 'oktmo')}
		{@render row('КБК (строка 020 Раздела 1):', 'kbk')}
		{@render row('Код категории налогоплательщика:', 'category')}
		{@render row('Статус (1 — резидент, 2 — нерезидент):', 'status', 80)}

		<div class="section-label">Налогоплательщик</div>
		{@render row('Фамилия:', 'lastname')}
		{@render row('Имя:', 'firstname')}
		{@render row('Отчество:', 'middlename')}
		{@render row('ИНН:', 'inn')}
		{@render row('Дата рождения (ДД.ММ.ГГГГ):', 'birthDate', 140)}
		{@render row('Код документа (21 — паспорт):', 'docCode', 80)}
		{@render row('Серия документа:', 'docSeries')}
		{@render row('Номер документа:', 'docNumber')}
		{@render row('Дата выдачи (ДД.ММ.ГГГГ):', 'docDate', 140)}
		{@render row('Код страны (ОКСМ):', 'country', 80)}
		{@render row('Номер контактного телефона:', 'phone')}

		<div class="section-label">Источники дохода (Приложение 1)</div>
		<textarea
			class="input textarea"
			rows="5"
			value={appState.declarationSourcesText}
			oninput={(e) => void patchOne('declarationSourcesText', e.currentTarget.value)}
		></textarea>
		<p class="dialog-note">
			Формат строки: Наименование;ИНН источника;Код дохода;Сумма;Удержано;КПП. Коды: 2000 — оплата труда,
			1010 — дивиденды, 2400 — аренда, 4800 — иные. КПП (9 цифр) нужен, когда источник — организация.
		</p>
		<div class="inline">
			<button class="btn small" onclick={() => void send('on_declaration_fill_income')}>
				Заполнить сумму дохода из операций за год
			</button>
		</div>

		<div class="section-label">Расчёт налога (Раздел 2)</div>
		{@render row('Сумма дохода за год (стр. 010):', 'incomeSum')}
		{@render row('Доходы, не подлежащие налогообложению (стр. 020):', 'nonTaxable')}
		{@render row('Налоговые вычеты (стр. 040):', 'deduction')}
		<p class="dialog-note">
			Суммы по строкам 080 Приложения 1 берутся из последнего поля строки источника. Налог считается по
			прогрессивной шкале 13/15/18/20/22 %, удержанное вычитается: разница показывает налог к доплате
			или к возврату.
		</p>
		<label class="check-row">
			<input type="checkbox" checked={d.taxRefund} onchange={(e) => setD({ taxRefund: e.currentTarget.checked })} />
			Заявляю возврат из бюджета (приложение к Разделу 1)
		</label>
		{@render row('БИК банка (стр. 020 заявления):', 'returnBik')}
		{@render row('Счёт для возврата (стр. 030 заявления):', 'returnAccount')}
	</div>

	{#snippet footer()}
		<div class="modal-footer">
			<button class="btn" onclick={() => void send('on_declaration_cancel')}>Отмена</button>
			<button class="btn" onclick={() => void send('on_declaration_save_xml')}>Сохранить XML (формат 5.20)</button>
			<button class="btn primary" onclick={() => void send('on_declaration_save')}>Сформировать печатную форму</button>
		</div>
	{/snippet}
</DialogShell>
