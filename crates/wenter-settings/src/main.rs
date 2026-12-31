//! The settings window.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod agent_status;
mod catalog;
mod components;
mod native_window;
mod pages;
mod placement;
mod root;
mod store;
mod theme;

// Named as `extend!` expects.
use gpui_kit::component as gpui_component;
use gpui_kit::{prelude::*, *};
use wenter_core::{config, names::WINDOW_TITLE};
use wenter_process::{Lock, settings_window};

use crate::{root::SettingsRoot, store::Store};

rust_i18n::i18n!("locales", fallback = "en");

/// Development builds can run next to the installed version.
const LOCK: &str = if cfg!(debug_assertions) {
    r"Local\wenter-settings-dev"
} else {
    r"Local\wenter-settings"
};

/// Runs until the window closes. If there already is one, shows that instead.
fn main() {
    let Ok(Some(_lock)) = Lock::acquire(LOCK) else {
        return settings_window::show();
    };
    let path = config::default_path().expect("Windows always sets APPDATA");
    gpui_kit::application()
        .with_assets(components::icons::Icons)
        .run(move |cx| {
            gpui_kit::init(cx);
            root::bind_keys(cx);
            rust_i18n::extend!(gpui_component);
            // Without it, settings open again next time.
            let _ = config::remember_start(&path);
            Store::install(path, store::SAVE_DELAY, cx);
            theme::install(cx);
            gpui_kit::open_window(window_options(cx), cx, |window, cx| {
                placement::save_on_close(window, cx);
                cx.new(|cx| SettingsRoot::new(window, cx))
            })
            .detach_and_log_err(cx);
        });
}

fn window_options(cx: &App) -> WindowOptions {
    let (display_id, window_bounds) = placement::restore(cx);
    WindowOptions {
        titlebar: Some(TitlebarOptions {
            title: Some(WINDOW_TITLE.into()),
            // The window draws its own title bar.
            appears_transparent: true,
            ..Default::default()
        }),
        window_background: theme::window_background(cx),
        display_id,
        window_bounds: Some(window_bounds),
        window_min_size: Some(placement::MIN_SIZE),
        ..Default::default()
    }
}
