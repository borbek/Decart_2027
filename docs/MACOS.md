# Сборка под macOS (Apple Silicon, M1–M4)

Бинарник `aarch64-apple-darwin` запускается на любом чипе Apple Silicon (M1, M2, M3,
M4) — отдельная сборка «под M4» не нужна. Intel-маки не поддерживаются.

Есть два пути: облачная сборка через GitHub Actions (ничего не нужно, кроме пуша в
репозиторий) и локальная сборка на самом Mac.

---

## 1. GitHub Actions (рекомендуется)

Файл workflow: `.github/workflows/macos-arm64.yml`.

Что делает: на раннере `macos-14` (это уже Apple Silicon) ставит Node.js 22 и Rust,
выполняет `npm ci`, собирает бандл `app` + `dmg` под `aarch64-apple-darwin` и
выкладывает артефакты.

### Подготовка репозитория (один раз)

```bash
git remote add origin https://github.com/<ЛОГИН>/<РЕПОЗИТОРИЙ>.git
git push -u origin main
```

(Репозиторий уже инициализирован локально, `.gitignore` настроен: `node_modules`,
`dist`, `src-tauri/target` и база/журналы в Git не попадают.)

### Запуск сборки

- вручную: GitHub → вкладка **Actions** → **macOS (Apple Silicon)** → **Run workflow**;
- или пушем тега: `git tag v0.1.0 && git push origin v0.1.0`.

### Результат

В завершённом запуске, раздел **Artifacts**:

| Артефакт | Содержимое |
|---|---|
| `decart-2027-macos-arm64-dmg` | `Decart 2027_0.1.0_aarch64.dmg` — установщик |
| `decart-2027-macos-arm64-app` | `Decart-2027-macos-arm64.zip` — готовый `.app` |

Установка: открыть DMG, перетащить «Decart 2027» в «Программы».

### Первый запуск без подписи

Сборка не подписана и не нотаризована, поэтому Gatekeeper её блокирует. Варианты:

- правый клик по приложению → **Открыть** → **Открыть**;
- либо в терминале: `xattr -dr com.apple.quarantine "/Applications/Decart 2027.app"`;
- либо «Системные настройки → Конфиденциальность и безопасность → Всё равно открыть».

---

## 2. Локальная сборка на Mac

Требования:

- macOS с Xcode Command Line Tools: `xcode-select --install`;
- Node.js 20+;
- Rust: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`.

Сборка:

```bash
npm ci
npm run tauri:build -- --bundles app,dmg
```

Результат:

- `src-tauri/target/release/bundle/macos/Decart 2027.app`
- `src-tauri/target/release/bundle/dmg/Decart 2027_0.1.0_aarch64.dmg`

Запуск из терминала для отладки:

```bash
open "src-tauri/target/release/bundle/macos/Decart 2027.app"
```

---

## Данные приложения на macOS

`~/Library/Application Support/ru.decart.decart2027/` — там `decart_2027.db`,
журнал `decart_2027.log` и резервная копия `decart_2027.bak`. Каталог совпадает по
смыслу с `%APPDATA%\ru.decart.decart2027` на Windows; файл базы переносим между
платформами как есть.

---

## Подпись и нотаризация (по желанию)

Tauri подписывает сборку, если заданы переменные окружения (в workflow — через
секреты репозитория):

- `APPLE_CERTIFICATE` — сертификат Developer ID Application (base64, .p12);
- `APPLE_CERTIFICATE_PASSWORD` — пароль сертификата;
- `APPLE_SIGNING_IDENTITY` — например `Developer ID Application: Имя (TEAMID)`;
- `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` — для нотаризации.

Без них приложение остаётся неподписанным — для личного использования этого
достаточно (см. раздел про Gatekeeper).
