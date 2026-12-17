// Иконки панели инструментов — те же PNG-файлы, что и в React-версии.
const modules = import.meta.glob<string>('../icons/*.png', {
	eager: true,
	query: '?url',
	import: 'default',
});

/** URL иконки по имени файла без расширения. */
export function icon(name: string): string {
	return modules[`../icons/${name}.png`] ?? '';
}
