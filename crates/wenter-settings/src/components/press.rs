//! Lets screen readers press what isn't on screen.

use std::rc::Rc;

use gpui_kit::{component::button::Button, prelude::*, *};

/// Like `on_click`, but also for screen readers.
///
/// GPUI turns their presses into a click where the control is. That misses it
/// when it is scrolled out of view, and a caption button leaves clicks to
/// Windows.
pub trait Press: Sized {
    fn on_press(self, press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self;
}

impl Press for Button {
    fn on_press(self, press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        /// GPUI Kit's button doesn't offer this by itself.
        struct Accessible(Button);

        impl InteractiveElement for Accessible {
            fn interactivity(&mut self) -> &mut Interactivity {
                self.0.interactivity()
            }
        }

        impl StatefulInteractiveElement for Accessible {}

        let press = Rc::new(press);
        let click = press.clone();
        let button = self.on_click(move |event, window, cx| click(event, window, cx));
        on_accessible_press(Accessible(button), move |window, cx| {
            press(&ClickEvent::default(), window, cx);
        })
        .0
    }
}

impl Press for base::Button {
    fn on_press(self, press: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        let press = Rc::new(press);
        let click = press.clone();
        let button = self.on_click(move |event, window, cx| click(event, window, cx));
        on_accessible_press(button, move |window, cx| {
            press(&ClickEvent::default(), window, cx);
        })
    }
}

/// Only for screen readers, on something that handles clicks another way.
pub fn on_accessible_press<E: StatefulInteractiveElement>(
    element: E,
    press: impl Fn(&mut Window, &mut App) + 'static,
) -> E {
    element.on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
        press(window, cx);
    })
}
