# Decart 2027

Личные финансы «Декарт 98» — порт на **Rust + Tauri 2** с интерфейсом на
**Svelte 5 (руны) + shadcn-svelte + Tailwind 4** и виртуализацией таблицы на
**TanStack Virtual**.

Возможности: таблица операций с инлайн-правкой, счета и закладки (включая группы),
справочники (категории, адресаты, назначения, валюты, метки), детализация операций,
периодические операции, долги и ссуды, отчёты с экспортом (Word/Excel/CSV/HTML/PDF),
налоговая декларация 3-НДФЛ, курсы ЦБ.

## Сборка

Windows (релизная сборка, встраивает интерфейс из `dist`):

```bash
npm ci
npm run build
cd src-tauri && cargo build --release --features custom-protocol
```

Готовый файл: `src-tauri/target/release/decart_2027.exe` (запускать с рабочим каталогом
проекта — рядом пишется журнал).

Dev-режим: `npm run dev` → `http://localhost:1421` (в браузере работает мок-бэкенд).

macOS (Apple Silicon, M1–M4): GitHub Actions — `.github/workflows/macos-arm64.yml`,
подробности в [`docs/MACOS.md`](docs/MACOS.md).

## Данные

База SQLite: `%APPDATA%\ru.decart.decart2027\decart_2027.db` (Windows) или
`~/Library/Application Support/ru.decart.decart2027/` (macOS). Формат файла переносим
между платформами.

## Устройство проекта

Подробности — в [`docs/ARCHITECTURE.md`](docs/ARCHITECTURE.md): слои, контракт
моста, генерируемый код, подводные камни и технический долг.

## Лицензия

GNU General Public License v3.0 или новее (GPL-3.0-or-later), см. [`LICENSE`](LICENSE).
Программа распространяется «как есть», без гарантий.
