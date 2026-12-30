//! The settings being edited. Every change is saved a moment later, and the
//! agent picks it up from the file.

mod file_watch;
mod saver;

use std::{path::PathBuf, time::Duration};

use gpui_kit::{prelude::*, *};
use wenter_core::{
    config::{self, AccentChoice, Appearance, Config},
    text::{Language, Text},
};

use wenter_process::agent;

use crate::theme;
use saver::{Saved, Saver};

/// How long to wait for more edits before saving them.
pub const SAVE_DELAY: Duration = Duration::from_millis(150);

pub struct Store {
    config: Config,
    /// Shown while a color is being chosen, before it is saved.
    accent_preview: Option<AccentChoice>,
    /// Follows the language setting.
    pub text: &'static Text,
    path: PathBuf,
    problem: Option<Problem>,
    saver: Entity<Saver>,
    _on_saved: Subscription,
    _file_task: Task<()>,
}

/// Something worth telling the user about the settings file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// The file has a mistake, so defaults are showing instead.
    Unreadable,
    /// Someone edited the file and made a mistake. The settings from before
    /// are still in use.
    NotReloaded,
    NotSaved(SharedString),
    AgentNotStarted,
}

struct GlobalStore(Entity<Store>);

impl Global for GlobalStore {}

/// Every setting may have changed, and not by an edit in this window.
pub struct Replaced;

impl EventEmitter<Replaced> for Store {}

impl Store {
    /// Edits are written once none has followed for `save_delay`.
    pub fn install(path: PathBuf, save_delay: Duration, cx: &mut App) {
        let store = cx.new(|cx| Self::new(path, save_delay, cx));
        cx.set_global(GlobalStore(store));
    }

    pub fn global(cx: &App) -> Entity<Self> {
        cx.global::<GlobalStore>().0.clone()
    }

    pub fn config(cx: &App) -> &Config {
        &cx.global::<GlobalStore>().0.read(cx).config
    }

    pub fn text(cx: &App) -> &'static Text {
        cx.global::<GlobalStore>().0.read(cx).text
    }

    /// How to look right now, which is not always what is saved.
    pub fn look(cx: &App) -> Appearance {
        let store = cx.global::<GlobalStore>().0.read(cx);
        let saved = &store.config.appearance;
        Appearance {
            accent: store.accent_preview.unwrap_or(saved.accent),
            ..saved.clone()
        }
    }

    /// Shows an accent color without saving it. The next edit ends this.
    pub fn preview_accent(accent: AccentChoice, cx: &mut App) {
        Self::global(cx).update(cx, |store, _| store.accent_preview = Some(accent));
        theme::refresh(cx);
    }

    /// Changes the settings and saves them if anything is different.
    pub fn edit(cx: &mut App, change: impl FnOnce(&mut Config)) {
        Self::global(cx).update(cx, |store, cx| {
            store.accent_preview = None;
            let mut config = store.config.clone();
            change(&mut config);
            let config = config.normalized();
            if config != store.config {
                store.replace(config, cx);
            }
        });
        theme::refresh(cx);
    }

    /// Saves the defaults, even over a file with a mistake.
    pub fn restore_defaults(cx: &mut App) {
        Self::global(cx).update(cx, |store, cx| {
            store.accent_preview = None;
            store.replace(Config::default(), cx);
            store.flush(cx);
            cx.emit(Replaced);
        });
        theme::refresh(cx);
    }

    /// Takes over what someone else wrote to the file. Reading back what this
    /// window saved changes nothing.
    pub fn reload(cx: &mut App) {
        Self::global(cx).update(cx, |store, cx| {
            // The file is out of date, and trying to save it raises an event too.
            let not_saved = matches!(store.problem, Some(Problem::NotSaved(_)));
            if not_saved || store.saver.read(cx).is_busy() {
                return;
            }
            let problem = match config::load(&store.path) {
                Ok(config) => {
                    if config != store.config {
                        store.accent_preview = None;
                        store.adopt(config, cx);
                        cx.emit(Replaced);
                    }
                    None
                }
                Err(_) => Some(Problem::NotReloaded),
            };
            if store.problem != Some(Problem::AgentNotStarted) {
                store.set_problem(problem, cx);
            }
        });
        theme::refresh(cx);
    }

    /// Saves what is still waiting. Call it before the window closes.
    pub fn save_now(cx: &mut App) {
        if let Some(store) = cx.try_global::<GlobalStore>().map(|store| store.0.clone()) {
            store.update(cx, |store, cx| store.flush(cx));
        }
    }

    fn new(path: PathBuf, save_delay: Duration, cx: &mut Context<Self>) -> Self {
        let (config, problem) = match config::load(&path) {
            Ok(config) => (config, None),
            Err(_) => (Config::default(), Some(Problem::Unreadable)),
        };
        let saver = cx.new(|_| Saver::new(path.clone(), save_delay));
        Self {
            text: apply_language(config.general.language.language()),
            config,
            accent_preview: None,
            _file_task: file_watch::watch(&path, cx, Self::reload),
            path,
            problem,
            _on_saved: cx.subscribe(&saver, Self::on_saved),
            saver,
        }
    }

    pub fn problem(&self) -> Option<&Problem> {
        self.problem.as_ref()
    }

    pub fn start_agent(&mut self, cx: &mut Context<Self>) {
        self.set_problem(agent::start().err().map(|_| Problem::AgentNotStarted), cx);
    }

    /// Call once it runs, however it was started.
    pub fn agent_started(&mut self, cx: &mut Context<Self>) {
        if self.problem == Some(Problem::AgentNotStarted) {
            self.set_problem(None, cx);
        }
    }

    /// Opens the settings file in the default editor, creating it if needed.
    pub fn open_file(&mut self, cx: &mut Context<Self>) {
        if !self.path.exists() {
            self.save(cx);
        }
        self.flush(cx);
        cx.open_with_system(&self.path);
    }

    fn replace(&mut self, config: Config, cx: &mut Context<Self>) {
        self.adopt(config, cx);
        self.save(cx);
    }

    fn adopt(&mut self, config: Config, cx: &mut Context<Self>) {
        if config.general.language != self.config.general.language {
            self.text = apply_language(config.general.language.language());
        }
        self.config = config;
        cx.notify();
    }

    fn save(&mut self, cx: &mut Context<Self>) {
        let config = self.config.clone();
        self.saver.update(cx, |saver, cx| saver.save(config, cx));
    }

    fn flush(&mut self, cx: &mut Context<Self>) {
        self.saver.update(cx, Saver::flush);
    }

    fn on_saved(&mut self, _: Entity<Saver>, saved: &Saved, cx: &mut Context<Self>) {
        let problem = saved
            .0
            .as_ref()
            .err()
            .map(|error| Problem::NotSaved((self.text.store_error)(error).into()));
        self.set_problem(problem, cx);
    }

    fn set_problem(&mut self, problem: Option<Problem>, cx: &mut Context<Self>) {
        if problem != self.problem {
            self.problem = problem;
            cx.notify();
        }
    }
}

/// Sets the language of GPUI Kit's own texts too.
fn apply_language(language: Language) -> &'static Text {
    gpui_kit::component::set_locale(language.tag());
    language.text()
}
