use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    Collapsible, Icon,
    button::{Button, ButtonVariants},
    h_flex,
    sidebar::{Sidebar, SidebarItem, SidebarMenu, SidebarMenuItem},
};
use gpui_kit::{prelude::*, *};
use wenter_core::config::SidebarState;

use crate::{pages::PageId, store::Store, theme};

const WIDTH: Pixels = px(260.);
/// Leaves room for the page when the text is very large.
const MAX_WIDTH: Pixels = px(384.);
/// One square row and the sidebar's own padding. GPUI Kit's collapsed width
/// doesn't grow with the text, which would cut off the icons.
const COLLAPSED_WIDTH: Pixels = px(60.);
/// Room around the rows for the focus outline, which the list would cut off.
const OUTLINE_ROOM: Pixels = px(4.);
const TEXT_SIZE: Rems = rems(1.);
const ICON_SIZE: Rems = rems(1.25);
const ICON_GAP: Rems = rems(0.75);
const ROW_HEIGHT: Rems = rems(2.25);

type OnSelect = Rc<dyn Fn(PageId, &mut App)>;

/// The list of pages, which collapses to icons.
#[derive(IntoElement)]
pub struct Navigation {
    selected: PageId,
    on_select: OnSelect,
}

impl Navigation {
    pub fn new(selected: PageId, on_select: impl Fn(PageId, &mut App) + 'static) -> Self {
        Self {
            selected,
            on_select: Rc::new(on_select),
        }
    }
}

impl RenderOnce for Navigation {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Kept here, because the sidebar's own ids change as it slides and the
        // button would lose focus.
        let focus = window
            .use_keyed_state("toggle-focus", cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let text = Store::text(cx);
        let collapsed = Store::config(cx).appearance.sidebar == SidebarState::Collapsed;
        let (icon, name, next) = if collapsed {
            let name = text.window.expand_sidebar;
            (IconName::PanelLeftOpen, name, SidebarState::Expanded)
        } else {
            let name = text.window.collapse_sidebar;
            (IconName::PanelLeftClose, name, SidebarState::Collapsed)
        };
        let scale = theme::text_scale(cx);
        let width = if collapsed {
            COLLAPSED_WIDTH * scale + OUTLINE_ROOM * 2.
        } else {
            (WIDTH * scale).min(MAX_WIDTH)
        };
        let items = PageId::ALL.map(|page| {
            let on_select = self.on_select.clone();
            let mut item = SidebarMenuItem::new(page.title(text));
            // A row would cut off its own focus outline.
            item.style().overflow.x = Some(Overflow::Visible);
            item.id(("page", page as usize))
                .icon(Icon::new(page.icon()).size(ICON_SIZE))
                .text_size(TEXT_SIZE)
                .gap_x(ICON_GAP)
                // GPUI Kit sets a smaller height of its own.
                .min_h(ROW_HEIGHT)
                .active(page == self.selected)
                .on_click(move |_, _, cx| on_select(page, cx))
        });
        Sidebar::new("navigation")
            .w(width)
            .border_0()
            .header(
                h_flex().flex_1().px(OUTLINE_ROOM).child(
                    Button::new("toggle-sidebar")
                        .track_focus(&focus)
                        // A child, because a button resizes its own icon.
                        .child(Icon::new(icon).size(ICON_SIZE))
                        .ghost()
                        .size(ROW_HEIGHT)
                        .p_0()
                        .tooltip(name)
                        .on_click(move |_, _, cx| {
                            Store::edit(cx, |config| config.appearance.sidebar = next);
                        }),
                ),
            )
            .child(PageList {
                name: text.window.pages,
                menu: SidebarMenu::new().children(items).collapsed(collapsed),
            })
    }
}

/// Gives the menu a name, which it can't have itself.
#[derive(Clone)]
struct PageList {
    name: &'static str,
    menu: SidebarMenu,
}

impl Collapsible for PageList {
    fn is_collapsed(&self) -> bool {
        self.menu.is_collapsed()
    }

    /// The sidebar never collapses by itself, so the menu keeps its own state.
    fn collapsed(self, _: bool) -> Self {
        self
    }
}

impl SidebarItem for PageList {
    fn render(
        self,
        id: impl Into<ElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        div()
            .id("pages")
            .role(Role::Group)
            .aria_label(self.name)
            .p(OUTLINE_ROOM)
            .child(self.menu.render(id, window, cx))
    }
}
