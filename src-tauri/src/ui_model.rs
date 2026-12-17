//! Модели окна: список с версией изменения и цвет диаграмм.
//!
//! Доменный код получает списки свойств окна (`ListModel<T>`) и меняет их на
//! месте; версия увеличивается при каждом изменении, по ней слой состояния
//! понимает, что список нужно отправить во фронтенд. Хранилище — общий
//! `Arc<Mutex<Vec<T>>>`: окно живёт в нескольких потоках.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use serde::de::{Deserializer, SeqAccess, Visitor};
use serde::ser::{SerializeSeq, Serializer};
use serde::{Deserialize, Serialize};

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

/// Разделяемый список строк окна с версией изменения.
pub struct ListModel<T> {
    items: Arc<Mutex<Vec<T>>>,
    version: Arc<AtomicU64>,
}

impl<T> Clone for ListModel<T> {
    fn clone(&self) -> Self {
        Self {
            items: self.items.clone(),
            version: self.version.clone(),
        }
    }
}

impl<T> ListModel<T> {
    /// Список из вектора.
    #[allow(clippy::should_implement_trait)]
    pub fn from(items: Vec<T>) -> Self {
        Self::new(items)
    }

    /// Список из вектора.
    pub fn new(items: Vec<T>) -> Self {
        Self {
            items: Arc::new(Mutex::new(items)),
            version: Arc::new(AtomicU64::new(0)),
        }
    }

    /// Пустой список.
    pub fn empty() -> Self {
        Self::new(Vec::new())
    }

    fn lock(&self) -> MutexGuard<'_, Vec<T>> {
        self.items.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Заменяет всё содержимое списка.
    pub fn set_vec(&self, items: Vec<T>) {
        *self.lock() = items;
        self.bump();
    }

    /// Число строк.
    pub fn row_count(&self) -> usize {
        self.lock().len()
    }

    /// Увеличивает версию списка (изменение содержимого).
    fn bump(&self) {
        self.version.fetch_add(1, Ordering::SeqCst);
    }

    /// Текущая версия списка: по ней определяется, изменился ли он.
    pub fn version(&self) -> u64 {
        self.version.load(Ordering::SeqCst)
    }
}

impl<T: Clone> ListModel<T> {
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

    /// Копия содержимого списка.
    pub fn to_vec(&self) -> Vec<T> {
        self.lock().clone()
    }

    /// Итератор по копии содержимого.
    pub fn iter(&self) -> std::vec::IntoIter<T> {
        self.to_vec().into_iter()
    }
}

impl<T> Default for ListModel<T> {
    fn default() -> Self {
        Self::empty()
    }
}

impl<T: PartialEq + Clone> PartialEq for ListModel<T> {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.items, &other.items) || self.to_vec() == other.to_vec()
    }
}

impl<T: std::fmt::Debug + Clone> std::fmt::Debug for ListModel<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.to_vec().iter()).finish()
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for ListModel<T> {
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
        Ok(ListModel::new(items))
    }
}

impl<T: Serialize + Clone> Serialize for ListModel<T> {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let items = self.to_vec();
        let mut seq = s.serialize_seq(Some(items.len()))?;
        for item in &items {
            seq.serialize_element(item)?;
        }
        seq.end()
    }
}
