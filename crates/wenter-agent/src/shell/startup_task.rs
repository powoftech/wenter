//! The scheduled task that starts the agent elevated without a UAC prompt.
//!
//! "Start at login" switches the task's trigger rather than the whole task, so
//! the settings window can still use the task to start the agent on demand.

use std::{env, io, os::windows::process::CommandExt, process::Command};

use wenter_core::{config, names::TASK_NAME};
use wenter_process::agent::AGENT_ARGUMENT;
use windows::{
    Win32::{
        Foundation::{E_FAIL, HANDLE, HLOCAL, LocalFree, VARIANT_BOOL},
        Security::{
            Authorization::ConvertSidToStringSidW, GetTokenInformation, TOKEN_QUERY, TOKEN_USER,
            TokenUser,
        },
        System::{
            Com::{
                CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
            },
            TaskScheduler::*,
            Threading::{CREATE_NO_WINDOW, GetCurrentProcess, OpenProcessToken},
            Variant::VARIANT,
        },
    },
    core::{BSTR, Error, Interface, Owned, PWSTR, Result},
};

pub const SYNC_ARGUMENT: &str = "--sync-startup";
const NORMAL_PRIORITY: i32 = 4;

/// Creates or replaces the task. Needs elevation.
pub fn register() -> Result<()> {
    let user = current_user_sid()?;
    let folder = root_folder()?;
    // SAFETY: COM calls on interfaces created on this thread.
    unsafe {
        let task = service()?.NewTask(0)?;

        let principal = task.Principal()?;
        principal.SetUserId(&BSTR::from(&user))?;
        principal.SetLogonType(TASK_LOGON_INTERACTIVE_TOKEN)?;
        principal.SetRunLevel(TASK_RUNLEVEL_HIGHEST)?;

        let settings = task.Settings()?;
        settings.SetExecutionTimeLimit(&BSTR::from("PT0S"))?;
        settings.SetDisallowStartIfOnBatteries(false.into())?;
        settings.SetStopIfGoingOnBatteries(false.into())?;
        settings.SetMultipleInstances(TASK_INSTANCES_IGNORE_NEW)?;
        settings.SetPriority(NORMAL_PRIORITY)?;

        let trigger = task.Triggers()?.Create(TASK_TRIGGER_LOGON)?;
        trigger.SetEnabled(start_at_login()?.into())?;
        trigger
            .cast::<ILogonTrigger>()?
            .SetUserId(&BSTR::from(&user))?;

        let action = task.Actions()?.Create(TASK_ACTION_EXEC)?;
        let exe = env::current_exe()?;
        let action = action.cast::<IExecAction>()?;
        action.SetPath(&BSTR::from(exe.to_string_lossy().as_ref()))?;
        action.SetArguments(&BSTR::from(AGENT_ARGUMENT))?;

        store(&folder, &task, &user)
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
        store(&folder, &task, &current_user_sid()?)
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

fn store(folder: &ITaskFolder, task: &ITaskDefinition, user: &str) -> Result<()> {
    // Administrators and the system control the task. You may read and run it,
    // which is what lets settings start it without a prompt.
    let permissions = format!("D:P(A;;FA;;;BA)(A;;FA;;;SY)(A;;FRFX;;;{user})");
    // SAFETY: COM call on interfaces created on this thread.
    unsafe {
        folder.RegisterTaskDefinition(
            &BSTR::from(TASK_NAME),
            task,
            TASK_CREATE_OR_UPDATE.0,
            &VARIANT::default(),
            &VARIANT::default(),
            TASK_LOGON_INTERACTIVE_TOKEN,
            &VARIANT::from(permissions.as_str()),
        )?;
    }
    Ok(())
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

fn current_user_sid() -> Result<String> {
    // SAFETY: the buffer is aligned for TOKEN_USER and as large as Windows asks,
    // and the string is copied before it is freed.
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)?;
        let token = Owned::new(token);
        let mut size = 0;
        let _ = GetTokenInformation(*token, TokenUser, None, 0, &mut size);
        let mut buffer = vec![0_u64; (size as usize).div_ceil(8)];
        GetTokenInformation(
            *token,
            TokenUser,
            Some(buffer.as_mut_ptr().cast()),
            size,
            &mut size,
        )?;
        let user = &*buffer.as_ptr().cast::<TOKEN_USER>();
        let mut text = PWSTR::null();
        ConvertSidToStringSidW(user.User.Sid, &mut text)?;
        let sid = String::from_utf16_lossy(text.as_wide());
        LocalFree(Some(HLOCAL(text.0.cast())));
        Ok(sid)
    }
}
