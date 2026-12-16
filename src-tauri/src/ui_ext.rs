//! Расширения окна для доменного кода: закрытие окна и обновления из
//! фонового потока.
//!
//! В версии на Slint эти возможности давал сам рантайм (`ui.window().hide()`,
//! `ui.as_weak().upgrade_in_event_loop(...)`). Здесь они реализованы поверх
//! Tauri: закрытие завершает приложение, а фоновое обновление выполняется в
//! главном потоке и отправляет изменившиеся свойства во фронтенд событием
//! `state:patch`.

use std::sync::OnceLock;

use tauri::{AppHandle, Emitter, Manager};

use crate::MainWindow;

/// Дескриптор приложения: нужен доменному коду для закрытия окна и событий.
static APP: OnceLock<AppHandle> = OnceLock::new();

/// Запоминает дескриптор приложения (вызывается при старте).
pub fn set_app(app: AppHandle) {
    let _ = APP.set(app);
}

/// Дескриптор приложения, если приложение уже запущено.
pub fn app() -> Option<&'static AppHandle> {
    APP.get()
}

/// Закрывает приложение.
pub fn quit() {
    if let Some(app) = app() {
        app.exit(0);
    }
}

/// Отправляет изменившиеся свойства окна во фронтенд событием `state:patch`.
pub fn emit_patches(ui: &MainWindow) {
    if let Some(app) = app() {
        let patches = ui.take_patches();
        if patches.as_object().is_some_and(|m| !m.is_empty()) {
            let _ = app.emit("state:patch", patches);
        }
    }
}

impl MainWindow {
    /// Окно программы (аналог `slint::ComponentHandle::window`).
    pub fn window(&self) -> WindowHandle {
        WindowHandle
    }

    /// Слабая ссылка на окно для фоновых потоков.
    pub fn as_weak(&self) -> WeakWindow {
        WeakWindow { ui: self.clone() }
    }
}

/// Окно программы: действия над окном приложения.
pub struct WindowHandle;

impl WindowHandle {
    /// Скрывает окно (в десктопной версии — завершает программу).
    pub fn hide(&self) {
        quit();
    }

    /// Показывает окно.
    pub fn show(&self) {
        if let Some(app) = app()
            && let Some(window) = app.get_webview_window("main")
        {
            let _ = window.show();
            let _ = window.set_focus();
        }
    }
}

/// Слабая ссылка на окно (аналог `slint::Weak`).
#[derive(Clone)]
pub struct WeakWindow {
    ui: MainWindow,
}

impl WeakWindow {
    /// Выполняет обновление в главном потоке и отправляет изменения фронтенду.
    ///
    /// Если приложение ещё не запущено, обновление выполняется сразу в текущем
    /// потоке — состояние окна потокобезопасно.
    pub fn upgrade_in_event_loop<F>(&self, f: F) -> Result<(), ()>
    where
        F: FnOnce(MainWindow) + Send + 'static,
    {
        let ui = self.ui.clone();
        match app() {
            Some(app) => {
                let handle = app.clone();
                let _ = handle.run_on_main_thread(move || {
                    f(ui.clone());
                    emit_patches(&ui);
                });
            }
            None => {
                f(ui.clone());
                emit_patches(&ui);
            }
        }
        Ok(())
    }
}
