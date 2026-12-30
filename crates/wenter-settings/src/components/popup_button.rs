use gpui_kit::base::actions::Confirm;
use gpui_kit::component::button::Button;
use gpui_kit::*;

use super::press::Press;

/// The button of a menu or popover, which a screen reader can press too.
///
/// GPUI Kit opens those by mouse and keyboard only.
pub fn popup_button(id: impl Into<ElementId>, focus: &FocusHandle) -> Button {
    let button_focus = focus.clone();
    Button::new(id)
        .track_focus(focus)
        .on_press(move |event, window, cx| {
            // The mouse has opened it by now, and Enter never gets here.
            if let ClickEvent::Keyboard(_) = event {
                window.focus(&button_focus, cx);
                window.dispatch_action(Box::new(Confirm { secondary: false }), cx);
            }
        })
}

/// Focus for a control that keeps no state of its own.
pub fn keyed_focus(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state(id, cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone()
}
