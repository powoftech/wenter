//! Whether the agent runs, so the window can say when it doesn't.

use std::{thread, time::Duration};

use gpui_kit::*;
use wenter_process::agent;

/// How often to look for an agent that isn't there. Nothing announces it.
const LOOK_INTERVAL: Duration = Duration::from_secs(2);

pub struct AgentStatus {
    running: bool,
    /// Nobody sees the answer while the window is in the background.
    watched: bool,
    _task: Task<()>,
}

impl AgentStatus {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            running: is_running(),
            watched: true,
            _task: cx.spawn(Self::follow),
        }
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Call when the window comes to the front or leaves it.
    pub fn set_watched(&mut self, watched: bool, cx: &mut Context<Self>) {
        self.watched = watched;
        if watched {
            self.refresh(cx);
        }
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let running = is_running();
        if running != self.running {
            self.running = running;
            cx.notify();
        }
    }

    async fn follow(this: WeakEntity<Self>, cx: &mut AsyncApp) {
        // Tests must not depend on what runs on this PC.
        if cfg!(test) {
            return;
        }
        loop {
            let Ok(running) = this.read_with(cx, |this, _| this.running) else {
                return;
            };
            if !running || !agent_exits().await {
                cx.background_executor().timer(LOOK_INTERVAL).await;
            }
            let refreshed = this.update(cx, |this, cx| {
                if this.watched || this.running {
                    this.refresh(cx);
                }
            });
            if refreshed.is_err() {
                return;
            }
        }
    }
}

/// Sleeps until the agent is gone. Returns `false` when it can't be waited for.
async fn agent_exits() -> bool {
    let (send, exited) = async_channel::bounded(1);
    thread::spawn(move || {
        let _ = send.send_blocking(agent::wait_for_exit().is_ok());
    });
    exited.recv().await.unwrap_or(false)
}

fn is_running() -> bool {
    cfg!(test) || agent::is_running()
}
