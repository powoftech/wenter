//! Notices windows as they open, and says when each can be centered.

use std::collections::HashSet;

use wenter_core::geometry::Rect;
use wenter_process::settings_window;
use wenter_windows::Target;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VIRTUAL_KEY, VK_LBUTTON, VK_RBUTTON,
};

/// How often to look at a window that has just opened.
pub const CHECK_MS: u32 = 50;
/// Gives up after a second.
const MAX_CHECKS: u32 = 20;
/// Closed windows are forgotten once this many are known.
const MANY_WINDOWS: usize = 512;

/// The windows that opened a moment ago.
pub struct NewWindows {
    /// Every window that was here before or has had its turn.
    known: HashSet<isize>,
    waiting: Vec<Waiting>,
}

struct Waiting {
    target: Target,
    checks: u32,
    /// Where it was at the last check.
    rect: Option<Rect>,
}

enum Verdict {
    Center,
    /// Look again later.
    Wait,
    Leave,
}

impl NewWindows {
    /// Windows that are already open aren't new.
    pub fn starting_now() -> Self {
        Self {
            known: Target::all()
                .into_iter()
                .filter(|target| target.is_visible())
                .map(Target::id)
                .collect(),
            waiting: Vec::new(),
        }
    }

    /// A window came to the front. Returns whether it is a new one, to be
    /// checked soon.
    pub fn on_foreground(&mut self, target: Target) -> bool {
        if self.known.len() >= MANY_WINDOWS {
            let open: HashSet<isize> = Target::all().into_iter().map(Target::id).collect();
            self.known.retain(|id| open.contains(id));
        }
        let new = self.known.insert(target.id());
        if new {
            self.waiting.push(Waiting {
                target,
                checks: 0,
                rect: None,
            });
        }
        new
    }

    /// Looks at the new windows and returns those that are ready.
    pub fn check(&mut self, dialogs: bool) -> Vec<Target> {
        let mut ready = Vec::new();
        self.waiting
            .retain_mut(|waiting| match waiting.check(dialogs) {
                Verdict::Wait => true,
                Verdict::Leave => false,
                Verdict::Center => {
                    ready.push(waiting.target);
                    false
                }
            });
        ready
    }

    pub fn is_waiting(&self) -> bool {
        !self.waiting.is_empty()
    }
}

impl Waiting {
    fn check(&mut self, dialogs: bool) -> Verdict {
        let target = self.target;
        self.checks += 1;
        // Someone who pulls a tab out of a browser is placing the new window.
        let held = self.checks == 1 && is_mouse_held();
        if self.checks > MAX_CHECKS || !target.exists() || held || target.is_being_moved() {
            return Verdict::Leave;
        }
        // Apps often show a window first and then put it where it was before.
        let rect = target.outer_rect();
        let settled = rect == self.rect;
        self.rect = rect;
        if !settled || !target.is_ready() || target.app().is_none() || !target.responds() {
            return Verdict::Wait;
        }
        if qualifies(target, dialogs) {
            Verdict::Center
        } else {
            Verdict::Leave
        }
    }
}

/// Whether to center a window nobody asked about.
fn qualifies(target: Target, dialogs: bool) -> bool {
    target.is_centerable()
        && target.has_frame()
        && !target.is_tool()
        && !target.is_maximized()
        && !target.is_snapped()
        && (dialogs || !target.is_dialog())
        // It opens in the center by itself.
        && settings_window::find() != Some(target.handle())
}

fn is_mouse_held() -> bool {
    // SAFETY: no pointers involved.
    let held = |button: VIRTUAL_KEY| unsafe { GetAsyncKeyState(button.0.into()) } < 0;
    held(VK_LBUTTON) || held(VK_RBUTTON)
}
