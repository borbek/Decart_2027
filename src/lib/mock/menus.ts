// Демо-меню: тот же состав пунктов, что в Rust-бэкенде (menus.rs).

import type { MenuAction, Patches } from '../generated/types';
import { mock } from './state';
import { msg } from './util';
import { addOperation, deleteSelectedOp, editOperation, openOpProps, openTransfer } from './ops';
import { openSettings } from './settings';
import { openReports } from './reports';

const ma = (
	menu: string,
	id: string,
	title: string,
	extra: Partial<MenuAction> = {},
): MenuAction => ({
	title,
	id,
	checked: false,
	menu,
	separator: false,
	submenu: '',
	visible: true,
	enabled: true,
	...extra,
});

const sep = (menu: string, id: string): MenuAction =>
	ma(menu, id, '-', { separator: true });

export function buildMenus(): MenuAction[] {
	return [
		// Документ
		ma('file', 'db-new', 'Новая база…'),
		ma('file', 'db-open', 'Открыть базу…'),
		sep('file', 'file-sep-1'),
		ma('file', 'import-dxt', 'Импорт из DECART 98 (DXT)…'),
		ma('file', 'import-dx', 'Импорт из DECART 98 (DX)…'),
		ma('file', 'backup-now', 'Создать резервную копию…'),
		ma('file', 'exit', 'Выход'),
		// Правка
		ma('edit', 'op-cut', 'Вырезать'),
		ma('edit', 'op-copy', 'Скопировать'),
		ma('edit', 'op-paste', 'Вставить'),
		// Вид
		ma('view', 'view-tabs-top', 'Панель закладок вверху', { checked: true }),
		ma('view', 'view-tab-icons', 'Картинки на закладках', { checked: true }),
		ma('view', 'view-toolbar', 'Панель инструментов', { checked: true }),
		ma('view', 'view-info', 'Информационная панель', { checked: true }),
		ma('view', 'view-tooltips', 'Показывать подсказки', { checked: true }),
		ma('view', 'view-big-buttons', 'Большие кнопки'),
		ma('view', 'view-bw-buttons', 'Черно-белые кнопки'),
		ma('view', 'view-stripes', 'Полосатые таблицы', { checked: true }),
		ma('view', 'view-currency', 'Показывать символ валюты', { checked: true }),
		// Настройка
		ma('conf', 'settings-bookmarks', 'Закладки…'),
		ma('conf', 'settings-sections', 'Разделы…'),
		ma('conf', 'settings-accounts', 'Счета…'),
		ma('conf', 'settings-categories', 'Категории…'),
		ma('conf', 'settings-addresses', 'Адресаты…'),
		ma('conf', 'settings-destinations', 'Назначения…'),
		ma('conf', 'settings-currencies', 'Валюты…'),
		ma('conf', 'settings-rates', 'Курсы Валют…'),
		ma('conf', 'settings-flags', 'Метки…'),
		ma('conf', 'conf-sep-1', '-', { separator: true, visible: false }),
		ma('conf', 'masters', 'Мастера', { submenu: 'masters' }),
		ma('conf', 'conf-sep-2', '-', { separator: true, visible: false }),
		ma('conf', 'general-settings', 'Настройка параметров…'),
		// Мастера
		ma('masters', 'master-account', 'Новый счет'),
		ma('masters', 'master-bookmark', 'Новая закладка'),
		ma('masters', 'master-currency', 'Новая валюта'),
		ma('masters', 'master-operation', 'Новая операция'),
		ma('masters', 'master-system', 'Система учета'),
		ma('masters', 'master-tax', 'Налоговая декларация'),
		// Отчёты
		ma('report', 'reports-dialog-open', 'Отчёты…'),
		// Закладки
		ma('bookmarks', 'bm-goto', 'Перейти к', { submenu: 'bm-goto' }),
		sep('bookmarks', 'bm-sep-1'),
		ma('bookmarks', 'bm-add', 'Добавить'),
		ma('bookmarks', 'bm-delete', 'Удалить'),
		ma('bookmarks', 'bm-copy', 'Создать копию'),
		sep('bookmarks', 'bm-sep-2'),
		ma('bookmarks', 'bm-cols', 'Показать/спрятать колонки', { submenu: 'bm-cols' }),
		ma('bookmarks', 'bm-sort-ops', 'Упорядочить операции', { submenu: 'bm-sort-ops' }),
		ma('bookmarks', 'bm-sort-lists', 'Упорядочить списки', { submenu: 'bm-sort-lists' }),
		sep('bookmarks', 'bm-sep-3'),
		ma('bookmarks', 'bm-apply-filter', 'применить фильтр'),
		ma('bookmarks', 'bm-filter-settings', 'Настройка фильтра...'),
		sep('bookmarks', 'bm-sep-4'),
		ma('bookmarks', 'bm-properties', 'Свойства'),
		// Подменю закладок
		ma('bm-goto', 'bm-goto-1', 'Расходы'),
		ma('bm-goto', 'bm-goto-2', 'Продукты'),
		ma('bm-goto', 'bm-goto-3', 'Транспорт'),
		ma('bm-goto', 'bm-goto-4', 'Доходы'),
		ma('bm-cols', 'bm-col-date', 'Дата', { checked: true }),
		ma('bm-cols', 'bm-col-account', 'Счет/Карта', { checked: true }),
		ma('bm-cols', 'bm-col-category', 'Категория', { checked: true }),
		ma('bm-cols', 'bm-col-contents', 'Содержание', { checked: true }),
		ma('bm-cols', 'bm-col-address', 'Адресат', { checked: true }),
		ma('bm-cols', 'bm-col-destination', 'Назначение', { checked: true }),
		ma('bm-cols', 'bm-col-expense', 'Расход', { checked: true }),
		ma('bm-cols', 'bm-col-income', 'Приход', { checked: true }),
		ma('bm-cols', 'bm-col-balance', 'Баланс'),
		ma('bm-cols', 'bm-col-currency', 'Валюта', { checked: true }),
		ma('bm-cols', 'bm-col-rub', 'Рубли', { checked: true }),
		ma('bm-cols', 'bm-col-flags', 'Метки', { checked: true }),
		ma('bm-cols', 'bm-col-notes', 'Примечание', { checked: true }),
		ma('bm-sort-ops', 'bm-sort-date', 'по дате', { checked: true }),
		ma('bm-sort-ops', 'bm-sort-sum', 'по сумме'),
		ma('bm-sort-lists', 'bm-sort-alpha', 'по алфавиту', { checked: true }),
		ma('bm-sort-lists', 'bm-sort-freq', 'по частоте'),
		// Операции
		ma('ops', 'add-op', 'Добавить'),
		ma('ops', 'edit-op', 'Изменить'),
		ma('ops', 'transfer-op', 'Перевод'),
		ma('ops', 'delete-op', 'Удалить'),
		sep('ops', 'ops-sep-1'),
		ma('ops', 'detail-op', 'Детализировать'),
		ma('ops', 'undetail-op', 'Удалить детализацию'),
		sep('ops', 'ops-sep-2'),
		ma('ops', 'op-period', 'Периодичность...'),
		ma('ops', 'op-period-cancel', 'Отменить периодичность'),
		sep('ops', 'ops-sep-3'),
		ma('ops', 'ops-bank', 'Банк', { submenu: 'ops-bank' }),
		ma('ops-bank', 'bank-load', 'Загрузить выписку', { enabled: false }),
		ma('ops-bank', 'bank-send', 'Отправить платежи', { enabled: false }),
		sep('ops', 'ops-sep-4'),
		ma('ops', 'op-props', 'Свойства...'),
		// Интернет
		ma('internet', 'internet-bank', 'Банк-клиент…', { enabled: false }),
		// Справка
		ma('help', 'tips', 'Советы дня…'),
		sep('help', 'help-sep'),
		ma('help', 'about', 'О программе…'),
	];
}

export function menuHandler(menu: string, action: string): Patches {
	const s = mock.state;

	if (menu === '_open') {
		if (!s.menuAll.length) s.menuAll = buildMenus();
		s.menuOpenId = action;
		s.menuActions = s.menuAll.filter((a) => a.menu === action && a.visible);
		return { menuOpenId: s.menuOpenId, menuActions: s.menuActions };
	}
	if (menu === '_subopen') {
		s.menuSubmenuActive = true;
		s.submenuActions = s.menuAll.filter((a) => a.menu === action && a.visible);
		return { submenuActions: s.submenuActions, menuSubmenuActive: true };
	}

	const apply = (patch: Patches): Patches => {
		s.menuOpenId = '';
		s.menuSubmenuActive = false;
		return patch;
	};

	// Вид: переключаем отметки и видимость панелей.
	if (menu === 'view' && action.startsWith('view-')) {
		const item = s.menuAll.find((a) => a.id === action);
		if (item) item.checked = !item.checked;
		const map: Record<string, keyof typeof s> = {
			'view-tabs-top': 'viewTabsTop',
			'view-tab-icons': 'viewTabIcons',
			'view-toolbar': 'viewToolbar',
			'view-info': 'viewInfo',
			'view-tooltips': 'viewTooltips',
			'view-big-buttons': 'viewBigButtons',
			'view-bw-buttons': 'viewBwButtons',
			'view-stripes': 'viewStripes',
		};
		const key = map[action];
		if (key) {
			(s as unknown as Record<string, unknown>)[key as string] = item ? item.checked : true;
			return apply({ [key]: (s as unknown as Record<string, unknown>)[key as string] } as Patches);
		}
		return apply({});
	}

	// Настройки: открываем окно на нужной вкладке.
	if (menu === 'conf' && action.startsWith('settings-')) {
		const tabMap: Record<string, number> = {
			'settings-bookmarks': 0,
			'settings-sections': 1,
			'settings-accounts': 2,
			'settings-categories': 3,
			'settings-addresses': 4,
			'settings-destinations': 5,
			'settings-currencies': 6,
			'settings-rates': 6,
			'settings-flags': 7,
		};
		return apply(openSettings(tabMap[action] ?? 0));
	}

	switch (action) {
		case 'general-settings':
			s.generalSettingsVisible = true;
			s.settingsVisible = false;
			return apply({ generalSettingsVisible: true, settingsVisible: false });
		case 'masters':
			s.menuSubmenuActive = true;
			return { menuSubmenuActive: true };
		case 'master-operation':
		case 'add-op':
			return apply(addOperation());
		case 'master-account':
			s.accountDraft = { id: 0, name: '', currencyId: 1, openDate: new Date().toLocaleDateString('ru-RU'), openSum: '0,00', parentId: 0 };
			s.accIdxCurrency = 0;
			s.accIdxParent = 0;
			s.accountDialogVisible = true;
			return apply({ accountDraft: s.accountDraft, accIdxCurrency: 0, accIdxParent: 0, accountDialogVisible: true });
		case 'master-bookmark':
			s.bookmarkAddVisible = true;
			return apply({ bookmarkAddVisible: true });
		case 'master-currency':
			s.currencyDialogVisible = true;
			return apply({ currencyDialogVisible: true });
		case 'master-system':
			s.generalSettingsVisible = true;
			return apply({ generalSettingsVisible: true });
		case 'master-tax':
			s.declarationDialogVisible = true;
			return apply({ declarationDialogVisible: true });
		case 'edit-op':
			return apply(editOperation());
		case 'transfer-op':
			return apply(openTransfer());
		case 'delete-op':
			return apply(deleteSelectedOp());
		case 'op-props':
			return apply(openOpProps());
		case 'detail-op':
		case 'undetail-op':
			return apply(msg('Детализация', 'Детализация операции выполняется в демонстрационном режиме. Выберите строку и раскройте её кнопкой «+».'));
		case 'op-period':
			return apply(openOpProps());
		case 'op-period-cancel':
			return apply(msg('Периодичность', 'Отмена периодичности доступна для периодических операций.'));
		case 'reports-dialog-open':
			return apply(openReports());
		case 'bm-add':
			s.bookmarkAddVisible = true;
			return apply({ bookmarkAddVisible: true });
		case 'bm-delete':
			return apply(msg('Закладки', 'Удаление закладки доступно в окне «Настройка».'));
		case 'bm-copy':
			return apply(msg('Закладки', 'Создание копии закладки доступно в окне «Настройка».'));
		case 'bm-filter-settings':
			s.filterSettingsVisible = true;
			return apply({ filterSettingsVisible: true });
		case 'bm-properties':
			return apply(openSettings(0));
		case 'bm-apply-filter':
			s.status = { ...s.status, filter: 'Фильтр включён' };
			return apply({ status: s.status });
		case 'tips':
			s.tipsVisible = true;
			return apply({ tipsVisible: true });
		case 'about':
			return apply(msg(
				'О программе',
				'Декарт 2027\nСистема ведения личных финансов.\n\nИнтерфейс: Svelte 5 + shadcn-svelte + TanStack.\nБэкенд: Rust + Tauri 2 (в демо — браузерный макет).\n\n© 2026',
			));
		case 'exit':
			return apply(msg('Выход', 'В демонстрационном режиме приложение не закрывается.'));
		case 'backup-now':
			return apply(msg('Резервная копия', 'Демонстрационный режим: резервная копия не создаётся.'));
		case 'db-new':
		case 'db-open':
		case 'import-dxt':
		case 'import-dx':
			return apply(msg('База данных', 'Выбор и импорт базы доступны в настольной версии Tauri.'));
		case 'op-cut':
		case 'op-copy':
		case 'op-paste':
			return apply(msg('Буфер обмена', 'Работа с буфером обмена доступна в настольной версии.'));
		case 'internet-bank':
			return apply(msg('Банк-клиент', 'Интеграция с банком в демонстрационном режиме отключена.'));
		case 'bank-load':
		case 'bank-send':
			return apply(msg('Банк', 'Обмен с банком в демонстрационном режиме отключён.'));
		default:
			return apply({});
	}
}
