//! Слой совместимости с API Slint, который использует доменный код.
//!
//! Доменные модули (перенесены из версии на Slint без изменений) обращаются к
//! интерфейсу через узкий набор типов: `SharedString`, `Color`, `ModelRc`,
//! `VecModel` и трейты `Model`/`ComponentHandle`. Здесь они реализованы поверх
//! обычных контейнеров Rust, чтобы бизнес-логику не пришлось переписывать при
//! переходе на Tauri.
//!
//! Модели хранят данные в `Arc<Mutex<Vec<T>>>`: интерфейс Tauri живёт в
//! нескольких потоках, а домен обращается к одной и той же модели и через
//! свойство окна, и через `get_...().set_row_data(...)`. Версия модели
//! увеличивается при каждом изменении — по ней слой состояния понимает, что
//! модель нужно отправить во фронтенд.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use serde::de::{Deserializer, SeqAccess, Visitor};
use serde::ser::{SerializeSeq, Serializer};
use serde::{Deserialize, Serialize};

/// Строка: в Slint это разделяемая строка, здесь — обычный `String`.
pub type SharedString = String;

/// Цвет: используется только в диаграммах отчётов.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Color {
    /// Красный канал.
    pub r: u8,
    /// Зелёный канал.
    pub g: u8,
    /// Синий канал.
    pub b: u8,
    /// Альфа-канал (255 — непрозрачный).
    pub a: u8,
}

impl Color {
    /// Цвет из компонентов RGB, непрозрачный.
    pub fn from_rgb_u8(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Цвет из компонентов ARGB.
    pub fn from_argb_u8(a: u8, r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Красный канал.
    pub fn red(&self) -> u8 {
        self.r
    }

    /// Зелёный канал.
    pub fn green(&self) -> u8 {
        self.g
    }

    /// Синий канал.
    pub fn blue(&self) -> u8 {
        self.b
    }

    /// Альфа-канал.
    pub fn alpha(&self) -> u8 {
        self.a
    }

    /// CSS-представление `#rrggbb` (или `#rrggbbaa` при прозрачности).
    pub fn to_css(&self) -> String {
        if self.a == 255 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
        }
    }
}

impl Serialize for Color {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_css())
    }
}

/// Модель-список поверх `Vec<T>` с версией изменения.
pub struct VecModel<T> {
    items: Mutex<Vec<T>>,
    version: AtomicU64,
}

impl<T> VecModel<T> {
    /// Модель из вектора (аналог `slint::VecModel::from`).
    #[allow(clippy::should_implement_trait)]
    pub fn from(items: Vec<T>) -> Arc<Self> {
        Self::new(items)
    }

    /// Модель из вектора.
    pub fn new(items: Vec<T>) -> Arc<Self> {
        Arc::new(Self { items: Mutex::new(items), version: AtomicU64::new(0) })
    }

    fn lock(&self) -> MutexGuard<'_, Vec<T>> {
        self.items.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Заменяет всё содержимое модели.
    pub fn set_vec(&self, items: Vec<T>) {
        *self.lock() = items;
        self.bump();
    }

    /// Число строк.
    pub fn row_count(&self) -> usize {
        self.lock().len()
    }

    /// Увеличивает версию модели (изменение содержимого).
    fn bump(&self) {
        self.version.fetch_add(1, Ordering::SeqCst);
    }

    /// Текущая версия модели: по ней определяется, изменилась ли она.
    pub fn version(&self) -> u64 {
        self.version.load(Ordering::SeqCst)
    }
}

impl<T: Clone> VecModel<T> {
    /// Строка по индексу.
    pub fn row_data(&self, row: usize) -> Option<T> {
        self.lock().get(row).cloned()
    }

    /// Заменяет строку по индексу.
    pub fn set_row_data(&self, row: usize, data: T) {
        if let Some(slot) = self.lock().get_mut(row) {
            *slot = data;
            self.bump();
        }
    }

    /// Добавляет строку в конец.
    pub fn push_row(&self, data: T) {
        self.lock().push(data);
        self.bump();
    }

    /// Удаляет строку по индексу.
    pub fn remove(&self, row: usize) -> Option<T> {
        let mut items = self.lock();
        if row < items.len() {
            let v = items.remove(row);
            self.bump();
            Some(v)
        } else {
            None
        }
    }

    /// Копия содержимого модели.
    pub fn to_vec(&self) -> Vec<T> {
        self.lock().clone()
    }

    /// Итератор по копии содержимого.
    pub fn iter(&self) -> std::vec::IntoIter<T> {
        self.to_vec().into_iter()
    }
}

/// Разделяемая модель-список (аналог `slint::ModelRc`).
pub struct ModelRc<T> {
    inner: Arc<VecModel<T>>,
}

impl<T> Clone for ModelRc<T> {
    fn clone(&self) -> Self {
        Self { inner: self.inner.clone() }
    }
}

impl<T> ModelRc<T> {
    /// Модель из `VecModel`.
    pub fn new(inner: Arc<VecModel<T>>) -> Self {
        Self { inner }
    }

    /// Пустая модель.
    pub fn empty() -> Self {
        Self::new(VecModel::new(Vec::new()))
    }

    /// Число строк.
    pub fn row_count(&self) -> usize {
        self.inner.row_count()
    }

    /// Версия модели: меняется при любом изменении содержимого.
    pub fn version(&self) -> u64 {
        self.inner.version()
    }

    /// Внутренняя модель (для сравнения и записи).
    pub fn model(&self) -> &Arc<VecModel<T>> {
        &self.inner
    }
}

impl<T: Clone> ModelRc<T> {
    /// Строка по индексу.
    pub fn row_data(&self, row: usize) -> Option<T> {
        self.inner.row_data(row)
    }

    /// Заменяет строку по индексу (меняет общее содержимое модели).
    pub fn set_row_data(&self, row: usize, data: T) {
        self.inner.set_row_data(row, data);
    }

    /// Копия содержимого.
    pub fn to_vec(&self) -> Vec<T> {
        self.inner.to_vec()
    }

    /// Итератор по копии содержимого (аналог `Model::iter`).
    pub fn iter(&self) -> std::vec::IntoIter<T> {
        self.to_vec().into_iter()
    }
}

impl<T> Default for ModelRc<T> {
    fn default() -> Self {
        Self::empty()
    }
}

impl<T: PartialEq + Clone> PartialEq for ModelRc<T> {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner) || self.inner.to_vec() == other.inner.to_vec()
    }
}

impl<T: std::fmt::Debug + Clone> std::fmt::Debug for ModelRc<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.inner.to_vec().iter()).finish()
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for ModelRc<T> {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct SeqVisitor<T>(std::marker::PhantomData<T>);
        impl<'de, T: Deserialize<'de>> Visitor<'de> for SeqVisitor<T> {
            type Value = Vec<T>;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("массив элементов")
            }
            fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
                let mut items = Vec::new();
                while let Some(item) = seq.next_element::<T>()? {
                    items.push(item);
                }
                Ok(items)
            }
        }
        let items = d.deserialize_seq(SeqVisitor(std::marker::PhantomData))?;
        Ok(ModelRc::new(VecModel::new(items)))
    }
}

impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        let hex = text.trim_start_matches('#');
        let parse = |range: std::ops::Range<usize>| -> u8 {
            u8::from_str_radix(hex.get(range).unwrap_or("00"), 16).unwrap_or(0)
        };
        Ok(Self {
            r: parse(0..2),
            g: parse(2..4),
            b: parse(4..6),
            a: if hex.len() >= 8 { parse(6..8) } else { 255 },
        })
    }
}

impl<T: Serialize + Clone> Serialize for ModelRc<T> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let items = self.inner.to_vec();
        let mut seq = s.serialize_seq(Some(items.len()))?;
        for item in &items {
            seq.serialize_element(item)?;
        }
        seq.end()
    }
}

/// Трейт модели: домен импортирует его как `slint::Model`.
pub trait Model {
    /// Тип строки.
    type Data;
    /// Число строк.
    fn row_count(&self) -> usize;
}

impl<T> Model for ModelRc<T> {
    type Data = T;
    fn row_count(&self) -> usize {
        ModelRc::row_count(self)
    }
}

impl<T> Model for VecModel<T> {
    type Data = T;
    fn row_count(&self) -> usize {
        VecModel::row_count(self)
    }
}

/// Трейт компонента: домен использует `clone_strong` в макросе привязки.
pub trait ComponentHandle: Clone {
    /// «Сильная» копия компонента.
    fn clone_strong(&self) -> Self {
        self.clone()
    }
}

impl<T: Clone> ComponentHandle for T {}
