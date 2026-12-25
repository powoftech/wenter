//! Connects events to actions. Everything that talks to Windows lives in the
//! modules this one calls.

use std::path::PathBuf;

use wenter_core::{
    config::{self, Action, AppRule, Config, Preset, Size, StoreError},
    history::History,
    tap::{KeyEvent, TapDetector},
    text::Text,
};
use wenter_process::settings_window;
use wenter_windows::{FolderWatch, Monitor, Target, Wake};
use windows::{
    Win32::Foundation::{E_ACCESSDENIED, E_FAIL, POINT},
    core::Result,
};

use crate::{
    event_window::{self, Event, EventWindow},
    input::{
        hotkeys::Hotkeys,
        raw_input::{self, Device, RawInput},
        window_events::WindowWatch,
    },
    shell::{
        menu::{self, Command},
        size_label, startup_task,
        tray::{self, Tray},
    },
    window::{
        auto_center::{self, AutoCenter},
        placement::{self, Step},
    },
};

pub fn run() -> Result<()> {
    let path = config::default_path().ok_or(E_FAIL)?;
    let watch = FolderWatch::new(path.parent().ok_or(E_FAIL)?)?;
    let mut app = App::new(path)?;
    while !app.exiting {
        if let Wake::FolderChanged = watch.wait_with_messages()? {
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
    /// Whether mouse clicks are listened for.
    hears_mouse: bool,
    history: History,
    /// More than one monitor is connected.
    has_next_monitor: bool,
    /// Set while windows are centered without being asked to.
    auto_center: Option<(WindowWatch, AutoCenter)>,
    paused: bool,
    exiting: bool,
    /// Settings open as soon as there is a taskbar.
    settings_wait: bool,
    // Dropped in order, so the window that the others use goes last.
    hotkeys: Hotkeys,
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
            hears_mouse: false,
            history: History::default(),
            has_next_monitor: Monitor::count() > 1,
            auto_center: None,
            paused: false,
            exiting: false,
            settings_wait: config::opens_settings_at_start(&config_path, &config),
            hotkeys: Hotkeys::new(window.handle()),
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
            Event::Input { input, at_ms } => self.on_input(input, at_ms),
            Event::Shortcut(action) => self.act_on_foreground_window(action),
            Event::Foreground(target) => self.on_foreground(target),
            Event::WindowChanged(target) => self.on_window_changed(target),
            Event::CheckWindows => self.center_ready_windows(),
            Event::ConfigChanged => self.reload_config(),
            Event::TrayActivated => self.open_settings(),
            Event::TrayMenu { at } => self.show_menu(at),
            Event::TaskbarCreated => {
                self.tray.show();
                self.open_waiting_settings();
            }
            Event::AppearanceChanged => self.tray.refresh(),
            Event::DisplaysChanged => self.on_displays_changed(),
            Event::ExitRequested => self.exit(),
        }
    }

    fn on_input(&mut self, input: RawInput, at_ms: u64) {
        let event = match input {
            RawInput::Key(key) => key.as_tap_event(self.config.tap.key),
            RawInput::MouseButtonDown => Some(KeyEvent::OtherDown),
        };
        let complete = event.is_some_and(|event| self.tap.on_key(event, at_ms));
        self.listen_to_mouse(self.tap.is_pressing());
        if complete {
            self.act_on_foreground_window(Action::Center);
        }
    }

    /// Clicks only matter while the key is held, as in Shift+click.
    fn listen_to_mouse(&mut self, on: bool) {
        if on != self.hears_mouse {
            self.hears_mouse = on;
            // Without it, taps still work.
            let _ = raw_input::listen(self.window.handle(), Device::Mouse, on);
        }
    }

    fn act_on_foreground_window(&mut self, action: Action) {
        let Some(target) = Target::foreground() else {
            return;
        };
        let rule = self.rule_for(target);
        if rule.is_some_and(|rule| !rule.triggers) || !target.responds() {
            return;
        }
        let size = &self.config.size_for(rule);
        let history = &mut self.history;
        let result = match action {
            Action::Center => placement::center(target, size, Step::Next, history)
                .map(|preset| self.show_size(target, preset)),
            Action::Undo => placement::undo(target, history),
            Action::NextMonitor => placement::move_to_next_monitor(target, size, history),
        };
        if let Some((_, auto_center)) = &mut self.auto_center {
            auto_center.leave_alone(target);
        }
        if let Err(error) = result
            && error.code() == E_ACCESSDENIED
        {
            self.tray.show_message(
                self.text.notice.administrator_window,
                self.text.notice.administrator_window_detail,
            );
        }
    }

    fn show_size(&self, target: Target, preset: Option<Preset>) {
        if let Some(preset) = preset.filter(|_| self.config.size.show_label) {
            // The window has the right size either way.
            let _ = size_label::show(&preset.to_string(), target, self.config.appearance.mode);
        }
    }

    /// What was chosen for the app that a window belongs to.
    fn rule_for(&self, target: Target) -> Option<&AppRule> {
        if self.config.apps.is_empty() {
            return None;
        }
        self.config.app(&target.app()?)
    }

    fn on_foreground(&mut self, target: Target) {
        if let Some((_, auto_center)) = &mut self.auto_center
            && auto_center.on_foreground(target)
        {
            self.window.repeat_checks(Some(auto_center::CHECK_MS));
        }
    }

    fn on_window_changed(&mut self, target: Target) {
        if let Some((_, auto_center)) = &mut self.auto_center
            && auto_center.on_change(target)
        {
            self.window.repeat_checks(Some(auto_center::CHECK_MS));
        }
    }

    fn center_ready_windows(&mut self) {
        let Some((_, auto_center)) = &mut self.auto_center else {
            return;
        };
        let ready = auto_center.check(self.config.new_windows.dialogs);
        if !auto_center.is_waiting() {
            self.window.repeat_checks(None);
        }
        for (target, occasion) in ready {
            let rule = self.rule_for(target);
            let Some(size) = self.config.automatic_size(occasion, rule) else {
                continue;
            };
            let size = Size {
                resize: size.resize && !target.is_dialog(),
                ..size
            };
            // Nobody asked for this, so a failure is no news.
            let _ = placement::center(target, &size, Step::First, &mut self.history);
        }
    }

    fn on_displays_changed(&mut self) {
        self.tray.refresh();
        let has_next_monitor = Monitor::count() > 1;
        if has_next_monitor != self.has_next_monitor {
            self.has_next_monitor = has_next_monitor;
            self.apply_shortcuts();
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
        if new.size != old.size || new.apps != old.apps {
            self.history.restart_presets();
        }
        if new.tap != old.tap {
            self.tap = TapDetector::new(&new.tap);
            self.apply_taps();
        }
        if Action::ALL
            .iter()
            .any(|action| self.config.trigger(*action) != old.trigger(*action))
        {
            self.apply_shortcuts();
        }
        if self.config.new_windows.enabled != old.new_windows.enabled
            || self.config.restored_windows.enabled != old.restored_windows.enabled
        {
            self.apply_auto_center();
        }
    }

    /// Listens only for what is in use, so a paused agent does nothing.
    fn apply_triggers(&mut self) {
        self.apply_taps();
        self.apply_shortcuts();
        self.apply_auto_center();
    }

    fn apply_taps(&mut self) {
        let on = self.config.tap.enabled && !self.paused;
        self.listen_to_mouse(false);
        // Turning it off when it was never on is reported as an error.
        if let Err(error) = raw_input::listen(self.window.handle(), Device::Keyboard, on)
            && on
        {
            self.tray
                .show_message(self.text.notice.key_taps_failed, &error.message());
        }
    }

    fn apply_shortcuts(&mut self) {
        let (config, paused, has_next_monitor) = (&self.config, self.paused, self.has_next_monitor);
        let taken = self.hotkeys.set(|action| {
            let trigger = config.trigger(action);
            // Other apps keep these keys when there is nowhere to go.
            let useful = action != Action::NextMonitor || has_next_monitor;
            // Of two actions with the same keys, the first one gets them.
            let shared = config
                .shares_keys_with(action)
                .is_some_and(|other| (other as usize) < action as usize);
            (trigger.enabled && useful && !shared && !paused).then_some(trigger.keys)
        });
        for keys in taken {
            self.tray.show_message(
                &(self.text.notice.shortcut_taken)(keys),
                self.text.notice.shortcut_taken_detail,
            );
        }
    }

    fn apply_auto_center(&mut self) {
        self.window.repeat_checks(None);
        let on = self.config.centers_automatically() && !self.paused;
        self.auto_center = on
            .then(WindowWatch::foreground)
            .and_then(Result::ok)
            .map(|watch| (watch, AutoCenter::starting_now(&self.config)));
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
