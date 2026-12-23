//! The scheduled task that starts the agent elevated without a UAC prompt.
//!
//! "Start at login" switches the task's trigger rather than the whole task, so
//! the settings window can still use the task to start the agent on demand.

use std::{env, io, os::windows::process::CommandExt, process::Command};

use wenter_core::{
    config::{self, Config},
    names::TASK_NAME,
};
use wenter_process::agent::AGENT_ARGUMENT;
use windows::{
    Win32::{
        Foundation::{E_FAIL, VARIANT_BOOL},
        System::{
            Com::{
                CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
            },
            TaskScheduler::*,
            Threading::CREATE_NO_WINDOW,
            Variant::VARIANT,
        },
    },
    core::{BSTR, Error, Interface, Result},
};

use super::account;

pub const SYNC_ARGUMENT: &str = "--sync-startup";
const NORMAL_PRIORITY: i32 = 4;

/// What the agent may do when the task starts it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rights {
    /// Moves administrator windows too.
    Administrator,
    /// Someone else approved the installation, so the user is probably not an
    /// administrator.
    Normal,
}

impl Rights {
    fn from_run_level(level: TASK_RUNLEVEL_TYPE) -> Self {
        if level == TASK_RUNLEVEL_HIGHEST {
            Self::Administrator
        } else {
            Self::Normal
        }
    }

    fn run_level(self) -> TASK_RUNLEVEL_TYPE {
        match self {
            Self::Administrator => TASK_RUNLEVEL_HIGHEST,
            Self::Normal => TASK_RUNLEVEL_LUA,
        }
    }

    /// Administrators and the system control the task, and the user may read
    /// and run it, which lets settings start it without a prompt. Only a task
    /// with normal rights is the user's to change, since changing the other
    /// kind would be a way to become administrator.
    fn permissions(self, user: &str) -> String {
        let access = match self {
            Self::Administrator => "FRFX",
            Self::Normal => "FA",
        };
        format!("D:P(A;;FA;;;BA)(A;;FA;;;SY)(A;;{access};;;{user})")
    }
}

/// Creates or replaces the task for whoever is signed in, who may not be the
/// administrator running this. Does nothing if nobody is. Needs elevation.
pub fn register() -> Result<()> {
    let Some(user) = account::session_user()? else {
        return Ok(());
    };
    let is_own = account::current_user()? == user;
    let rights = if is_own {
        Rights::Administrator
    } else {
        Rights::Normal
    };
    let folder = root_folder()?;
    // The agent corrects this once it runs, if the settings say otherwise.
    let starts_at_login = find(&folder)
        .and_then(|task| is_trigger_enabled(&task).ok())
        .or_else(|| is_own.then(|| start_at_login().ok()).flatten())
        .unwrap_or_else(|| Config::default().general.start_at_login);
    // SAFETY: COM calls on interfaces created on this thread.
    unsafe {
        let task = service()?.NewTask(0)?;

        let principal = task.Principal()?;
        principal.SetUserId(&BSTR::from(&user))?;
        principal.SetLogonType(TASK_LOGON_INTERACTIVE_TOKEN)?;
        principal.SetRunLevel(rights.run_level())?;

        let settings = task.Settings()?;
        settings.SetExecutionTimeLimit(&BSTR::from("PT0S"))?;
        settings.SetDisallowStartIfOnBatteries(false.into())?;
        settings.SetStopIfGoingOnBatteries(false.into())?;
        settings.SetMultipleInstances(TASK_INSTANCES_IGNORE_NEW)?;
        settings.SetPriority(NORMAL_PRIORITY)?;

        let trigger = task.Triggers()?.Create(TASK_TRIGGER_LOGON)?;
        trigger.SetEnabled(starts_at_login.into())?;
        trigger
            .cast::<ILogonTrigger>()?
            .SetUserId(&BSTR::from(&user))?;

        let action = task.Actions()?.Create(TASK_ACTION_EXEC)?;
        let exe = env::current_exe()?;
        let action = action.cast::<IExecAction>()?;
        action.SetPath(&BSTR::from(exe.to_string_lossy().as_ref()))?;
        action.SetArguments(&BSTR::from(AGENT_ARGUMENT))?;

        store(&folder, &task, &rights.permissions(&user))
    }
}

/// Removes the task if it exists. Needs elevation.
pub fn unregister() -> Result<()> {
    let folder = root_folder()?;
    if find(&folder).is_none() {
        return Ok(());
    }
    // SAFETY: COM call on an interface created on this thread.
    unsafe { folder.DeleteTask(&BSTR::from(TASK_NAME), 0) }
}

/// Matches the trigger to the settings file. Does nothing if not installed.
pub fn sync_with_config() -> Result<()> {
    let folder = root_folder()?;
    let Some(registered) = find(&folder) else {
        return Ok(());
    };
    let wanted = start_at_login()?;
    // SAFETY: COM calls on interfaces created on this thread.
    unsafe {
        let task = registered.Definition()?;
        let trigger = task.Triggers()?.get_Item(1)?;
        let mut enabled = VARIANT_BOOL::default();
        trigger.Enabled(&mut enabled)?;
        if enabled.as_bool() == wanted {
            return Ok(());
        }
        trigger.SetEnabled(wanted.into())?;
        let mut level = TASK_RUNLEVEL_TYPE::default();
        task.Principal()?.RunLevel(&mut level)?;
        let permissions = Rights::from_run_level(level).permissions(&account::current_user()?);
        store(&folder, &task, &permissions)
    }
}

/// Does [`sync_with_config`] in a short-lived process, which keeps the Task
/// Scheduler libraries out of the agent's memory.
pub fn sync_in_background() -> io::Result<()> {
    Command::new(env::current_exe()?)
        .arg(SYNC_ARGUMENT)
        .creation_flags(CREATE_NO_WINDOW.0)
        .spawn()?;
    Ok(())
}

fn start_at_login() -> Result<bool> {
    let path = config::default_path().ok_or(E_FAIL)?;
    config::load(&path)
        .map(|config| config.general.start_at_login)
        .map_err(|error| Error::new(E_FAIL, error.to_string()))
}

fn store(folder: &ITaskFolder, task: &ITaskDefinition, permissions: &str) -> Result<()> {
    // SAFETY: COM call on interfaces created on this thread.
    unsafe {
        folder.RegisterTaskDefinition(
            &BSTR::from(TASK_NAME),
            task,
            TASK_CREATE_OR_UPDATE.0,
            &VARIANT::default(),
            &VARIANT::default(),
            TASK_LOGON_INTERACTIVE_TOKEN,
            &VARIANT::from(permissions),
        )?;
    }
    Ok(())
}

fn is_trigger_enabled(task: &IRegisteredTask) -> Result<bool> {
    let mut enabled = VARIANT_BOOL::default();
    // SAFETY: COM calls on interfaces created on this thread.
    unsafe {
        task.Definition()?
            .Triggers()?
            .get_Item(1)?
            .Enabled(&mut enabled)?;
    }
    Ok(enabled.as_bool())
}

fn find(folder: &ITaskFolder) -> Option<IRegisteredTask> {
    // SAFETY: COM call on an interface created on this thread.
    unsafe { folder.GetTask(&BSTR::from(TASK_NAME)).ok() }
}

fn root_folder() -> Result<ITaskFolder> {
    // SAFETY: COM call on an interface created on this thread.
    unsafe { service()?.GetFolder(&BSTR::from("\\")) }
}

fn service() -> Result<ITaskService> {
    // SAFETY: COM is initialized first. Doing so again on a thread is harmless.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
        let local = VARIANT::default();
        service.Connect(&local, &local, &local, &local)?;
        Ok(service)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_task_with_normal_rights_is_the_users_to_change() {
        let access = |rights: Rights| rights.permissions("S-1-5-21-1");
        assert!(access(Rights::Administrator).ends_with("(A;;FRFX;;;S-1-5-21-1)"));
        assert!(access(Rights::Normal).ends_with("(A;;FA;;;S-1-5-21-1)"));
    }

    #[test]
    fn rights_survive_an_update_of_the_task() {
        for rights in [Rights::Administrator, Rights::Normal] {
            assert_eq!(Rights::from_run_level(rights.run_level()), rights);
        }
    }
}
