//! Waits until a window stands still, and says whether to center it.

use wenter_core::{config::Occasion, geometry::Rect};
use wenter_process::settings_window;
use wenter_windows::Target;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, VIRTUAL_KEY, VK_LBUTTON, VK_RBUTTON,
};

/// Gives up after a second.
const MAX_CHECKS: u32 = 20;

/// The windows that opened or were restored a moment ago.
#[derive(Default)]
pub struct Settling(Vec<Waiting>);

struct Waiting {
    target: Target,
    occasion: Occasion,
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

impl Settling {
    pub fn add(&mut self, target: Target, occasion: Occasion) {
        self.remove(target);
        self.0.push(Waiting {
            target,
            occasion,
            checks: 0,
            // A restored window is usually in place already. A new one may
            // still be on its way.
            rect: match occasion {
                Occasion::Opened => None,
                Occasion::Restored => target.outer_rect(),
            },
        });
    }

    pub fn remove(&mut self, target: Target) {
        self.0.retain(|waiting| waiting.target != target);
    }

    /// Looks at the windows and returns those that are ready.
    pub fn check(&mut self, dialogs: bool) -> Vec<(Target, Occasion)> {
        let mut ready = Vec::new();
        self.0.retain_mut(|waiting| match waiting.check(dialogs) {
            Verdict::Wait => true,
            Verdict::Leave => false,
            Verdict::Center => {
                ready.push((waiting.target, waiting.occasion));
                false
            }
        });
        ready
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl Waiting {
    fn check(&mut self, dialogs: bool) -> Verdict {
        let target = self.target;
        self.checks += 1;
        // Someone who pulls a tab out of a browser is placing the new window.
        // A double-click on a title bar restores before the button is up.
        let held = self.occasion == Occasion::Opened && self.checks == 1 && is_mouse_held();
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
        // Whoever maximized a dialog meant that one.
        if qualifies(target, dialogs || self.occasion == Occasion::Restored) {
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
        // Wenter's own settings open where they were closed.
        && settings_window::find() != Some(target.handle())
}

fn is_mouse_held() -> bool {
    // SAFETY: no pointers involved.
    let held = |button: VIRTUAL_KEY| unsafe { GetAsyncKeyState(button.0.into()) } < 0;
    held(VK_LBUTTON) || held(VK_RBUTTON)
}
