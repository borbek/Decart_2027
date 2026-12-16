// Метки: глиф по индексу и цвет из палитры (перенос ui/flags.slint).
export const FLAG_COLORS = [
	'#3D5A80', '#EE6C4D', '#1E8E3E', '#D93025', '#8E6CB7', '#2A9D8F',
	'#E0A800', '#5C6BC0', '#C05F6B', '#7F8C8D', '#A5BE00', '#4D6BF6',
];

export const FLAG_GLYPHS = ['✓', '?', '!', '▲', '△', '■', '◆', '⚑', '−', '+', '□', '✱'];

/** Цвет значка по индексу палитры (0 — без цвета). */
export function flagColor(color: number): string {
	return color >= 1 && color <= 12 ? FLAG_COLORS[color - 1] : 'var(--decart-text, #1F2933)';
}
