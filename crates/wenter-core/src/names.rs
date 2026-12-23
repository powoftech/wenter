//! Names both parts of Wenter must agree on.

/// The settings folder. People see "Wenter" instead, from `text`.
pub const APP_NAME: &str = "wenter";
/// Title of the settings window, in every language.
pub const WINDOW_TITLE: &str = "Wenter";
/// Scheduled task that starts the agent elevated.
pub const TASK_NAME: &str = "wenter";
/// Class of the agent's hidden window.
pub const AGENT_WINDOW_CLASS: &str = "wenter-agent";
/// Held by the running agent, so there is one per login session.
pub const AGENT_MUTEX: &str = r"Local\wenter-agent";
