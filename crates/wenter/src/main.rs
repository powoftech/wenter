#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod role;

use std::{env, error::Error, process::ExitCode};

use wenter_agent::startup_task;
use wenter_process::{agent, exit, settings_window};

use crate::role::Role;

fn main() -> ExitCode {
    let option = env::args().nth(1);
    let Some(role) = Role::choose(option.as_deref(), agent::is_running) else {
        eprintln!("unknown option: {}", option.unwrap_or_default());
        return ExitCode::from(2);
    };
    match run(role) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("wenter: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(role: Role) -> Result<(), Box<dyn Error>> {
    match role {
        Role::StartAgent => {
            if !agent::start_task().unwrap_or(false) {
                wenter_agent::run()?;
            }
        }
        Role::Agent => wenter_agent::run()?,
        Role::OpenSettings => settings_window::open()?,
        Role::RegisterTask => startup_task::register()?,
        Role::UnregisterTask => startup_task::unregister()?,
        Role::SyncStartup => startup_task::sync_with_config()?,
        Role::Exit => exit::exit_and_wait()?,
    }
    Ok(())
}
