<script lang="ts">
	import { appState, send, patchOne } from '$lib/state/store.svelte';
	import DialogShell from '$lib/components/DialogShell.svelte';
	import type { AppState } from '$lib/generated/types';

	const TABS = ['Главные', 'Пароль', 'Сообщения'];
</script>

{#snippet check(key: keyof AppState, label: string)}
	<label class="check-row">
		<input
			type="checkbox"
			checked={!!appState[key]}
			onchange={(e) => patchOne(key, e.currentTarget.checked as never)}
		/>
		{label}
	</label>
{/snippet}

<DialogShell title="Настройка параметров" width={760}>
	<div class="tabs-strip">
		{#each TABS as label, i (label)}
			<button class="tabs-tab" class:active={appState.generalSettingsTab === i} onclick={() => void send('on_general_settings_tab_selected', { idx: i })}>
				{label}
			</button>
		{/each}
	</div>

	{#if appState.generalSettingsTab === 0}
		<div class="settings-col">
			<div class="section-label">Оформление списков</div>
			{@render check('genStriped', 'полосатые строки')}
			<div class="inline">
				<span>Цвет полосы A:</span>
				<input class="input w80" type="number" value={appState.genColorA} oninput={(e) => patchOne('genColorA', Number(e.currentTarget.value) || 0)} />
				<span>B:</span>
				<input class="input w80" type="number" value={appState.genColorB} oninput={(e) => patchOne('genColorB', Number(e.currentTarget.value) || 0)} />
			</div>
			<div class="section-label">Таблица операций</div>
			<label class="form-row">
				<span class="form-label">Сортировка операций:</span>
				<span class="form-control">
					<select class="input w220" value={appState.genSortAsc ? 1 : 0} onchange={(e) => patchOne('genSortAsc', Number(e.currentTarget.value) === 1)}>
						<option value={0}>По убыванию (новые сверху)</option>
						<option value={1}>По возрастанию (новые снизу)</option>
					</select>
				</span>
			</label>
			{@render check('genSortWithinDay', 'сортировать внутри дня')}
			{@render check('genThousandSep', 'разделять тысячи')}
			{@render check('genUseDebts', 'учитывать долги и ссуды')}
			<div class="section-label">Данные</div>
			{@render check('genBackupData', 'резервная копия при запуске')}
			{@render check('genAutosaveData', 'автосохранение')}
			<div class="inline">
				<button class="btn small" onclick={() => void send('on_settings_bookmark_filter_settings')}>Настройка фильтра...</button>
			</div>
		</div>
	{:else if appState.generalSettingsTab === 1}
		<div class="settings-col">
			{@render check('genPwdEnabled', 'защита базы паролем')}
			<label class="form-row"><span class="form-label">Текущий пароль:</span><span class="form-control"><input class="input" type="password" disabled value={appState.genPwdOld} /></span></label>
			<label class="form-row"><span class="form-label">Новый пароль:</span><span class="form-control"><input class="input" type="password" disabled value={appState.genPwdNew} /></span></label>
			<label class="form-row"><span class="form-label">Повтор:</span><span class="form-control"><input class="input" type="password" disabled value={appState.genPwdConfirm} /></span></label>
			<p class="dialog-note">
				Шифрование базы паролем не реализовано: защита данных возлагается на внешний контур
				(шифрованный том или контейнер).
			</p>
		</div>
	{:else}
		<div class="settings-col">
			<div class="section-label">Подтверждения</div>
			{@render check('genConfirmDelOp', 'подтверждать удаление операции')}
			{@render check('genConfirmDelList', 'подтверждать удаление элемента списка')}
			{@render check('genConfirmAddBookmark', 'подтверждать добавление закладки')}
			{@render check('genConfirmExit', 'подтверждать выход')}
			{@render check('genConfirmSaveExit', 'подтверждать выход с сохранением')}
			<div class="section-label">Сообщения</div>
			{@render check('genMsgPeriodic', 'о периодических операциях')}
			{@render check('genMsgAccrual', 'о начислении процентов')}
			{@render check('genMsgDebtDue', 'о сроках возврата долгов')}
			{@render check('genMsgMarkAccrual', 'отмечать начисления меткой')}
			<label class="form-row">
				<span class="form-label">Метка:</span>
				<span class="form-control">
					<select class="input w220" value={appState.genMsgMarkIdx} onchange={(e) => patchOne('genMsgMarkIdx', Number(e.currentTarget.value))}>
						<option value={-1}>—</option>
						{#each appState.flags ?? [] as f, i (f.id)}<option value={i}>{f.text}</option>{/each}
					</select>
				</span>
			</label>
		</div>
	{/if}

	{#snippet footer()}
		<div class="modal-footer">
			<button class="btn" onclick={() => void send('on_general_settings_cancel')}>Отменить</button>
			<button class="btn" onclick={() => void send('on_settings_help')}>Справка</button>
			<button class="btn primary" onclick={() => void send('on_general_settings_accept')}>Да</button>
		</div>
	{/snippet}
</DialogShell>
