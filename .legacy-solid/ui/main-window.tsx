// Главное окно: каркас и оверлеи диалогов (перенос ui/main.slint).

import { Show, onMount } from 'solid-js';
import { bootstrap, lastError, ready, state } from '../state';
import { MenuBar } from './menu';
import { Toolbar } from './toolbar';
import { TabBar, InfoPanel } from './tabs';
import { OpsTable } from './table';
import { OpDialog, AccountDialog } from './dialogs/op-dialog';
import { OpPropsDialog } from './dialogs/op-props';
import { BookmarkAddDialog, BookmarkDialog, CurrencyDialog, FilterDialog, GroupDialog, RefDialog } from './dialogs/refs';
import { ReportDialog, ReportViewer } from './dialogs/reports';
import { GeneralSettingsWindow, SettingsWindow } from './dialogs/settings';
import { FilterSettingsWindow } from './dialogs/filter-settings';
import { DeclarationDialog } from './dialogs/declaration';
import { MessageDialog, TipsDialog } from './dialogs/misc';

export function MainWindow() {
  onMount(() => {
    void bootstrap();
  });

  return (
    <div class="app">
      <Show
        when={ready()}
        fallback={<div style={{ display: 'grid', 'place-items': 'center', height: '100%' }} class="muted">Загрузка…</div>}
      >
        <MenuBar />
        <div class="app-body">
          <Show when={state.viewToolbar}>
            <Toolbar />
          </Show>
          <Show when={state.viewTabsTop}>
            <TabBar />
          </Show>
          <OpsTable />
          <Show when={!state.viewTabsTop}>
            <TabBar />
          </Show>
          <Show when={state.viewInfo}>
            <InfoPanel />
          </Show>
        </div>

        <Show when={state.opDialogVisible}>
          <OpDialog />
        </Show>
        <Show when={state.accountDialogVisible}>
          <AccountDialog />
        </Show>
        <Show when={state.opPropsVisible}>
          <OpPropsDialog />
        </Show>
        <Show when={state.groupDialogVisible}>
          <GroupDialog />
        </Show>
        <Show when={state.refDialogVisible}>
          <RefDialog />
        </Show>
        <Show when={state.currencyDialogVisible}>
          <CurrencyDialog />
        </Show>
        <Show when={state.filterDialogVisible}>
          <FilterDialog />
        </Show>
        <Show when={state.bookmarkDialogVisible}>
          <BookmarkDialog />
        </Show>
        <Show when={state.bookmarkAddVisible}>
          <BookmarkAddDialog />
        </Show>
        <Show when={state.reportDialogVisible}>
          <ReportDialog />
        </Show>
        <Show when={state.reportViewerVisible}>
          <ReportViewer />
        </Show>
        <Show when={state.generalSettingsVisible}>
          <GeneralSettingsWindow />
        </Show>
        <Show when={state.settingsVisible}>
          <SettingsWindow />
        </Show>
        <Show when={state.filterSettingsVisible}>
          <FilterSettingsWindow />
        </Show>
        <Show when={state.declarationDialogVisible}>
          <DeclarationDialog />
        </Show>
        <Show when={state.tipsVisible}>
          <TipsDialog />
        </Show>
        <Show when={state.messageVisible}>
          <MessageDialog />
        </Show>
        <Show when={lastError()}>
          <div class="busy">{lastError()}</div>
        </Show>
      </Show>
    </div>
  );
}
