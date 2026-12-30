// Демонстрационный бэкенд: маршрутизация сигналов интерфейса.
//
// Повторяет контракт Rust-бэкенда: каждый сигнал возвращает только
// изменившиеся свойства, state_set записывает свойства окна.

import type { AppState, Patches } from '../generated/types';
import { mock, nextId } from './state';
import { buildMenus, menuHandler } from './menus';
import {
	cancelEdit, cellClicked, cellCommitted, headerClicked, rowExpand, rowSelected,
	rowToggled, tableFlagSave, tableFlagToggled, tcalcAccept, tcalcKey, tcalcOpen,
} from './table';
import {
	addOperation, cancelAccount, cancelOp, deleteSelectedOp, editOperation,
	opCalcAccept, opCalcKey, opFlagToggled, opPeriodChanged, opPropsCancel,
	opPropsFlag, opPropsSave, opPropsSelectAll, opPropsTab, openOpProps,
	openTransfer, saveAccount, saveOp,
} from './ops';
import {
	accAdd, accCancel, accDelete, accSave, accSelected, addrAdd, addrCancel,
	addrDelete, addrSave, addrSelected, bookmarkAdd, bookmarkCancel,
	bookmarkColToggled, bookmarkDelete, bookmarkSave, bookmarkSelected, catAdd,
	catCancel, catDelete, catDirection, catSave, catSelected, curAdd, curCancel,
	curDelete, curRateAdd, curRateCell, curRateDelete, curRateLoad, curRateSelected,
	curSave, curSelected, destAdd, destCancel, destDelete, destSave, destSelected,
	flagAdd, flagCancel, flagDelete, flagSave, flagSelected, generalClose, generalTab,
	openSettings, ratesToggled, refreshSettings, sectionAdd, sectionCancel,
	sectionDelete, sectionSave, sectionSelected, settingsClose, settingsHelp,
	settingsTabSelected,
} from './settings';
import {
	declarationCancel, declarationFillIncome, declarationSave, filterCancel,
	filterDialogOpen, filterReset, filterSave, bookmarkAddCancel, bookmarkAddKind,
	bookmarkAddOk, bookmarkDialogAction, bookmarkDialogClose, bookmarkDialogSave,
	bookmarkDialogSelect, curDialogAction, curDialogClose, curDialogSelect, fsCancel,
	fsCheck, fsCurrencyChanged, fsListType, fsPeriodChanged, fsSave, fsSelectAll,
	fsTemplate, fsTemplateSelected, groupClose, groupCreate, groupPick, messageClose,
	openRef, rateAction, refAction, refCancel, refSave, refSelect, tabAdd,
	tabClose, tabContext, tabCtrlClicked, tabDragDrop, tabSelected, tipsClose, tipsNav,
} from './misc';
import {
	openReports, reportCancel, reportClose, reportCurrencyEnabled, reportExport,
	reportFilterAll, reportFilterCheck, reportListType, reportPeriodPicked,
	reportSave, reportTab, reportTemplate,
} from './reports';

type Listener = (patch: Patches) => void;
const listeners = new Set<Listener>();

export function mockSubscribe(cb: Listener): () => void {
	listeners.add(cb);
	return () => listeners.delete(cb);
}

function emit(patch: Patches) {
	for (const cb of listeners) cb(patch);
}

const clone = <T>(v: T): T => JSON.parse(JSON.stringify(v)) as T;

export async function mockStateFull(): Promise<AppState> {
	// состояние должно быть готово к первой отрисовке
	const s = mock.state;
	if (!s.menuAll.length) s.menuAll = buildMenus();
	refreshSettings();
	return clone(s);
}

/** Записывает патчи в демо-состояние. */
function applyLocal(patches: Patches | undefined) {
	if (!patches) return;
	for (const [k, v] of Object.entries(patches)) {
		if (v === undefined) continue;
		(mock.state as unknown as Record<string, unknown>)[k] = v;
	}
}

/** Read-команды: возвращают DTO данных, а не патчи (пилот P3). */
export async function mockRead(name: string, args?: Record<string, unknown>): Promise<unknown> {
	switch (name) {
		case 'report_view_data': {
			const s = mock.state;
			return clone({
				title: s.reportTitle,
				rows: s.reportRows ?? [],
				bars: s.reportBars ?? [],
				slices: s.reportSlices ?? [],
				maxValue: s.reportMaxValue ?? 100,
			});
		}
		default:
			throw new Error(`[mock] неизвестная read-команда: ${name}`);
	}
}

export async function mockInvoke(name: string, args?: Record<string, unknown>): Promise<Patches> {
	if (name === 'state_full') return clone(mock.state);

	if (name === 'state_set') {
		const patches = (args?.patches ?? {}) as Patches;
		applyLocal(patches);
		return {};
	}

	const a = args ?? {};
	const patch = dispatch(name, a);
	applyLocal(patch);
	return clone(patch ?? {});
}

function dispatch(name: string, a: Record<string, unknown>): Patches {
	const num = (v: unknown, d = 0) => (typeof v === 'number' ? v : Number(v) || d);
	const str = (v: unknown, d = '') => (typeof v === 'string' ? v : d);
	const bool = (v: unknown) => !!v;

	switch (name) {
		/* Меню и панель инструментов */
		case 'on_menu_action':
			return menuHandler(str(a.menu), str(a.action));
		case 'on_toolbar_action':
			return toolbar(str(a.id));

		/* Таблица */
		case 'on_header_clicked':
			return headerClicked(num(a.col));
		case 'on_row_selected':
			return rowSelected(num(a.idx, -1));
		case 'on_row_toggled':
			return rowToggled(num(a.idx, -1), bool(a.checked));
		case 'on_cell_clicked':
			return cellClicked(num(a.row, -1), num(a.col, -1));
		case 'on_cell_committed':
			return cellCommitted(num(a.row, -1), num(a.col, -1), str(a.val));
		case 'on_row_expand':
			return rowExpand(num(a.idx, -1));
		case 'on_tcalc_open':
			return tcalcOpen(num(a.row, -1), num(a.col, -1));
		case 'on_tcalc_key':
			return tcalcKey(str(a.k));
		case 'on_tcalc_accept':
			return tcalcAccept();
		case 'on_tcalc_close':
			return cancelEdit();
		case 'on_tcal_open':
		case 'on_tcal_day':
		case 'on_tcal_prev':
		case 'on_tcal_next':
		case 'on_tcal_period':
		case 'on_tcal_close':
			return calendarSignal('tcal', name, a);
		case 'on_detail_add':
		case 'on_debt_return_add':
			return rowExpand(num(a.g ?? a.id, -1));

		/* Операции */
		case 'on_add_op':
		case 'on_add_op_row':
			return addOperation();
		case 'on_edit_op':
			return editOperation();
		case 'on_delete_op':
			return deleteSelectedOp();
		case 'on_transfer_op':
			return openTransfer();
		case 'on_op_save':
			return saveOp();
		case 'on_op_cancel':
			return cancelOp();
		case 'on_op_flag_toggled':
			return opFlagToggled(num(a.idx), bool(a.val));
		case 'on_op_calc_key':
			return opCalcKey(str(a.key));
		case 'on_op_calc_accept':
			return opCalcAccept();
		case 'on_op_period_changed':
			return opPeriodChanged(num(a.id));
		case 'on_op_cal_day':
		case 'on_op_cal_prev':
		case 'on_op_cal_next':
		case 'on_op_cal_period':
			return opCalendar(name, a);
		case 'on_op_table_flag_toggled':
			return tableFlagToggled(num(a.idx), bool(a.val));
		case 'on_op_table_flag_save':
			return tableFlagSave();

		/* Свойства операции */
		case 'on_op_props_tab_selected':
			return opPropsTab(num(a.i));
		case 'on_op_props_flag_toggled':
			return opPropsFlag(num(a.i), bool(a.v));
		case 'on_op_props_select_all':
			return opPropsSelectAll(true);
		case 'on_op_props_clear_all':
			return opPropsSelectAll(false);
		case 'on_op_props_settings':
			return openSettings(7);
		case 'on_op_props_save':
			return opPropsSave();
		case 'on_op_props_cancel':
			return opPropsCancel();

		/* Счета */
		case 'on_acc_save':
			return saveAccount();
		case 'on_acc_cancel':
			return cancelAccount();
		case 'on_acc_cal_day':
		case 'on_acc_cal_prev':
		case 'on_acc_cal_next':
		case 'on_acc_cal_period':
			return accountCalendar(name, a);

		/* Фильтр (старый диалог) */
		case 'on_filter_dialog_open':
			return filterDialogOpen();
		case 'on_filter_save':
			return filterSave();
		case 'on_filter_cancel':
			return filterCancel();
		case 'on_filter_reset':
			return filterReset();
		case 'on_filter_cal_day':
		case 'on_filter_cal_prev':
		case 'on_filter_cal_next':
		case 'on_filter_cal_period':
			return calendarSignal('filterCal', name, a);

		/* Справочники */
		case 'on_ref_select':
			return refSelect(num(a.idx));
		case 'on_ref_action':
			return refAction(str(a.a));
		case 'on_ref_save':
			return refSave();
		case 'on_ref_cancel':
			return refCancel();

		/* Валюты */
		case 'on_cur_select':
			return curDialogSelect(num(a.idx));
		case 'on_cur_action':
			return curDialogAction(str(a.a));
		case 'on_rate_action':
			return rateAction(str(a.a));
		case 'on_cur_close':
			return curDialogClose();

		/* Закладки */
		case 'on_bookmark_select':
			return bookmarkDialogSelect(num(a.idx));
		case 'on_bookmark_action':
			return bookmarkDialogAction(str(a.a));
		case 'on_bookmark_save':
			return bookmarkDialogSave();
		case 'on_bookmark_close':
			return bookmarkDialogClose();
		case 'on_bookmark_add_kind_changed':
			return bookmarkAddKind(num(a.k));
		case 'on_bookmark_add_ok':
			return bookmarkAddOk();
		case 'on_bookmark_add_cancel':
			return bookmarkAddCancel();

		/* Группы и вкладки */
		case 'on_group_pick':
			return groupPick(num(a.gid));
		case 'on_group_create':
			return groupCreate();
		case 'on_group_close':
			return groupClose();
		case 'on_tab_context':
			return tabContext(num(a.idx, -1), str(a.action));
		case 'on_tab_ctrl_clicked':
			return tabCtrlClicked(num(a.idx, -1));
		case 'on_tab_drag_drop':
			return tabDragDrop(num(a.idx, -1));
		case 'on_tab_geometry':
			return {};
		case 'on_tab_selected':
			return tabSelected(num(a.idx, -1));
		case 'on_tab_close':
			return tabClose(num(a.idx, -1));
		case 'on_tab_add':
			return tabAdd();

		/* Отчёты */
		case 'on_reports_dialog_open':
			return openReports();
		case 'on_report_list_type_changed':
			return reportListType(num(a.t));
		case 'on_report_filter_check':
			return reportFilterCheck(num(a.i), bool(a.c));
		case 'on_report_filter_all':
			return reportFilterAll(true);
		case 'on_report_filter_clear':
			return reportFilterAll(false);
		case 'on_report_currency_enabled':
			return reportCurrencyEnabled(bool(a.on));
		case 'on_report_save':
			return reportSave();
		case 'on_report_cancel':
			return reportCancel();
		case 'on_report_template_action':
			return reportTemplate(str(a.a));
		case 'on_report_period_picked':
			return reportPeriodPicked(num(a.id));
		case 'on_report_cal_day':
		case 'on_report_cal_prev':
		case 'on_report_cal_next':
		case 'on_report_cal_period':
			return calendarSignal('reportCal', name, a);
		case 'on_report_tab_selected':
			return reportTab(num(a.tab));
		case 'on_report_export_csv':
		case 'on_report_export_html':
		case 'on_report_export_word':
		case 'on_report_export_excel':
		case 'on_report_print_pdf':
			return reportExport(name.replace('on_report_', '').replace(/_/g, ' ').toUpperCase());
		case 'on_report_close':
			return reportClose();

		/* Настройки */
		case 'on_settings_tab_selected':
			return settingsTabSelected(num(a.idx));
		case 'on_settings_rates_toggled':
			return ratesToggled(bool(a.v));
		case 'on_settings_close':
			return settingsClose(true);
		case 'on_settings_cancel':
			return settingsClose(false);
		case 'on_settings_help':
			return settingsHelp();
		case 'on_settings_cur_selected':
			return curSelected(num(a.idx));
		case 'on_settings_cur_field_changed':
			return {};
		case 'on_settings_cur_add':
			return curAdd();
		case 'on_settings_cur_cancel':
			return curCancel();
		case 'on_settings_cur_save':
			return curSave();
		case 'on_settings_cur_delete':
			return curDelete();
		case 'on_settings_cur_rate_selected':
			return curRateSelected(num(a.idx));
		case 'on_settings_cur_rate_add':
			return curRateAdd();
		case 'on_settings_cur_rate_delete':
			return curRateDelete();
		case 'on_settings_cur_rate_cell_changed':
			return curRateCell(num(a.row), num(a.col), str(a.val));
		case 'on_settings_cur_rate_load':
			return curRateLoad();
		case 'on_settings_flag_selected':
			return flagSelected(num(a.idx));
		case 'on_settings_flag_field_changed':
			return {};
		case 'on_settings_flag_add':
			return flagAdd();
		case 'on_settings_flag_cancel':
			return flagCancel();
		case 'on_settings_flag_save':
			return flagSave();
		case 'on_settings_flag_delete':
			return flagDelete();
		case 'on_settings_bookmark_selected':
			return bookmarkSelected(num(a.idx));
		case 'on_settings_bookmark_name_changed':
			return renameBookmark();
		case 'on_settings_bookmark_sort_mode_changed':
			return syncBookmark();
		case 'on_settings_bookmark_apply_filter_changed':
			return syncBookmark();
		case 'on_settings_bookmark_visible_changed':
			return syncBookmark();
		case 'on_settings_bookmark_col_toggled':
			return bookmarkColToggled(num(a.i), bool(a.c));
		case 'on_settings_bookmark_filter_settings':
			return openFilterSettings();
		case 'on_settings_bookmark_add':
			return bookmarkAdd();
		case 'on_settings_bookmark_delete':
			return bookmarkDelete();
		case 'on_settings_bookmark_save':
			return bookmarkSave();
		case 'on_settings_bookmark_cancel':
			return bookmarkCancel();
		case 'on_settings_section_selected':
			return sectionSelected(num(a.idx));
		case 'on_settings_section_name_changed':
			return renameSection();
		case 'on_settings_section_filter_settings':
			return openFilterSettings();
		case 'on_settings_section_add':
			return sectionAdd();
		case 'on_settings_section_delete':
			return sectionDelete();
		case 'on_settings_section_save':
			return sectionSave();
		case 'on_settings_section_cancel':
			return sectionCancel();
		case 'on_settings_acc_selected':
			return accSelected(num(a.idx));
		case 'on_settings_acc_field_changed':
			return {};
		case 'on_settings_acc_currency_changed':
			return accCurrency(num(a.id));
		case 'on_settings_acc_owner_changed':
			return accOwner(num(a.id));
		case 'on_settings_acc_rate_period_changed':
			return accRatePeriod(num(a.p));
		case 'on_settings_acc_accrue_period_changed':
			return accAccruePeriod(num(a.p));
		case 'on_settings_acc_cal_day':
		case 'on_settings_acc_cal_prev':
		case 'on_settings_acc_cal_next':
		case 'on_settings_acc_cal_period':
			return accountCalendar(name.replace('on_settings_acc', 'on_acc'), a);
		case 'on_settings_acc_add':
			return accAdd();
		case 'on_settings_acc_delete':
			return accDelete();
		case 'on_settings_acc_save':
			return accSave();
		case 'on_settings_acc_cancel':
			return accCancel();
		case 'on_settings_cat_selected':
			return catSelected(num(a.idx));
		case 'on_settings_cat_field_changed':
			return {};
		case 'on_settings_cat_direction_changed':
			return catDirection(num(a.d));
		case 'on_settings_cat_add':
			return catAdd();
		case 'on_settings_cat_delete':
			return catDelete();
		case 'on_settings_cat_save':
			return catSave();
		case 'on_settings_cat_cancel':
			return catCancel();
		case 'on_settings_dest_selected':
			return destSelected(num(a.idx));
		case 'on_settings_dest_field_changed':
			return {};
		case 'on_settings_dest_add':
			return destAdd();
		case 'on_settings_dest_delete':
			return destDelete();
		case 'on_settings_dest_save':
			return destSave();
		case 'on_settings_dest_cancel':
			return destCancel();
		case 'on_settings_addr_selected':
			return addrSelected(num(a.idx));
		case 'on_settings_addr_field_changed':
			return {};
		case 'on_settings_addr_add':
			return addrAdd();
		case 'on_settings_addr_delete':
			return addrDelete();
		case 'on_settings_addr_save':
			return addrSave();
		case 'on_settings_addr_cancel':
			return addrCancel();
		case 'on_general_settings_tab_selected':
			return generalTab(num(a.idx));
		case 'on_general_settings_accept':
			return generalClose(true);
		case 'on_general_settings_cancel':
			return generalClose(false);
		case 'on_gen_mark_settings':
			return openSettings(7);

		/* Настройка фильтра закладки */
		case 'on_fs_template_selected':
			return fsTemplateSelected(num(a.id));
		case 'on_fs_template_save':
			return fsTemplate('save');
		case 'on_fs_template_new':
			return fsTemplate('new');
		case 'on_fs_template_delete':
			return fsTemplate('delete');
		case 'on_fs_period_changed':
			return fsPeriodChanged(num(a.id));
		case 'on_fs_currency_changed':
			return fsCurrencyChanged(num(a.id));
		case 'on_fs_list_type_changed':
			return fsListType(num(a.t));
		case 'on_fs_check_toggled':
			return fsCheck(num(a.i), bool(a.c));
		case 'on_fs_select_all':
			return fsSelectAll(true);
		case 'on_fs_clear_all':
			return fsSelectAll(false);
		case 'on_fs_cal_day':
		case 'on_fs_cal_prev':
		case 'on_fs_cal_next':
		case 'on_fs_cal_period':
			return calendarSignal('fsCal', name, a);
		case 'on_fs_save':
			return fsSave();
		case 'on_fs_cancel':
			return fsCancel();

		/* Декларация */
		case 'on_declaration_save':
			return declarationSave('form');
		case 'on_declaration_fill_income':
			return declarationFillIncome();
		case 'on_declaration_save_xml':
			return declarationSave('xml');
		case 'on_declaration_cancel':
			return declarationCancel();

		/* Советы и сообщения */
		case 'on_tips_next':
			return tipsNav(1);
		case 'on_tips_prev':
			return tipsNav(-1);
		case 'on_tips_close':
			return tipsClose();
		case 'on_message_close':
			return messageClose();
		default:
			console.warn('[mock] неизвестный сигнал', name, a);
			return {};
	}
}

function toolbar(id: string): Patches {
	switch (id) {
		case 'add-op':
			return addOperation();
		case 'delete-op':
			return deleteSelectedOp();
		case 'filter-toggle': {
			const s = mock.state;
			const on = s.status.filter !== 'Фильтр не задан' && !!s.status.filter;
			s.status = { ...s.status, filter: on ? 'Фильтр не задан' : 'Фильтр включён' };
			return { status: s.status };
		}
		case 'filter-settings':
			return openFilterSettings();
		case 'reports':
			return openReports();
		case 'masters':
			return menuHandler('_open', 'conf');
		case 'op-props':
			return openOpProps();
		case 'declaration':
			mock.state.declarationDialogVisible = true;
			return { declarationDialogVisible: true };
		case 'detail-op':
		case 'undetail-op':
			return menuHandler('ops', id);
		case 'about':
			return menuHandler('help', 'about');
		default:
			return menuHandler('_open', id);
	}
}

function openFilterSettings(): Patches {
	const s = mock.state;
	s.filterSettingsVisible = true;
	s.filterTemplateIdx = 0;
	s.filterCurrencies = [...s.currencies];
	s.filterList = [...s.accounts];
	s.filterChecked = s.accounts.map(() => true);
	return {
		filterSettingsVisible: true,
		filterTemplateIdx: 0,
		filterCurrencies: [...s.filterCurrencies],
		filterList: [...s.filterList],
		filterChecked: [...s.filterChecked],
	};
}

function calendarSignal(kind: string, name: string, a: Record<string, unknown>): Patches {
	const s = mock.state;
	const k = kind as 'tcal' | 'filterCal' | 'reportCal' | 'fsCal';
	if (name.endsWith('_prev')) {
		const m = Number((s as unknown as Record<string, unknown>)[`${k}Month`] ?? 0) - 1;
		return navCalendar(k, m);
	}
	if (name.endsWith('_next')) {
		const m = Number((s as unknown as Record<string, unknown>)[`${k}Month`] ?? 0) + 1;
		return navCalendar(k, m);
	}
	return {};
}

function navCalendar(k: string, month: number): Patches {
	const s = mock.state;
	let y = Number((s as unknown as Record<string, unknown>)[`${k}Year`] ?? new Date().getFullYear());
	let m = month;
	if (m < 0) { m = 11; y -= 1; }
	if (m > 11) { m = 0; y += 1; }
	const cells = Array.from({ length: 42 }, (_, i) => {
		const first = new Date(y, m, 1);
		const offset = (first.getDay() + 6) % 7;
		const total = new Date(y, m + 1, 0).getDate();
		const day = i - offset + 1;
		return day >= 1 && day <= total ? String(day) : '';
	});
	(s as unknown as Record<string, unknown>)[`${k}Year`] = y;
	(s as unknown as Record<string, unknown>)[`${k}Month`] = m;
	(s as unknown as Record<string, unknown>)[`${k}Cells`] = cells;
	return { [`${k}Year`]: y, [`${k}Month`]: m, [`${k}Cells`]: cells } as Patches;
}

function opCalendar(name: string, a: Record<string, unknown>): Patches {
	const s = mock.state;
	const num = (v: unknown) => (typeof v === 'number' ? v : Number(v) || 0);
	if (name === 'on_op_cal_day') {
		const idx = num(a.idx);
		const day = s.opCalCells?.[idx] ?? '';
		if (day) s.opDraft = { ...s.opDraft, date: `${day.padStart(2, '0')}.${String((s.opCalMonth ?? 0) + 1).padStart(2, '0')}.${s.opCalYear ?? new Date().getFullYear()}` };
		return { opDraft: s.opDraft };
	}
	let m = s.opCalMonth ?? new Date().getMonth();
	if (name === 'on_op_cal_prev') m -= 1;
	if (name === 'on_op_cal_next') m += 1;
	if (name === 'on_op_cal_period') m = num(a.m);
	return navCalendar('opCal', m);
}

function accountCalendar(name: string, a: Record<string, unknown>): Patches {
	const s = mock.state;
	const num = (v: unknown) => (typeof v === 'number' ? v : Number(v) || 0);
	if (name === 'on_acc_cal_day') {
		const idx = num(a.idx);
		const day = s.accCalCells?.[idx] ?? '';
		if (day) s.accountDraft = { ...s.accountDraft, openDate: `${day.padStart(2, '0')}.${String((s.accCalMonth ?? 0) + 1).padStart(2, '0')}.${s.accCalYear ?? new Date().getFullYear()}` };
		return { accountDraft: s.accountDraft };
	}
	let m = s.accCalMonth ?? new Date().getMonth();
	if (name.endsWith('_prev')) m -= 1;
	if (name.endsWith('_next')) m += 1;
	if (name.endsWith('_period')) m = num(a.m);
	return navCalendar('accCal', m);
}

function renameBookmark(): Patches {
	const s = mock.state;
	const d = s.settingsBookmarkDraft;
	const item = s.settingsBookmarks.find((c) => c.id === d.id);
	if (item) item.text = d.name;
	return { settingsBookmarks: [...s.settingsBookmarks] };
}

function syncBookmark(): Patches {
	return { settingsBookmarkDraft: mock.state.settingsBookmarkDraft };
}

function renameSection(): Patches {
	const s = mock.state;
	const d = s.settingsSectionDraft;
	const item = s.settingsSections.find((c) => c.id === d.id);
	if (item) item.text = d.name;
	return { settingsSections: [...s.settingsSections] };
}

function accCurrency(id: number): Patches {
	const s = mock.state;
	s.settingsAccIdxCurrency = s.currencies.findIndex((c) => c.id === id);
	s.settingsAccDraft = { ...s.settingsAccDraft, currencyId: id };
	return { settingsAccIdxCurrency: s.settingsAccIdxCurrency, settingsAccDraft: s.settingsAccDraft };
}

function accOwner(id: number): Patches {
	const s = mock.state;
	s.settingsAccIdxOwner = s.accounts.findIndex((c) => c.id === id);
	s.settingsAccDraft = { ...s.settingsAccDraft, belongsTo: s.accounts.find((c) => c.id === id)?.text ?? '' };
	return { settingsAccIdxOwner: s.settingsAccIdxOwner, settingsAccDraft: s.settingsAccDraft };
}

function accRatePeriod(p: number): Patches {
	const s = mock.state;
	s.settingsAccDraft = { ...s.settingsAccDraft, ratePeriod: p };
	return { settingsAccDraft: s.settingsAccDraft };
}

function accAccruePeriod(p: number): Patches {
	const s = mock.state;
	s.settingsAccDraft = { ...s.settingsAccDraft, accruePeriod: p };
	return { settingsAccDraft: s.settingsAccDraft };
}

// Небольшая страховка от неиспользуемых импортов при доработках.
void nextId;
