<script lang="ts">
	// Выбор даты для ячейки таблицы операций: календарь плюс ручной ввод ДД.ММ.ГГГГ.
	// Позиционируется по координатам клика, как остальные попапы таблицы.
	import { CalendarDate, type DateValue } from '@internationalized/date';
	import { Calendar } from '$lib/components/ui/calendar/index.js';
	import { DATE_RE, formatDate, parseDate } from '$lib/format';

	let {
		value,
		x,
		y,
		onpick,
		onclose,
	}: {
		value: string;
		x: number;
		y: number;
		onpick: (v: string) => void;
		onclose: () => void;
	} = $props();

	let text = $state('');
	let pick = $state<DateValue | undefined>(undefined);

	// Начальное значение задаётся один раз при открытии попапа.
	$effect(() => {
		const d = parseDate(value);
		text = d ? formatDate(d) : '';
		pick = d ? new CalendarDate(d.getFullYear(), d.getMonth() + 1, d.getDate()) : undefined;
	});

	function focusOnMount(node: HTMLInputElement) {
		node.focus();
		node.select();
	}

	function pickDay(v: DateValue | DateValue[] | undefined) {
		const day = Array.isArray(v) ? v[0] : v;
		if (!day) return;
		pick = day;
		onpick(formatDate(new Date(day.year, day.month - 1, day.day)));
	}

	function commitText() {
		if (DATE_RE.test(text)) onpick(text);
	}

	function today() {
		onpick(formatDate(new Date()));
	}
</script>

<div
	class="popover date-popup"
	role="dialog"
	aria-label="Дата операции"
	tabindex="-1"
	style="left:{x}px; top:{y}px"
	onclick={(e) => e.stopPropagation()}
	onkeydown={(e) => {
		if (e.key === 'Escape') onclose();
	}}
>
	<input
		class="cell-input date-popup-input"
		use:focusOnMount
		bind:value={text}
		placeholder="ДД.ММ.ГГГГ"
		aria-label="Дата в формате ДД.ММ.ГГГГ"
		onchange={commitText}
		onkeydown={(e) => {
			if (e.key === 'Enter') {
				e.preventDefault();
				commitText();
			}
		}}
	/>
	<Calendar
		type="single"
		value={pick as never}
		locale="ru-RU"
		weekdayFormat="short"
		class="date-popup-calendar"
		aria-label="Дата операции"
		onValueChange={pickDay}
	/>
	<div class="date-popup-actions">
		<button class="btn small" onclick={today}>Сегодня</button>
		<button class="btn small text" onclick={onclose}>Закрыть</button>
	</div>
</div>
