// Диалог подтверждения для необратимых действий интерфейса.

export const confirmState = $state<{
	open: boolean;
	title: string;
	text: string;
	okText: string;
	onOk: (() => void) | null;
}>({
	open: false,
	title: '',
	text: '',
	okText: 'Удалить',
	onOk: null,
});

/** Показывает подтверждение и вызывает `onOk` только после согласия. */
export function confirmAction(title: string, text: string, onOk: () => void, okText = 'Удалить') {
	confirmState.title = title;
	confirmState.text = text;
	confirmState.okText = okText;
	confirmState.onOk = onOk;
	confirmState.open = true;
}

export function confirmOk() {
	const fn = confirmState.onOk;
	confirmState.open = false;
	confirmState.onOk = null;
	fn?.();
}

export function confirmCancel() {
	confirmState.open = false;
	confirmState.onOk = null;
}
