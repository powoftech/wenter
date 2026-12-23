use gpui_kit::base::actions::Confirm;
use gpui_kit::component::button::Button;
use gpui_kit::*;

/// The button of a menu or popover, which a screen reader can press too.
///
/// GPUI Kit opens those by mouse and keyboard only.
pub fn popup_button(id: &'static str, window: &mut Window, cx: &mut App) -> Button {
    let focus = window
        .use_keyed_state(id, cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    Button::new(id)
        .track_focus(&focus)
        .on_click(move |event, window, cx| {
            // The mouse has opened it by now, and Enter never gets here.
            if let ClickEvent::Keyboard(_) = event {
                window.focus(&focus, cx);
                window.dispatch_action(Box::new(Confirm { secondary: false }), cx);
            }
        })
}
