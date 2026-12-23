//! Connects events to actions. Everything that talks to Windows lives in the
//! modules this one calls.

use std::path::PathBuf;

use wenter_core::{
    config::{self, Config, StoreError},
    cycle::Cycle,
    tap::TapDetector,
    text::Text,
};
use wenter_process::settings_window;
use windows::{
    Win32::Foundation::{E_ACCESSDENIED, E_FAIL, POINT},
    core::Result,
};

use crate::{
    config_watch::{ConfigWatch, Wake},
    event_window::{self, Event, EventWindow},
    input::{
        hotkey::Hotkey,
        raw_keyboard::{self, RawKey},
    },
    shell::{
        menu::{self, Command},
        startup_task,
        tray::{self, Tray},
    },
    window::{placement, target::Target},
};

pub fn run() -> Result<()> {
    let path = config::default_path().ok_or(E_FAIL)?;
    let watch = ConfigWatch::new(path.parent().ok_or(E_FAIL)?)?;
    let mut app = App::new(path)?;
    while !app.exiting {
        if let Wake::FolderChanged = watch.wait()? {
            app.window.schedule_config_reload();
        }
        event_window::pump_messages();
        while let Some(event) = event_window::next_event() {
            app.handle(event);
        }
    }
    Ok(())
}

struct App {
    config_path: PathBuf,
    config: Config,
    text: &'static Text,
    tap: TapDetector,
    cycle: Cycle,
    paused: bool,
    exiting: bool,
    /// Settings open as soon as there is a taskbar.
    settings_wait: bool,
    // Dropped in order, so the window that the others use goes last.
    hotkey: Hotkey,
    tray: Tray,
    window: EventWindow,
}

impl App {
    fn new(config_path: PathBuf) -> Result<Self> {
        let window = EventWindow::create()?;
        let (config, error) = match config::load(&config_path) {
            Ok(config) => (config, None),
            Err(error) => (Config::default(), Some(error)),
        };
        let text = config.general.language.language().text();
        menu::set_mode(config.appearance.mode);
        let tray = Tray::new(window.handle(), &text.tray)?;
        if let Some(error) = error {
            report_bad_config(&tray, text, &error);
        }
        let mut app = Self {
            tap: TapDetector::new(&config.tap),
            cycle: Cycle::default(),
            paused: false,
            exiting: false,
            settings_wait: config::opens_settings_at_start(&config_path, &config),
            hotkey: Hotkey::new(window.handle()),
            config_path,
            config,
            text,
            tray,
            window,
        };
        app.apply_triggers();
        app.sync_startup_task();
        if tray::taskbar_exists() {
            app.open_waiting_settings();
        }
        Ok(app)
    }

    fn handle(&mut self, event: Event) {
        match event {
            Event::Key { key, at_ms } => self.on_key(key, at_ms),
            Event::Shortcut => self.center_foreground_window(),
            Event::ConfigChanged => self.reload_config(),
            Event::TrayActivated => self.open_settings(),
            Event::TrayMenu { at } => self.show_menu(at),
            Event::TaskbarCreated => {
                self.tray.show();
                self.open_waiting_settings();
            }
            Event::AppearanceChanged => self.tray.refresh(),
            Event::ExitRequested => self.exit(),
        }
    }

    fn on_key(&mut self, key: RawKey, at_ms: u64) {
        if let Some(event) = key.as_tap_event(self.config.tap.key)
            && self.tap.on_key(event, at_ms)
        {
            self.center_foreground_window();
        }
    }

    fn center_foreground_window(&mut self) {
        let Some(target) = Target::foreground() else {
            return;
        };
        if let Err(error) = placement::center(target, &self.config.size, &mut self.cycle)
            && error.code() == E_ACCESSDENIED
        {
            self.tray.show_message(
                self.text.notice.administrator_window,
                self.text.notice.administrator_window_detail,
            );
        }
    }

    fn reload_config(&mut self) {
        let config = match config::load(&self.config_path) {
            Ok(config) => config,
            Err(error) => return report_bad_config(&self.tray, self.text, &error),
        };
        if config == self.config {
            return;
        }
        let old = std::mem::replace(&mut self.config, config);
        let new = &self.config;
        if new.appearance.mode != old.appearance.mode {
            menu::set_mode(new.appearance.mode);
        }
        if new.general.language != old.general.language {
            self.text = new.general.language.language().text();
            self.tray.set_text(&self.text.tray);
        }
        if new.general.start_at_login != old.general.start_at_login {
            self.sync_startup_task();
        }
        // Looks change often while someone tries out colors.
        if (&new.tap, &new.shortcut, &new.size) != (&old.tap, &old.shortcut, &old.size) {
            self.tap = TapDetector::new(&new.tap);
            self.cycle.reset();
            self.apply_triggers();
        }
    }

    /// Listens only for the triggers in use, so a paused agent does nothing.
    fn apply_triggers(&mut self) {
        let listen_to_taps = self.config.tap.enabled && !self.paused;
        // Turning it off when it was never on is reported as an error.
        if let Err(error) = raw_keyboard::listen(self.window.handle(), listen_to_taps)
            && listen_to_taps
        {
            self.tray
                .show_message(self.text.notice.key_taps_failed, &error.message());
        }

        let shortcut = &self.config.shortcut;
        let wanted = (shortcut.enabled && !self.paused).then_some(shortcut.keys);
        if self.hotkey.set(wanted).is_err() {
            self.tray.show_message(
                &(self.text.notice.shortcut_taken)(shortcut.keys),
                self.text.notice.shortcut_taken_detail,
            );
        }
    }

    fn show_menu(&mut self, at: POINT) {
        match menu::show(self.window.handle(), at, self.paused, &self.text.tray) {
            Ok(Some(Command::TogglePause)) => {
                self.paused = !self.paused;
                self.tray.set_paused(self.paused);
                self.apply_triggers();
            }
            Ok(Some(Command::OpenSettings)) => self.open_settings(),
            Ok(Some(Command::Exit)) => self.exit(),
            Ok(None) | Err(_) => {}
        }
    }

    fn exit(&mut self) {
        settings_window::close();
        self.exiting = true;
    }

    fn open_waiting_settings(&mut self) {
        if std::mem::take(&mut self.settings_wait) {
            self.open_settings();
        }
    }

    fn open_settings(&self) {
        if settings_window::open().is_err() {
            self.tray
                .show_message(self.text.notice.settings_not_opened, self.text.reinstall);
        }
    }

    fn sync_startup_task(&self) {
        // Only matters once installed, and is tried again on the next start.
        let _ = startup_task::sync_in_background();
    }
}

fn report_bad_config(tray: &Tray, text: &Text, error: &StoreError) {
    tray.show_message(text.notice.settings_not_applied, &(text.store_error)(error));
}
