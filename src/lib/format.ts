// Форматирование сумм и дат в «настольном» стиле Декарта.
export const DATE_RE = /^(\d{2})\.(\d{2})\.(\d{4})$/;

/** 1234.5 → «1 234,50». */
export function money(value: number): string {
	if (!Number.isFinite(value)) return '';
	const fixed = Math.abs(value).toFixed(2);
	const [int, frac] = fixed.split('.');
	const grouped = int.replace(/\B(?=(\d{3})+(?!\d))/g, ' ');
	return (value < 0 ? '−' : '') + grouped + ',' + frac;
}

/** Разбор суммы из формата «1 234,50» (для калькулятора и правок). */
export function parseMoney(text: string): number {
	const cleaned = (text ?? '')
		.replace(/\s/g, '')
		.replace(/−/g, '-')
		.replace(/,/g, '.')
		.replace(/[^\d.\-+*/()%]/g, '');
	if (!cleaned) return 0;
	try {
		return Number(evalExpr(cleaned));
	} catch {
		return Number.parseFloat(cleaned) || 0;
	}
}

/** Безопасное вычисление простого арифметического выражения. */
export function evalExpr(expr: string): number {
	const src = expr.replace(/,/g, '.');
	let i = 0;

	const skip = () => {
		while (i < src.length && /\s/.test(src[i])) i++;
	};
	const parseExpr = (): number => {
		let value = parseTerm();
		for (;;) {
			skip();
			const op = src[i];
			if (op !== '+' && op !== '-') return value;
			i++;
			const rhs = parseTerm();
			value = op === '+' ? value + rhs : value - rhs;
		}
	};
	const parseTerm = (): number => {
		let value = parseFactor();
		for (;;) {
			skip();
			const op = src[i];
			if (op !== '*' && op !== '/' && op !== '%') return value;
			i++;
			const rhs = parseFactor();
			if (op === '*') value *= rhs;
			else if (op === '/') value = rhs === 0 ? 0 : value / rhs;
			else value = (value * rhs) / 100;
		}
	};
	const parseFactor = (): number => {
		skip();
		if (src[i] === '+') {
			i++;
			return parseFactor();
		}
		if (src[i] === '-') {
			i++;
			return -parseFactor();
		}
		if (src[i] === '(') {
			i++;
			const value = parseExpr();
			skip();
			if (src[i] === ')') i++;
			return value;
		}
		const start = i;
		while (i < src.length && /[\d.]/.test(src[i])) i++;
		if (start === i) return 0;
		return Number.parseFloat(src.slice(start, i)) || 0;
	};

	return parseExpr();
}

/** Дата ДД.ММ.ГГГГ → Date. */
export function parseDate(text: string): Date | null {
	const m = DATE_RE.exec(text ?? '');
	if (!m) return null;
	const d = new Date(Number(m[3]), Number(m[2]) - 1, Number(m[1]));
	return Number.isNaN(d.getTime()) ? null : d;
}

/** Date → ДД.ММ.ГГГГ. */
export function formatDate(date: Date): string {
	const d = String(date.getDate()).padStart(2, '0');
	const m = String(date.getMonth() + 1).padStart(2, '0');
	return `${d}.${m}.${date.getFullYear()}`;
}

/** Русские названия месяцев в родительном падеже. */
export const MONTHS_RU = [
	'января', 'февраля', 'марта', 'апреля', 'мая', 'июня',
	'июля', 'августа', 'сентября', 'октября', 'ноября', 'декабря',
];

export const MONTHS_NOM = [
	'Январь', 'Февраль', 'Март', 'Апрель', 'Май', 'Июнь',
	'Июль', 'Август', 'Сентябрь', 'Октябрь', 'Ноябрь', 'Декабрь',
];

/** Количество дней в месяце. */
export function daysInMonth(year: number, month0: number): number {
	return new Date(year, month0 + 1, 0).getDate();
}

/** Сетка календаря: 6×7, дни вне месяца — пустые строки. */
export function calendarCells(year: number, month0: number): string[] {
	const first = new Date(year, month0, 1);
	const offset = (first.getDay() + 6) % 7; // понедельник — первый
	const total = daysInMonth(year, month0);
	const cells: string[] = [];
	for (let i = 0; i < 42; i++) {
		const day = i - offset + 1;
		cells.push(day >= 1 && day <= total ? String(day) : '');
	}
	return cells;
}
