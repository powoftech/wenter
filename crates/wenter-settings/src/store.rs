//! The settings being edited. Every change is saved straight away, and the
//! agent picks it up from the file.

use std::{path::PathBuf, time::Duration};

use gpui_kit::{prelude::*, *};
use wenter_core::{
    config::{self, AccentChoice, Appearance, Config},
    text::{Language, Text},
};

use wenter_process::agent;

use crate::theme;

const STATUS_INTERVAL: Duration = Duration::from_secs(2);

pub struct Store {
    config: Config,
    /// Shown while a color is being chosen, before it is saved.
    accent_preview: Option<AccentChoice>,
    /// Follows the language setting.
    pub text: &'static Text,
    path: PathBuf,
    problem: Option<Problem>,
    agent_running: bool,
    _status_task: Task<()>,
}

/// Something worth telling the user about the settings file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// The file has a mistake, so defaults are showing instead.
    Unreadable,
    NotSaved(SharedString),
    AgentNotStarted,
}

struct GlobalStore(Entity<Store>);

impl Global for GlobalStore {}

/// Every setting went back to its default.
pub struct Restored;

impl EventEmitter<Restored> for Store {}

impl Store {
    pub fn install(path: PathBuf, cx: &mut App) {
        let store = cx.new(|cx| Self::new(path, cx));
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
            cx.emit(Restored);
        });
        theme::refresh(cx);
    }

    fn new(path: PathBuf, cx: &mut Context<Self>) -> Self {
        let (config, problem) = match config::load(&path) {
            Ok(config) => (config, None),
            Err(_) => (Config::default(), Some(Problem::Unreadable)),
        };
        Self {
            text: apply_language(config.general.language.language()),
            config,
            accent_preview: None,
            path,
            problem,
            agent_running: agent_is_running(),
            _status_task: cx.spawn(async move |this, cx| {
                loop {
                    cx.background_executor().timer(STATUS_INTERVAL).await;
                    if this.update(cx, Self::refresh_status).is_err() {
                        break;
                    }
                }
            }),
        }
    }

    pub fn problem(&self) -> Option<&Problem> {
        self.problem.as_ref()
    }

    pub fn is_agent_running(&self) -> bool {
        self.agent_running
    }

    pub fn start_agent(&mut self, cx: &mut Context<Self>) {
        self.problem = agent::start().err().map(|_| Problem::AgentNotStarted);
        cx.notify();
    }

    /// Opens the settings file in the default editor, creating it if needed.
    pub fn open_file(&mut self, cx: &mut Context<Self>) {
        if !self.path.exists() {
            self.save();
            cx.notify();
        }
        cx.open_with_system(&self.path);
    }

    fn replace(&mut self, config: Config, cx: &mut Context<Self>) {
        if config.general.language != self.config.general.language {
            self.text = apply_language(config.general.language.language());
        }
        self.config = config;
        self.save();
        cx.notify();
    }

    fn save(&mut self) {
        self.problem = config::save(&self.path, &self.config)
            .err()
            .map(|error| Problem::NotSaved((self.text.store_error)(&error).into()));
    }

    fn refresh_status(&mut self, cx: &mut Context<Self>) {
        let running = agent_is_running();
        if running != self.agent_running {
            self.agent_running = running;
            if running && self.problem == Some(Problem::AgentNotStarted) {
                self.problem = None;
            }
            cx.notify();
        }
    }
}

/// Tests must not depend on what runs on this PC.
fn agent_is_running() -> bool {
    cfg!(test) || agent::is_running()
}

/// Sets the language of GPUI Kit's own texts too.
fn apply_language(language: Language) -> &'static Text {
    gpui_kit::component::set_locale(language.tag());
    language.text()
}
