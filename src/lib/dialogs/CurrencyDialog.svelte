<script lang="ts">
	import { appState, send, patchOne } from '$lib/state/store.svelte';
	import DialogShell from '$lib/components/DialogShell.svelte';
	import Field from '$lib/components/Field.svelte';
	import type { RateDraft } from '$lib/generated/types';

	const r = $derived(appState.rateDraft as RateDraft);

	function setRate(p: Partial<RateDraft>) {
		void patchOne('rateDraft', { ...r, ...p });
	}
</script>

<DialogShell title="Валюты и курсы" width={820}>
	<div class="split-pane">
		<div class="list-pane list-pane-narrow">
			{#each appState.currencies ?? [] as c, i (c.id)}
				<button class="list-pane-row" data-selected={i === appState.curSelected} onclick={() => void send('on_cur_select', { idx: i })}>
					{c.text}
				</button>
			{/each}
		</div>
		<div class="pane-form">
			<div class="dialog-form">
				<Field label="Название:">
					<input class="input" value={appState.curName} oninput={(e) => void patchOne('curName', e.currentTarget.value)} />
				</Field>
				<Field label="ISO:">
					<input class="input w100" value={appState.curIso} oninput={(e) => void patchOne('curIso', Number(e.currentTarget.value) || 0)} />
				</Field>
				<Field label="Знаков после запятой:">
					<input class="input w100" value={appState.curDigits} oninput={(e) => void patchOne('curDigits', Number(e.currentTarget.value) || 0)} />
				</Field>
				<Field label=" ">
					<label class="check-row">
						<input type="checkbox" checked={appState.curNational} onchange={(e) => void patchOne('curNational', e.currentTarget.checked)} />
						Национальная валюта
					</label>
				</Field>
			</div>

			<div class="inline">
				<button class="btn small" onclick={() => void send('on_cur_action', { a: 'add' })}>Добавить</button>
				<button class="btn small" onclick={() => void send('on_cur_action', { a: 'save' })}>Сохранить</button>
				<button class="btn small" onclick={() => void send('on_cur_action', { a: 'delete' })}>Удалить</button>
			</div>

			<div class="section-label">Курсы для выбранной валюты:</div>
			<div class="list-pane rates-pane">
				{#each appState.rates ?? [] as item, i (`${item.id}#${i}`)}
					<button class="list-pane-row rate-row" onclick={() => void send('on_rate_action', { a: 'select' })}>
						<span class="rate-date">{item.date}</span>
						<span class="muted">1 {item.foreign}</span>
						<span class="rate-value">= {item.national}</span>
					</button>
				{/each}
			</div>

			<div class="dialog-form">
				<Field label="Дата:">
					<input class="input w120" value={r.date} oninput={(e) => setRate({ date: e.currentTarget.value })} />
				</Field>
				<Field label="Нац. за:">
					<input class="input w120" value={r.national} oninput={(e) => setRate({ national: e.currentTarget.value })} />
				</Field>
				<Field label="инвал.:">
					<input class="input w120" value={r.foreign} oninput={(e) => setRate({ foreign: e.currentTarget.value })} />
				</Field>
			</div>
			<div class="inline">
				<button class="btn small" onclick={() => void send('on_rate_action', { a: 'add' })}>Добавить курс</button>
				<button class="btn small" onclick={() => void send('on_rate_action', { a: 'save' })}>Сохранить</button>
				<button class="btn small" onclick={() => void send('on_rate_action', { a: 'delete' })}>Удалить</button>
			</div>
		</div>
	</div>

	{#snippet footer()}
		<div class="modal-footer">
			<button class="btn" onclick={() => void send('on_cur_close')}>Закрыть</button>
		</div>
	{/snippet}
</DialogShell>
