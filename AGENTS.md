# Decart_2027 — порт «Декарт 98»

Личные финансы «Декарт-98»-порт на **Rust + Tauri 2**, интерфейс **Svelte 5 (руны) + shadcn-svelte
(bits-ui) + Tailwind 4**, виртуализация таблицы — **TanStack Virtual**.
Исходник для парсинга/переноса — `D:\work\MyAppsRust\Decart_2026` (UI на Slint, его `ui/`
служит входом для генератора состояния и команд).

**Версия интерфейса одна — Svelte, каталог `Decart_2027`.** Прежние UI (React/Solid,
`.legacy-solid/`) закрыты: эталоном не считаются, паритет с ними не проверяем, откат на них
не делаем. Все проверки поведения — только против `Decart_2026` (Slint-исходник) и релизной
сборки `Decart_2027`.

Лицензия — **GPL-3.0-or-later** (`LICENSE`); SPDX-идентификатор указан в `Cargo.toml` и
`package.json`, краткая оговорка о гарантиях — в окне «О программе».

> Отвечать по-русски; комментарии/докстроки в коде — русские.

---

## Запуск и сборка (важно)

- **Пользователь запускает именно релизную сборку, не debug.** После любой правки фронта/боя
  пересобирать релиз, иначе изменения не видны. Рабочий каталог/проект — `Decart_2027`.
- Фронтенд: `npm run build` (внутри `svelte-check` + vite) → `dist/`. Tauri встраивает его сам.
- Релиз: `cd src-tauri; cargo build --release --features custom-protocol`
  → `Decart_2027\src-tauri\target\release\decart_2027.exe`.
  Релиз без `--features custom-protocol` грузит `http://localhost:1421` (неверно).
- **Порядок при правке фронта:** сначала `npm run build`, потом `cargo build --release`;
  иначе в exe попадёт прошлый `dist`.
- Запускать exe с рабочим каталогом `Decart_2027` — журнал `decart_2027.log` пишется в cwd.
- Dev: `npm run dev` → Vite на `[::1]:1421`. **В обычном браузере работает мок-бэкенд**
  (`src/lib/mock/*`) — интерфейс можно отлаживать с hot-reload, без сборки Rust.

### macOS (Apple Silicon, M1–M4)

- Целевая архитектура — `aarch64-apple-darwin`; отдельная сборка «под M4» не нужна.
- Облачная сборка: `.github/workflows/macos-arm64.yml` (Actions → «macOS (Apple Silicon)»,
  либо тег `v*`) собирает `.app` и `.dmg` на раннере `macos-14`.
- Локально на Mac: `npm ci && npm run tauri:build -- --bundles app,dmg`
  (нужны Xcode Command Line Tools и Rust).
- Подпись, нотаризация и снятие карантина Gatekeeper — `docs/MACOS.md`.

### Debug-профиль

- `cargo build` и `cargo test` в debug **собираются и проходят** (проверено: 1m 33s, 113 тестов;
  exe — `src-tauri\target\debug\decart_2027.exe`).
- **Debug-exe без `--features custom-protocol` грузит фронт с dev-сервера.** Для запуска нужен
  `npm run dev` на `[::1]:1421`, иначе окно пустое. Проверять поведение интерфейса лучше
  релизной сборкой (в неё `dist` встроен).
- **`os error 5` на `build-script-build.exe` — это антивирус, а не Rust.** На этой машине стоит
  Kaspersky Endpoint Security (служба `AVP.KES.14.1`), Windows Defender выключен. KES изредка
  удаляет свежеслинкованный build-script (наблюдалось на `rustversion`: остаются `.d` и `.pdb`,
  а `.exe` нет), после чего cargo запускает несуществующий файл и пишет
  «could not execute process … (never executed): Отказано в доступе».
  - Риск возвращается при чистой пересборке (`cargo clean`, новый крейт с `build.rs`).
  - Обход без прав администратора: `cargo test --release` / `cargo build --release`
    (release-зависимости уже собраны и кэш не трогается).
  - Правильное лечение — исключение в KES на каталог `D:\work\MyAppsRust\Decart_2027\src-tauri\target`
    (заявка админу безопасности; вердикт виден в «Отчётах»/«Карантине» KES или в KSC).
  - Диагностика без KES: если после `error: failed to run custom build command` в
    `target\debug\build\<крейт>-<хеш>\` нет `build-script-build.exe`, но есть `.pdb` — это оно.

## Архитектура

- Бэкенд `src-tauri/src/` (71 файл): `cells.rs` (коммит инлайн-правок/`cell_commit`),
  `calendars.rs` (календари + табличный калькулятор, атомарный флаг `TCALC_FRESH`), `ops.rs`
  (+`services/ops.rs`), `tabs.rs`, `menus.rs`, `db.rs` (`log_ui_note`/`log_ui_error`),
  `calc.rs`, `state.rs` (255 свойств), `commands.rs`, `commands_register.rs`, `compat.rs`,
  `ui_ext.rs`, `store/`, `settings/`, `dx/`.
- Фронт `src/`:
  - `lib/state/store.svelte.ts` — состояние на рунах, `applyPatches`, подписка `state:patch`,
    мост `invoke`/мок;
  - `lib/components/` — `AppMenu`, `Toolbar`, `TabBar`, `OpsTable`, `CalcPad`, `StatusBar`,
    редакторы ячеек `CellDate`/`CellCombo`, `FlagGlyph`, `Field`, `DialogShell`, `confirm-host`;
  - `lib/dialogs/` — окна (операции, свойства, справочники, отчёты, настройки, декларация, фильтры);
  - `lib/components/ui/` — **вендоренные** компоненты shadcn-svelte (`button`, `dialog`,
    `dropdown-menu`, `popover`, `select`, `calendar`, `table`, `tabs`, `tooltip` и др.);
  - `lib/styles/style-vega.css` + `app.css` — палитра «Декарт» и классы `cn-*`/виджеты.
- Контракт моста: команды возвращают только изменённые свойства; запись из UI — `state_set`,
  фоновые — `state:patch`; `take_patches()` отдаёт массив `[key, value]`.

### Сгенерированные файлы — не править руками

`state.rs`, `commands.rs`, `commands_register.rs`, `ui_ext.rs`, `state_types.rs`,
`src/lib/generated/{api.ts,types.ts}`. Регенерировать:
`node tools/gen-state.mjs ../Decart_2026/ui` (источник — Slint-проект `Decart_2026`).
Ручные правки лучше вносить в Slint-источник или через обёртки (например `calendars.rs`
правят на месте, это НЕ сгенерированное).

## Данные и журнал

- База: `%APPDATA%\ru.decart.decart2027\decart_2027.db` (+`-wal`/`-shm`).
- `decart_2027.bak` **затирается при каждом старте** (`VACUUM INTO` в `backup_on_start`) —
  восстановление возможно, только пока bak не перезаписан.
- Журнал `decart_2027.log` (в каталоге запуска) пишется на ошибку и на заметные действия:
  удаление операции (`delete_op`), замена данных (`log_ui_note`).
- Шифрование базы паролем решено не делать: защита — внешний контур (шифрованный том).

## Таблица операций (`OpsTable.svelte`)

- Своя разметка (`div`-строки/ячейки) + `@tanstack/svelte-virtual`; ключ строки — индекс,
  высота 27px, `overscan: 12`. Никакого rc-table/antd — поведение целиком в нашем коде.
- **Один клик** по ячейке — выделение строки (`on_row_selected`), правка не включается.
- **Двойной клик** (или Enter) по редактируемой ячейке:
  - дата → попап `CellDate`: shadcn `Calendar` (locale `ru-RU`) + ручной ввод `ДД.ММ.ГГГГ`,
    кнопка «Сегодня»; выбор дня сразу коммитит;
  - категория / адресат / назначение → попап `CellCombo`: поле с фильтром, список с подсветкой,
    стрелки/Enter/Esc, свободный текст принимается (бэкенд заводит новое значение справочника);
  - содержание, суммы, примечание → инлайн-редактор `input` с коммитом по blur/Enter.
  - нередактируемые колонки (счёт, валюта, рубли, баланс) и метки даблкликом не правятся;
    метки открываются одиночным кликом; у обычных строк-заголовков дата не редактируется
    (кроме «Долг»/«Ссуда»).
- Коммит любой правки — `on_cell_committed {row, col, val}` → `cell_commit`; команда сама
  сбрасывает `opEditRow/opEditCol`, поэтому редакторы не переоткрываются после перезагрузки строк.
- Табличный калькулятор: `on_tcalc_open` грузит исходную сумму в `tcalc_expr`; флаг
  `TCALC_FRESH` в `calendars.rs` делает так, что первая цифра/точка начинает новое число,
  а не дописывает к сумме. Ячейка запоминается при открытии в `TCALC_ROW`/`TCALC_COL`:
  клик по кнопке попапа снимает фокус с поля, blur-коммит сбрасывает `opEditRow/opEditCol`,
  и без этих статик «Применить» писал бы «в никуда». Фронт дополнительно глушит такой blur
  через `muteBlur()` в `OpsTable.svelte` (пауза 500 мс).
- Удаление операции — с подтверждением (`src/lib/confirm.svelte.ts`) и записью в журнал.
- Ширина колонок тянется за ручку в заголовке; горизонтальная прокрутка шапки синхронизирована
  с телом (`syncScroll` ставит `scrollLeft` обёртке `.table-head-wrap`, а не ряду `.table-head`).
- «Рубли» и «Баланс» — всегда в национальной валюте: каждая операция пересчитывается по курсу
  на свою дату (`helpers::rub_rate_opt`), суммы разных валют напрямую не складываются; общий
  баланс статусной строки (`store::ops::all_ops_balance`) считает так же. Если у валюты нет
  ни одной записи курса — ячейки «Рубли»/«Баланс» пустые: «единицу по умолчанию» не подставляем,
  иначе сумма в валюте молча выдавалась бы за рубли один к одному.

## shadcn-svelte: правила обновления

- Компоненты лежат в проекте (`src/lib/components/ui/`), версии фиксируются нами.
- `npx shadcn-svelte add <имя> --overwrite` **перезаписывает зависимости** (например
  `button.svelte`, кастомизированный под классы `cn-*` и `style-vega.css`). Перед обновлением
  делать бэкап `src/lib/components/ui` и возвращать кастомные файлы.
- У стиля `vega` в реестре нет `combobox` — поиск с вводом реализован локально в `CellCombo`.

## Ключевые решения и подводные камни

- `.legacy-solid/` — архив прежнего Solid-UI (React-версии больше нет). На код и поведение
  оттуда не опираемся, эталоном не считаем; удалять — только по решению пользователя.
- `Decart_2026/` — исходник Slint (источник генератора), не переписывать под Svelte.
- Каждое изменение UI/боя → пересборка релиза (см. выше).
- Репозиторий — Git (ветка `main`); удалённый репозиторий на GitHub используется для
  сборки macOS (см. раздел про сборку). История — в коммитах и чатах.

## Тесты

- `cargo test` в `src-tauri` — доменные тесты (store/tests.rs и др.): 113 проходят, 1 ignored.
- Если debug-сборка споткнулась о KES (`os error 5`, см. «Debug-профиль») — гнать
  `cargo test --release`: те же тесты в релизном профиле проходят и не трогают debug-кэш.
