#!/usr/bin/env node
// Генератор слоя состояния Decart 2027.
//
// Читает объявления из исходного интерфейса Decart 2026 (файлы .slint) и
// обработчики сигналов (src/ui_bindings/*.rs), после чего создаёт:
//
//   src-tauri/src/state_types.rs  — структуры данных интерфейса (serde);
//   src-tauri/src/state.rs        — структура MainWindow: свойства окна;
//   src-tauri/src/commands.rs     — команды Tauri (по одной на сигнал);
//   src/generated/types.ts        — те же типы для фронтенда;
//   src/generated/api.ts          — типизированные вызовы команд.
//
// Запуск:  node tools/gen-state.mjs [путь к каталогу ui старого проекта]

import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(here, '..');
const oldRoot = path.resolve(root, '..', 'Decart_2026');
const uiDir = process.argv[2] ? path.resolve(process.argv[2]) : path.join(oldRoot, 'ui');
const bindingsDir = path.join(oldRoot, 'src', 'ui_bindings');

const read = (p) => fs.readFileSync(p, 'utf8');
const camel = (s) => s.replace(/-([a-z0-9])/g, (_, c) => c.toUpperCase());
const snake = (s) => s.replace(/-/g, '_');
const pascal = (s) => s.replace(/(^|-)([a-z0-9])/g, (_, __, c) => c.toUpperCase());

// ---------------------------------------------------------------------------
// Разбор типов и значений
// ---------------------------------------------------------------------------

const PRIMITIVES = {
  int: 'i32',
  float: 'f32',
  length: 'f32',
  string: 'SharedString',
  bool: 'bool',
  color: 'Color',
};

const TS_PRIMITIVES = {
  int: 'number',
  float: 'number',
  length: 'number',
  string: 'string',
  bool: 'boolean',
  color: 'string',
};

function parseType(text) {
  const t = text.trim();
  const arr = t.match(/^\[(.+)\]$/);
  if (arr) return { kind: 'array', of: parseType(arr[1]) };
  if (PRIMITIVES[t]) return { kind: 'prim', name: t };
  return { kind: 'struct', name: t };
}

function rustType(type) {
  if (type.kind === 'array') return `ModelRc<${rustType(type.of)}>`;
  if (type.kind === 'prim') return PRIMITIVES[type.name];
  return type.name;
}

function tsType(type) {
  if (type.kind === 'array') return `${tsType(type.of)}[]`;
  if (type.kind === 'prim') return TS_PRIMITIVES[type.name];
  return type.name;
}

// Разбивает строку по запятым верхнего уровня, не трогая строки и скобки.
function splitTop(text, sep = ',') {
  const out = [];
  let cur = '';
  let depth = 0;
  let quote = null;
  for (let i = 0; i < text.length; i += 1) {
    const ch = text[i];
    if (quote) {
      cur += ch;
      if (ch === '\\') {
        cur += text[i + 1] ?? '';
        i += 1;
      } else if (ch === quote) {
        quote = null;
      }
      continue;
    }
    if (ch === '"' || ch === "'") {
      quote = ch;
      cur += ch;
      continue;
    }
    if (ch === '[' || ch === '{' || ch === '(') depth += 1;
    if (ch === ']' || ch === '}' || ch === ')') depth -= 1;
    if (ch === sep && depth === 0) {
      out.push(cur);
      cur = '';
      continue;
    }
    cur += ch;
  }
  if (cur.trim()) out.push(cur);
  return out.map((s) => s.trim()).filter(Boolean);
}

function rustLiteral(type, text) {
  const t = text.trim();
  if (type.kind === 'array') {
    const inner = t.replace(/^\[/, '').replace(/\]$/, '');
    const items = splitTop(inner).map((item) => rustLiteral(type.of, item));
    if (!items.length) return 'ModelRc::empty()';
    return `ModelRc::new(VecModel::new(vec![${items.join(', ')}]))`;
  }
  if (type.kind === 'struct') {
    return rustStructLiteral(type.name, t);
  }
  switch (type.name) {
    case 'int':
      return String(parseInt(t, 10) || 0);
    case 'float':
    case 'length': {
      const v = Number(t);
      return Number.isFinite(v) ? (Number.isInteger(v) ? `${v}.0` : String(v)) : '0.0';
    }
    case 'bool':
      return t === 'true' ? 'true' : 'false';
    case 'string':
      return t === '""' || t === '' ? 'SharedString::new()' : `${t}.to_string()`;
    case 'color':
      return 'Color::default()';
    default:
      return 'Default::default()';
  }
}

function rustStructLiteral(name, text) {
  const def = structs.get(name);
  const inner = text.trim().replace(/^\{/, '').replace(/\}$/, '');
  const given = new Map();
  for (const part of splitTop(inner)) {
    const m = part.match(/^([a-zA-Z0-9-]+)\s*:\s*([\s\S]+)$/);
    if (m) given.set(m[1], m[2]);
  }
  const fields = def.fields.map((f) => {
    const value = given.has(f.name) ? given.get(f.name) : f.defaultText;
    const expr = value != null ? rustLiteral(f.type, value) : 'Default::default()';
    return `${snake(f.name)}: ${expr}`;
  });
  return `${name} { ${fields.join(', ')} }`;
}

function tsLiteral(type, text) {
  const t = text.trim();
  if (type.kind === 'array') {
    const inner = t.replace(/^\[/, '').replace(/\]$/, '');
    return `[${splitTop(inner).map((i) => tsLiteral(type.of, i)).join(', ')}]`;
  }
  if (type.kind === 'struct') {
    const def = structs.get(type.name);
    const inner = t.replace(/^\{/, '').replace(/\}$/, '');
    const given = new Map();
    for (const part of splitTop(inner)) {
      const m = part.match(/^([a-zA-Z0-9-]+)\s*:\s*([\s\S]+)$/);
      if (m) given.set(m[1], m[2]);
    }
    const fields = def.fields.map((f) => {
      const value = given.has(f.name) ? given.get(f.name) : f.defaultText;
      const expr = value != null ? tsLiteral(f.type, value) : tsDefault(f.type);
      return `${camel(f.name)}: ${expr}`;
    });
    return `{ ${fields.join(', ')} }`;
  }
  if (type.name === 'string') return t === '""' ? '""' : t;
  if (type.name === 'bool') return t === 'true' ? 'true' : 'false';
  if (type.name === 'color') return '""';
  return String(Number(t) || 0);
}

function tsDefault(type) {
  if (type.kind === 'array') return '[]';
  if (type.kind === 'struct') {
    const def = structs.get(type.name);
    const fields = def.fields.map((f) => `${camel(f.name)}: ${f.defaultText != null ? tsLiteral(f.type, f.defaultText) : tsDefault(f.type)}`);
    return `{ ${fields.join(', ')} }`;
  }
  switch (type.name) {
    case 'string':
    case 'color':
      return '""';
    case 'bool':
      return 'false';
    default:
      return '0';
  }
}

// ---------------------------------------------------------------------------
// Разбор .slint
// ---------------------------------------------------------------------------

const structs = new Map();

function parseStructs(text) {
  const re = /export\s+struct\s+([A-Za-z0-9_]+)\s*\{([\s\S]*?)\n\}/g;
  const found = [];
  let m;
  while ((m = re.exec(text))) found.push({ name: m[1], body: m[2] });
  // Сначала регистрируем имена, чтобы значения по умолчанию могли ссылаться
  // на структуры, объявленные ниже.
  for (const { name } of found) structs.set(name, { name, fields: [] });
  for (const { name, body } of found) {
    const fields = [];
    for (const raw of splitTop(stripComments(body))) {
      const fm = raw.match(/^([a-zA-Z0-9-]+)\s*:\s*([^=]+?)\s*(?:=\s*([\s\S]+))?$/);
      if (!fm) continue;
      fields.push({ name: fm[1], type: parseType(fm[2]), defaultText: fm[3]?.trim() ?? null });
    }
    structs.set(name, { name, fields });
  }
}

function stripComments(text) {
  return text
    .split('\n')
    .map((line) => {
      let quote = false;
      for (let i = 0; i < line.length; i += 1) {
        const ch = line[i];
        if (ch === '"' && line[i - 1] !== '\\') quote = !quote;
        if (!quote && ch === '/' && line[i + 1] === '/') return line.slice(0, i);
      }
      return line;
    })
    .join('\n');
}

function parseProps(text) {
  const props = [];
  const lines = text.split('\n');
  for (const line of lines) {
    const m = line.match(/^\s*(?:in-out|in|out)\s+property\s+<([^>]+)>\s+([a-zA-Z0-9_-]+)\s*(?::\s*([^;]+))?;/);
    if (!m) continue;
    props.push({ type: parseType(m[1]), name: m[2], defaultText: m[3]?.trim() ?? null });
  }
  return props;
}

function parseCallbacks(text) {
  const list = [];
  for (const line of text.split('\n')) {
    const m = line.match(/^\s*callback\s+([a-zA-Z0-9-]+)\s*(?:\(([^)]*)\))?\s*;/);
    if (!m) continue;
    const args = m[2] ? m[2].split(',').map((s) => s.trim()).filter(Boolean) : [];
    list.push({ name: m[1], args: args.map(parseType) });
  }
  return list;
}

// ---------------------------------------------------------------------------
// Разбор обработчиков (bind!) и перенос их тел в команды
// ---------------------------------------------------------------------------

function scanRust(text, from) {
  let i = from;
  let depth = 0;
  let quote = null;
  for (; i < text.length; i += 1) {
    const ch = text[i];
    if (quote) {
      if (ch === '\\') i += 1;
      else if (ch === quote) quote = null;
      continue;
    }
    if (ch === '"') {
      quote = '"';
      continue;
    }
    if (ch === '/' && text[i + 1] === '/') {
      const nl = text.indexOf('\n', i);
      i = nl === -1 ? text.length : nl;
      continue;
    }
    if (ch === '/' && text[i + 1] === '*') {
      const end = text.indexOf('*/', i + 2);
      i = end === -1 ? text.length : end + 1;
      continue;
    }
    if (ch === '{') depth += 1;
    else if (ch === '}') {
      depth -= 1;
      if (depth === 0) return i;
    }
  }
  throw new Error('не найден конец тела обработчика');
}

function parseBindings(text) {
  const out = [];
  const re = /bind!\(\s*ui\s*,\s*(on_[a-z0-9_]+)\s*,\s*ui_\s*,\s*/g;
  let m;
  while ((m = re.exec(text))) {
    const name = m[1];
    let i = re.lastIndex;
    let args = [];
    if (text.startsWith('||', i)) {
      i += 2;
    } else if (text[i] === '|') {
      const end = text.indexOf('|', i + 1);
      args = text.slice(i + 1, end).split(',').map((s) => s.trim()).filter(Boolean);
      i = end + 1;
    }
    while (/\s/.test(text[i])) i += 1;
    if (text[i] !== '{') throw new Error(`ожидалось тело обработчика ${name}`);
    const end = scanRust(text, i);
    const body = text.slice(i + 1, end).trim();
    out.push({ name, args, body });
    re.lastIndex = end + 1;
  }
  return out;
}

// ---------------------------------------------------------------------------
// Генерация
// ---------------------------------------------------------------------------

const typesSrc = read(path.join(uiDir, 'types.slint'));
parseStructs(typesSrc);

const mainSrc = read(path.join(uiDir, 'main.slint'));
const props = parseProps(mainSrc);
const callbacks = parseCallbacks(mainSrc);

const bindingFiles = fs.readdirSync(bindingsDir).filter((f) => f.endsWith('.rs') && f !== 'mod.rs');
const groups = bindingFiles.map((file) => {
  const text = read(path.join(bindingsDir, file));
  const imports = [];
  for (const line of text.split('\n')) {
    const t = line.trim();
    if (!t.startsWith('use ')) continue;
    if (t.includes('super::bind')) continue;
    imports.push(t);
  }
  const modName = `cmd_${file.replace(/\.rs$/, '')}`;
  return { file, modName, imports, bindings: parseBindings(text) };
});
const bindings = groups.flatMap((g) => g.bindings);

const callbackByName = new Map(callbacks.map((c) => ['on_' + c.name.replace(/-/g, '_'), c]));

// --- state_types.rs ---
{
  const lines = [
    '//! Типы данных интерфейса. Файл создан генератором tools/gen-state.mjs',
    '//! из объявлений ui/types.slint и ui/main.slint.',
    '',
    'use crate::compat::{Color, ModelRc, SharedString};',
    '',
  ];
  for (const st of structs.values()) {
    lines.push('#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]');
    lines.push('#[serde(rename_all = "camelCase", default)]');
    lines.push(`pub struct ${st.name} {`);
    for (const f of st.fields) {
      lines.push(`    /// Поле \`${f.name}\` из описания интерфейса.`);
      lines.push(`    pub ${snake(f.name)}: ${rustType(f.type)},`);
    }
    lines.push('}');
    lines.push('');
  }
  fs.mkdirSync(path.join(root, 'src-tauri', 'src'), { recursive: true });
  fs.writeFileSync(path.join(root, 'src-tauri', 'src', 'state_types.rs'), lines.join('\n'));
}

// --- state.rs ---
{
  const fields = props.map((p) => `    ${snake(p.name)}: ${rustType(p.type)},`);
  const ctor = props.map((p) => {
    const expr = p.defaultText != null ? rustLiteral(p.type, p.defaultText) : rustDefault(p.type);
    return `            ${snake(p.name)}: ${expr},`;
  });
  const getters = props.map((p) => {
    const name = snake(p.name);
    const ty = rustType(p.type);
    return `    /// Свойство \`${p.name}\`.\n    pub fn get_${name}(&self) -> ${ty} {\n        self.lock().${name}.clone()\n    }`;
  });
  const setters = props.map((p) => {
    const name = snake(p.name);
    const ty = rustType(p.type);
    const key = camel(p.name);
    return [
      `    /// Свойство \`${p.name}\`.`,
      `    pub fn set_${name}(&self, value: ${ty}) {`,
      '        {',
      '            let mut data = self.lock();',
      `            if data.${name} == value {`,
      '                return;',
      '            }',
      `            data.${name} = value;`,
      '        }',
      `        self.mark("${key}");`,
      '    }',
    ].join('\n');
  });
  const arms = props.map((p) => {
    const name = snake(p.name);
    const key = camel(p.name);
    return `            "${key}" => serde_json::to_value(self.get_${name}()).ok(),`;
  });
  const patchArms = props.map((p) => {
    const name = snake(p.name);
    const key = camel(p.name);
    const ty = rustType(p.type);
    return [
      '            "' + key + '" => match serde_json::from_value::<' + ty + '>(value.clone()) {',
      '                Ok(v) => {',
      '                    self.set_' + name + '(v);',
      '                    true',
      '                }',
      '                Err(_) => false,',
      '            },',
    ].join('\n');
  });
  const modelProps = props.filter((p) => p.type.kind === 'array');
  const modelPairs = modelProps
    .map((p) => {
      const name = snake(p.name);
      return `            ("${camel(p.name)}", self.get_${name}().version()),`;
    })
    .join('\n');

  const out = `//! Состояние окна программы. Файл создан генератором tools/gen-state.mjs
//! из объявлений ui/main.slint (${props.length} свойств).
//!
//! Повторяет модель свойств Slint: доменный код читает и пишет свойства через
//! \`get_*\`/\`set_*\`, а слой Tauri забирает изменившееся (\`take_patches\`) и
//! отправляет во фронтенд. Так бизнес-логика не зависит от способа отрисовки.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard};

use serde_json::{Map, Value};

use crate::compat::{Color, ModelRc, SharedString, VecModel};
use crate::state_types::*;

/// Свойства окна.
struct Data {
${fields.join('\n')}
}

/// Окно программы: разделяемое состояние свойств.
#[derive(Clone)]
pub struct MainWindow {
    data: Arc<Mutex<Data>>,
    dirty: Arc<Mutex<HashSet<&'static str>>>,
    last_models: Arc<Mutex<Vec<(&'static str, u64)>>>,
}

impl Default for MainWindow {
    fn default() -> Self {
        Self::new()
    }
}

impl MainWindow {
    /// Создаёт окно со значениями по умолчанию (как \`MainWindow::new()\` в Slint).
    pub fn new() -> Self {
        let data = Data {
${ctor.join('\n')}
        };
        Self {
            data: Arc::new(Mutex::new(data)),
            dirty: Arc::new(Mutex::new(HashSet::new())),
            last_models: Arc::new(Mutex::new(Vec::new())),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Data> {
        self.data.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn mark(&self, key: &'static str) {
        self.dirty.lock().unwrap_or_else(|e| e.into_inner()).insert(key);
    }

${getters.join('\n\n')}

${setters.join('\n\n')}

    /// JSON-значение одного свойства по ключу фронтенда.
    fn serialize_prop(&self, key: &str) -> Option<Value> {
        match key {
${arms.join('\n')}
            _ => None,
        }
    }

    /// Записывает свойство из JSON-патча фронтенда (черновики диалогов,
    /// индексы комбобоксов, параметры вида). Возвращает true при успехе.
    pub fn apply_patch(&self, key: &str, value: &Value) -> bool {
        match key {
${patchArms.join('\n')}
            _ => false,
        }
    }

    /// Текущие версии моделей-списков.
    fn model_versions(&self) -> Vec<(&'static str, u64)> {
        vec![
${modelPairs}
        ]
    }

    /// Полное состояние окна (первая загрузка фронтенда).
    pub fn full_state(&self) -> Value {
        let mut map = Map::new();
        for key in PROP_KEYS {
            if let Some(value) = self.serialize_prop(key) {
                map.insert((*key).to_string(), value);
            }
        }
        self.remember_models();
        Value::Object(map)
    }

    /// Изменившиеся с прошлого вызова свойства.
    pub fn take_patches(&self) -> Value {
        let mut map = Map::new();
        let keys: Vec<&'static str> = {
            let mut dirty = self.dirty.lock().unwrap_or_else(|e| e.into_inner());
            dirty.drain().collect()
        };
        for key in keys {
            if let Some(value) = self.serialize_prop(key) {
                map.insert(key.to_string(), value);
            }
        }
        for (key, version) in self.model_versions() {
            let changed = {
                let last = self.last_models.lock().unwrap_or_else(|e| e.into_inner());
                !last.iter().any(|(k, v)| *k == key && *v == version)
            };
            if changed {
                if let Some(value) = self.serialize_prop(key) {
                    map.insert(key.to_string(), value);
                }
            }
        }
        self.remember_models();
        Value::Object(map)
    }

    fn remember_models(&self) {
        let current = self.model_versions();
        let mut last = self.last_models.lock().unwrap_or_else(|e| e.into_inner());
        *last = current;
    }
}

/// Ключи всех свойств в порядке объявления во фронтенде.
pub const PROP_KEYS: &[&str] = &[
${props.map((p) => `    "${camel(p.name)}",`).join('\n')}
];
`;
  fs.writeFileSync(path.join(root, 'src-tauri', 'src', 'state.rs'), out);

  // Проверка на дубли ключей после camelCase.
  const seen = new Set();
  for (const p of props) {
    const k = camel(p.name);
    if (seen.has(k)) console.warn('дубль свойства:', k);
    seen.add(k);
  }
}

function rustDefault(type) {
  if (type.kind === 'array') return 'ModelRc::empty()';
  if (type.kind === 'struct') return `${type.name}::default()`;
  switch (type.name) {
    case 'string':
      return 'SharedString::new()';
    case 'bool':
      return 'false';
    case 'float':
    case 'length':
      return '0.0';
    case 'color':
      return 'Color::default()';
    default:
      return '0';
  }
}

// --- commands.rs ---
const entries = [];
for (const g of groups) {
  const used = new Map();
  for (const b of g.bindings) {
    const cb = callbackByName.get(b.name);
    if (!cb) {
      console.warn('нет объявления callback для', b.name);
      continue;
    }
    if (cb.args.length !== b.args.length) {
      console.warn(`число аргументов не совпало: ${b.name} (${cb.args.length} / ${b.args.length})`);
    }
    const count = used.get(b.name) ?? 0;
    used.set(b.name, count + 1);
    const fnName = count > 0 ? `${b.name}_${count + 1}` : b.name;
    entries.push({ ...b, cb, fnName, modName: g.modName });
  }
}

// Убирает повторные имена в списке import-ов одного модуля: импорт одного и
// того же имени дважды — ошибка компиляции.
function dedupeImports(imports) {
  const seen = new Set();
  const out = [];
  for (const line of imports) {
    const braces = line.match(/^use\s+(.*?)::\{(.*)\};$/);
    if (braces) {
      const items = braces[2].split(',').map((s) => s.trim()).filter(Boolean);
      const keep = items.filter((it) => {
        const name = (it.split(' as ').pop() ?? it).trim();
        if (seen.has(name)) return false;
        seen.add(name);
        return true;
      });
      if (keep.length) out.push(`use ${braces[1]}::{ ${keep.join(', ')} };`);
      continue;
    }
    const single = line.match(/^use\s+([\s\S]+);$/);
    if (single) {
      const name = (single[1].split('::').pop() ?? '').split(' as ').pop().trim();
      if (name === '*') {
        out.push(line);
        continue;
      }
      if (seen.has(name)) continue;
      seen.add(name);
      out.push(line);
    }
  }
  return out;
}

const modules = groups.map((g) => {
  const fns = entries
    .filter((e) => e.modName === g.modName)
    .map((b) => {
      const cb = b.cb;
      const args = cb.args.map((type, i) => ({ name: b.args[i] ?? `arg${i}`, ty: rustType(type) }));
      const params = args.map((a) => `${a.name}: ${a.ty}`).join(', ');
      return [
        `        /// Сигнал интерфейса \`${cb.name.replace(/-/g, ' ')}\`.`,
        '        #[tauri::command]',
        `        pub fn ${b.fnName}(state: tauri::State<'_, crate::AppState>${params ? `, ${params}` : ''}) -> Result<Value, String> {`,
        '            let ui_ = state.ui();',
        '            {',
        '                let ui_ = ui_.clone();',
        '                (|| {',
        ...b.body.split('\n').map((line) => (line.trim() ? `                    ${line}` : '')),
        '                })();',
        '            }',
        '            Ok(ui_.take_patches())',
        '        }',
      ].join('\n');
    });
  return [
    `/// Команды модуля \`${g.file}\`.`,
    `pub mod ${g.modName} {`,
    '    #![allow(unused_variables, unused_imports)]',
    '    use super::*;',
    ...dedupeImports(g.imports).map((l) => `    ${l}`),
    '',
    ...fns,
    '}',
  ].join('\n');
});

const out = `//! Команды интерфейса. Файл создан генератором tools/gen-state.mjs
//! из обработчиков src/ui_bindings/*.rs (${entries.length} сигналов).
//!
//! Каждая команда повторяет прежний обработчик Slint один к одному и
//! возвращает только изменившиеся свойства окна — фронтенд накладывает их на
//! своё состояние. Модули повторяют разбиение прежнего слоя привязок.

#![allow(unused_variables, unused_imports)]

use serde_json::Value;

use crate::compat::*;
use crate::state_types::*;

${modules.join('\n\n')}
`;
fs.writeFileSync(path.join(root, 'src-tauri', 'src', 'commands.rs'), out);

const names = entries.map((e) => `crate::commands::${e.modName}::${e.fnName}`);
fs.writeFileSync(
  path.join(root, 'src-tauri', 'src', 'commands_register.rs'),
  `//! Регистрация команд (создан генератором tools/gen-state.mjs).
#[macro_export]
macro_rules! register_commands {
    () => {
        tauri::generate_handler![
            state_full,
            state_set,
            ${names.join(',\n            ')}
        ]
    };
}
`,
);


// --- TS-типы ---
{
  const lines = [
    '// Типы интерфейса Decart 2027.',
    '// Файл создан генератором tools/gen-state.mjs из ui/types.slint и ui/main.slint.',
    '',
  ];
  for (const st of structs.values()) {
    lines.push(`export interface ${st.name} {`);
    for (const f of st.fields) lines.push(`  ${camel(f.name)}: ${tsType(f.type)};`);
    lines.push('}');
    lines.push('');
  }
  lines.push('export interface AppState {');
  for (const p of props) lines.push(`  ${camel(p.name)}: ${tsType(p.type)};`);
  lines.push('}');
  lines.push('');
  lines.push('export type Patches = Partial<AppState>;');
  lines.push('');
  fs.mkdirSync(path.join(root, 'src', 'generated'), { recursive: true });
  fs.writeFileSync(path.join(root, 'src', 'generated', 'types.ts'), lines.join('\n'));

  // значения по умолчанию для инициализации стора
  const defaults = props.map((p) => {
    const expr = p.defaultText != null ? tsLiteral(p.type, p.defaultText) : tsDefault(p.type);
    return `  ${camel(p.name)}: ${expr},`;
  });
  const apiLines = [
    "import { invoke } from '@tauri-apps/api/core';",
    "import type { AppState, Patches } from './types';",
    '',
    '/** Полное состояние окна при запуске. */',
    "export const loadState = () => invoke<AppState>('state_full');",
    '',
    '/** Вызов сигнала интерфейса: возвращает изменившиеся свойства. */',
    'export function send<P extends object>(name: string, args?: P): Promise<Patches> {',
    '  return invoke<Patches>(name, args as Record<string, unknown> | undefined);',
    '}',
    '',
    '/** Типизированные обёртки сигналов. */',
    'export const api = {',
  ];
  for (const b of entries) {
    const cb = b.cb;
    const argsSig = cb.args.map((type, i) => `${b.args[i] ?? `arg${i}`}: ${tsType(type)}`).join(', ');
    const obj = cb.args.map((_t, i) => `${b.args[i] ?? `arg${i}`}`).join(', ');
    const call = obj ? `{ ${obj} }` : '';
    apiLines.push(`  ${b.fnName}: (${argsSig}) => send('${b.fnName}'${call ? `, ${call}` : ''}),`);
  }
  apiLines.push('};');
  apiLines.push('');
  apiLines.push('/** Начальные значения свойств окна. */');
  apiLines.push('export const initialState: AppState = {');
  apiLines.push(...defaults);
  apiLines.push('};');
  fs.writeFileSync(path.join(root, 'src', 'generated', 'api.ts'), apiLines.join('\n'));
}

console.log(`структур: ${structs.size}, свойств: ${props.length}, сигналов: ${bindings.length}`);
