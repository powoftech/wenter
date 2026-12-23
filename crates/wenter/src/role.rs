use wenter_agent::startup_task;
use wenter_process::{agent::AGENT_ARGUMENT, settings_window::SETTINGS_ARGUMENT};

/// What this process is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Start the agent, elevated if possible.
    StartAgent,
    Agent,
    Settings,
    RegisterTask,
    UnregisterTask,
    SyncStartup,
    Exit,
}

impl Role {
    /// Returns `None` for an unknown option.
    pub fn choose(option: Option<&str>, agent_is_running: impl FnOnce() -> bool) -> Option<Self> {
        Some(match option {
            None if agent_is_running() => Self::Settings,
            None => Self::StartAgent,
            Some(AGENT_ARGUMENT) => Self::Agent,
            Some(SETTINGS_ARGUMENT) => Self::Settings,
            Some("--register-task") => Self::RegisterTask,
            Some("--unregister-task") => Self::UnregisterTask,
            Some(startup_task::SYNC_ARGUMENT) => Self::SyncStartup,
            Some("--exit") => Self::Exit,
            Some(_) => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_wenter_again_shows_settings() {
        assert_eq!(Role::choose(None, || false), Some(Role::StartAgent));
        assert_eq!(Role::choose(None, || true), Some(Role::Settings));
    }

    #[test]
    fn options_do_not_depend_on_what_runs() {
        let choose = |option| Role::choose(Some(option), || unreachable!());
        assert_eq!(choose("--agent"), Some(Role::Agent));
        assert_eq!(choose("--settings"), Some(Role::Settings));
        assert_eq!(choose("--sync-startup"), Some(Role::SyncStartup));
        assert_eq!(choose("--exit"), Some(Role::Exit));
        assert_eq!(choose("--other"), None);
    }
}
