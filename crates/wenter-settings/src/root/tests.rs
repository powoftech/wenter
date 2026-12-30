use std::{path::PathBuf, time::Duration};

use gpui_kit::{
    AnyWindowHandle, AppContext, Bounds, ElementId, Entity, Render, TestAppContext, Window,
    WindowBounds, WindowOptions, px, size, test::TestWindowExt,
};
use wenter_core::{
    config::{
        self, AccentChoice, AccentPreset, Action, AppName, AppRule, AppSize, AutoSize, Config,
        Preset, SidebarState, Unit,
    },
    text::LanguageChoice,
};

use gpui_kit::component::WindowExt;

use super::SettingsRoot;
use crate::{
    components::{
        accent_picker::AccentPicker,
        preset_list::{PresetList, SizesOf},
    },
    pages::PageId,
    store::{Problem, Store},
};

/// The button that shows how to center a window.
const RECORD_CENTER: (&str, usize) = ("record-shortcut", Action::Center as usize);

/// A headless window whose changes are saved to a temporary folder.
struct Harness {
    folder: PathBuf,
    window: AnyWindowHandle,
}

impl Harness {
    async fn open<V: Render>(
        name: &str,
        build: fn(&mut Window, &mut gpui_kit::App) -> Entity<V>,
        cx: &mut TestAppContext,
    ) -> Self {
        let folder = std::env::temp_dir().join(format!("wenter-ui-{}-{name}", std::process::id()));
        let path = folder.join("config.toml");
        cx.update(|cx| {
            gpui_kit::init(cx);
            Store::install(path, Duration::ZERO, cx);
        });
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                Default::default(),
                size(px(900.), px(900.)),
            ))),
            ..Default::default()
        };
        let (window, _) = cx
            .update(|cx| gpui_kit::open_window(options, cx, build))
            .await
            .unwrap();
        Self { folder, window }
    }

    async fn open_settings(name: &str, cx: &mut TestAppContext) -> Self {
        let build = |window: &mut Window, cx: &mut gpui_kit::App| {
            cx.new(|cx| SettingsRoot::new(window, cx))
        };
        Self::open(name, build, cx).await
    }

    fn saved(&self) -> Config {
        config::load(&self.folder.join("config.toml")).unwrap()
    }
}

impl Drop for Harness {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

#[gpui_kit::test]
async fn recording_a_shortcut_saves_it(cx: &mut TestAppContext) {
    let harness = Harness::open_settings("shortcut", cx).await;
    cx.update_window(harness.window, |_, window, cx| {
        window.render_frame(cx);
        window.click(RECORD_CENTER, cx);
        window.press("shift-k", cx);
        assert_eq!(harness.saved(), Config::default(), "needs Ctrl, Alt or Win");
        window.press("ctrl-shift-k", cx);
    })
    .unwrap();
    assert_eq!(harness.saved().shortcut.keys.to_string(), "Ctrl+Shift+K");
}

#[gpui_kit::test]
async fn escape_cancels_recording(cx: &mut TestAppContext) {
    let harness = Harness::open_settings("escape", cx).await;
    cx.update_window(harness.window, |_, window, cx| {
        window.render_frame(cx);
        window.click(RECORD_CENTER, cx);
        window.press("escape", cx);
        window.press("ctrl-shift-k", cx);
    })
    .unwrap();
    assert_eq!(harness.saved(), Config::default());
}

#[gpui_kit::test]
async fn sizes_can_be_added_and_removed(cx: &mut TestAppContext) {
    let build = |window: &mut Window, cx: &mut gpui_kit::App| {
        cx.new(|cx| PresetList::new(SizesOf::AllApps, window, cx))
    };
    let harness = Harness::open("sizes", build, cx).await;
    cx.update_window(harness.window, |_, window, cx| {
        window.render_frame(cx);
        window.click("add-preset", cx);
        assert_eq!(harness.saved().size.presets.len(), 4);
        window
            .within(("preset", 0_usize))
            .click(("remove", 0_usize), cx);
    })
    .unwrap();
    let expected = [75, 60, 50].map(|percent| Preset::percent(percent, percent));
    assert_eq!(harness.saved().size.presets, expected);
}

#[gpui_kit::test]
async fn focus_stays_near_a_removed_size(cx: &mut TestAppContext) {
    let build = |window: &mut Window, cx: &mut gpui_kit::App| {
        cx.new(|cx| PresetList::new(SizesOf::AllApps, window, cx))
    };
    let harness = Harness::open("focus", build, cx).await;
    let sizes = || harness.saved().size.presets.len();
    cx.update_window(harness.window, |_, window, cx| {
        window.render_frame(cx);
        window
            .within(("preset", 0_usize))
            .click(("remove", 0_usize), cx);
        assert_eq!(sizes(), 2);
        window.press("enter", cx);
        assert_eq!(sizes(), 1, "the next Remove button has focus");
        window.press("enter", cx);
        assert_eq!(sizes(), 2, "Add has focus once Remove is disabled");
    })
    .unwrap();
}

#[gpui_kit::test]
async fn tab_leaves_recording(cx: &mut TestAppContext) {
    let harness = Harness::open_settings("tab", cx).await;
    cx.update_window(harness.window, |_, window, cx| {
        window.render_frame(cx);
        window.click(RECORD_CENTER, cx);
        window.press("tab", cx);
        window.press("ctrl-shift-k", cx);
    })
    .unwrap();
    assert_eq!(harness.saved(), Config::default());
}

#[gpui_kit::test]
async fn escape_keeps_focus_on_the_shortcut(cx: &mut TestAppContext) {
    let harness = Harness::open_settings("escape-focus", cx).await;
    cx.update_window(harness.window, |_, window, cx| {
        window.render_frame(cx);
        window.click(RECORD_CENTER, cx);
        window.press("escape", cx);
        window.press("enter", cx);
        window.press("ctrl-shift-k", cx);
    })
    .unwrap();
    assert_eq!(harness.saved().shortcut.keys.to_string(), "Ctrl+Shift+K");
}

#[gpui_kit::test]
async fn changing_the_language_changes_the_text(cx: &mut TestAppContext) {
    let harness = Harness::open_settings("language", cx).await;
    cx.update_window(harness.window, |_, window, cx| {
        for choice in [LanguageChoice::Vietnamese, LanguageChoice::English] {
            Store::edit(cx, |config| config.general.language = choice);
            window.render_frame(cx);
            assert!(std::ptr::eq(Store::text(cx), choice.language().text()));
            let keys = Config::default().shortcut.keys;
            let button = window.find(RECORD_CENTER);
            let action = (choice.language().text().triggers.action)(Action::Center);
            let expected = format!("{action}, {keys}");
            assert_eq!(button.label(), Some(expected.as_str()));
        }
    })
    .unwrap();
}

#[gpui_kit::test]
async fn tab_reaches_every_control(cx: &mut TestAppContext) {
    let harness = Harness::open_settings("reach", cx).await;
    cx.update_window(harness.window, |_, window, cx| {
        window.render_frame(cx);
        // The sidebar button, the page list, a switch, the key, two numbers and the shortcut.
        let mut presses = 0;
        while window.find(RECORD_CENTER).focused() != Some(true) {
            window.press("tab", cx);
            window.render_frame(cx);
            presses += 1;
            assert!(presses <= 7, "the shortcut is out of reach");
        }
        assert_eq!(presses, 7);
    })
    .unwrap();
}

#[gpui_kit::test]
async fn the_sidebar_collapses_and_is_remembered(cx: &mut TestAppContext) {
    let harness = Harness::open_settings("sidebar", cx).await;
    let sidebar = || harness.saved().appearance.sidebar;
    cx.update_window(harness.window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(sidebar(), SidebarState::Expanded);
        window.click("toggle-sidebar", cx);
        assert_eq!(sidebar(), SidebarState::Collapsed);
        window.render_frame(cx);
        window.press("tab", cx);
        for expected in [SidebarState::Expanded, SidebarState::Collapsed] {
            window.press("enter", cx);
            window.render_frame(cx);
            assert_eq!(sidebar(), expected, "the button keeps focus");
        }
    })
    .unwrap();
}

/// GPUI Kit numbers items that share an id.
fn page_item(page: PageId) -> ElementId {
    (ElementId::from(("page", page as usize)), "0").into()
}

#[gpui_kit::test]
async fn pages_open_with_and_without_names(cx: &mut TestAppContext) {
    let harness = Harness::open_settings("pages", cx).await;
    cx.update_window(harness.window, |_, window, cx| {
        for sidebar in [SidebarState::Expanded, SidebarState::Collapsed] {
            Store::edit(cx, |config| config.appearance.sidebar = sidebar);
            window.render_frame(cx);
            window.click(page_item(PageId::Appearance), cx);
            window.render_frame(cx);
            assert!(
                window.try_find(("accent", 0_usize)).is_some(),
                "{sidebar:?}"
            );
            window.click(page_item(PageId::Triggers), cx);
            window.render_frame(cx);
            assert!(window.try_find(RECORD_CENTER).is_some(), "{sidebar:?}");
        }
    })
    .unwrap();
}

/// Opens the General page's question. Settings are not at their defaults.
async fn ask_to_restore(name: &str, cx: &mut TestAppContext) -> Harness {
    let harness = Harness::open_settings(name, cx).await;
    cx.update_window(harness.window, |_, window, cx| {
        Store::edit(cx, |config| {
            config.size.presets = vec![Preset::percent(50, 50)];
            config.general.language = LanguageChoice::Vietnamese;
        });
        window.render_frame(cx);
        window.click(page_item(PageId::General), cx);
        window.render_frame(cx);
        window.click("restore-defaults", cx);
    })
    .unwrap();
    cx.run_until_parked();
    harness
}

#[gpui_kit::test]
async fn cancel_restores_nothing(cx: &mut TestAppContext) {
    let harness = ask_to_restore("restore-cancel", cx).await;
    let before = harness.saved();
    cx.update_window(harness.window, |_, window, cx| {
        window.render_frame(cx);
        window.click("cancel", cx);
    })
    .unwrap();
    cx.run_until_parked();
    assert_eq!(harness.saved(), before);
    assert_ne!(before, Config::default());
}

#[gpui_kit::test]
async fn restoring_resets_the_file_and_the_fields(cx: &mut TestAppContext) {
    let harness = ask_to_restore("restore", cx).await;
    cx.update_window(harness.window, |_, window, cx| {
        window.render_frame(cx);
        window.click("ok", cx);
    })
    .unwrap();
    cx.run_until_parked();
    assert_eq!(harness.saved(), Config::default());
    // The size list writes what it shows.
    cx.update_window(harness.window, |_, window, cx| {
        window.close_all_dialogs(cx);
        window.render_frame(cx);
        window.click(page_item(PageId::Size), cx);
        window.render_frame(cx);
        window.click("add-preset", cx);
    })
    .unwrap();
    let expected = [90, 75, 60, 50].map(|percent| Preset::percent(percent, percent));
    assert_eq!(harness.saved().size.presets, expected);
}

#[gpui_kit::test]
async fn restoring_repairs_a_broken_file(cx: &mut TestAppContext) {
    let harness = Harness::open_settings("restore-broken", cx).await;
    let file = harness.folder.join("config.toml");
    cx.update_window(harness.window, |_, _, cx| {
        Store::edit(cx, |config| config.tap.presses = 2);
        std::fs::write(&file, "[tap").unwrap();
        Store::install(file.clone(), Duration::ZERO, cx);
        assert_eq!(
            Store::global(cx).read(cx).problem(),
            Some(&Problem::Unreadable)
        );
        Store::restore_defaults(cx);
    })
    .unwrap();
    let problem = cx.update(|cx| Store::global(cx).read(cx).problem().cloned());
    assert_eq!(problem, None);
    assert_eq!(harness.saved(), Config::default());
    assert!(std::fs::read_to_string(&file).unwrap().contains("[tap]"));
}

async fn open_accents(name: &str, cx: &mut TestAppContext) -> Harness {
    let build =
        |window: &mut Window, cx: &mut gpui_kit::App| cx.new(|cx| AccentPicker::new(window, cx));
    Harness::open(name, build, cx).await
}

#[gpui_kit::test]
async fn accents_can_be_picked_with_mouse_and_keyboard(cx: &mut TestAppContext) {
    let harness = open_accents("accent", cx).await;
    let accent = || harness.saved().appearance.accent;
    cx.update_window(harness.window, |_, window, cx| {
        window.render_frame(cx);
        window.click(("accent", 2_usize), cx);
        assert_eq!(accent(), AccentChoice::Preset(AccentPreset::Purple));
        window.render_frame(cx);
        window.press("right", cx);
        assert_eq!(accent(), AccentChoice::Preset(AccentPreset::Pink));
        window.click(("accent", 0_usize), cx);
        assert_eq!(accent(), AccentChoice::System);
    })
    .unwrap();
}

#[gpui_kit::test]
async fn a_custom_accent_needs_a_valid_code(cx: &mut TestAppContext) {
    let harness = open_accents("custom", cx).await;
    let accent = || harness.saved().appearance.accent;
    // Events from the code field arrive after each update.
    let mut step = |keys: &[&str], typed: &str| {
        cx.update_window(harness.window, |_, window, cx| {
            window.render_frame(cx);
            for key in keys {
                window.press(key, cx);
                window.render_frame(cx);
            }
            if !typed.is_empty() {
                window.input(typed, cx);
            }
        })
        .unwrap();
    };
    step(&["tab", "tab", "enter"], "");
    // Past the three sliders.
    step(&["tab", "tab", "tab", "tab", "ctrl-a"], "#12345");
    step(&["enter"], "");
    assert_eq!(accent(), AccentChoice::System);
    step(&[], "6");
    assert_eq!(accent(), AccentChoice::Custom("#123456".parse().unwrap()));
    // The button that opened it has focus again, so Enter opens it again.
    step(&["escape", "enter"], "");
    step(&["tab", "tab", "tab", "right"], "");
    let AccentChoice::Custom(color) = accent() else {
        panic!("the lightness slider saves a custom color");
    };
    assert_ne!(color.to_string(), "#123456");
}

#[gpui_kit::test]
async fn keys_of_another_action_are_refused(cx: &mut TestAppContext) {
    let harness = Harness::open_settings("shared", cx).await;
    let undo = ("record-shortcut", Action::Undo as usize);
    cx.update_window(harness.window, |_, window, cx| {
        window.render_frame(cx);
        window.click(undo, cx);
        window.press("ctrl-alt-c", cx);
        assert_eq!(harness.saved(), Config::default());
        window.press("ctrl-alt-u", cx);
        assert_eq!(harness.saved().undo.keys.to_string(), "Ctrl+Alt+U");
        // Free once nothing uses them.
        Store::edit(cx, |config| config.shortcut.enabled = false);
        window.render_frame(cx);
        window.click(undo, cx);
        window.press("ctrl-alt-c", cx);
        assert_eq!(harness.saved().undo.keys.to_string(), "Ctrl+Alt+C");
    })
    .unwrap();
}

#[gpui_kit::test]
async fn edits_made_elsewhere_are_kept(cx: &mut TestAppContext) {
    let harness = Harness::open_settings("reload", cx).await;
    let file = harness.folder.join("config.toml");
    cx.update_window(harness.window, |_, _, cx| {
        Store::edit(cx, |config| config.tap.presses = 2);
        let mut edited = harness.saved();
        edited.size.presets = vec![Preset::percent(40, 40)];
        config::save(&file, &edited).unwrap();
        Store::reload(cx);
        assert_eq!(Store::config(cx), &edited);
    })
    .unwrap();
    cx.run_until_parked();
    // The size list writes what it shows.
    cx.update_window(harness.window, |_, window, cx| {
        window.render_frame(cx);
        window.click(page_item(PageId::Size), cx);
        window.render_frame(cx);
        window.click("add-preset", cx);
    })
    .unwrap();
    let saved = harness.saved();
    assert_eq!(saved.size.presets, [40, 50].map(|p| Preset::percent(p, p)));
    assert_eq!(saved.tap.presses, 2);
}

#[gpui_kit::test]
async fn a_mistake_made_elsewhere_keeps_the_settings(cx: &mut TestAppContext) {
    let harness = Harness::open_settings("reload-broken", cx).await;
    let file = harness.folder.join("config.toml");
    cx.update_window(harness.window, |_, _, cx| {
        let problem = |cx: &gpui_kit::App| Store::global(cx).read(cx).problem().cloned();
        Store::edit(cx, |config| config.tap.presses = 2);
        let good = std::fs::read_to_string(&file).unwrap();
        std::fs::write(&file, "[tap").unwrap();
        Store::reload(cx);
        assert_eq!(problem(cx), Some(Problem::NotReloaded));
        assert_eq!(Store::config(cx).tap.presses, 2);
        std::fs::write(&file, good).unwrap();
        Store::reload(cx);
        assert_eq!(problem(cx), None);
    })
    .unwrap();
}

#[gpui_kit::test]
async fn apps_can_be_changed_and_removed(cx: &mut TestAppContext) {
    let harness = Harness::open_settings("apps", cx).await;
    cx.update_window(harness.window, |_, window, cx| {
        Store::edit(cx, |config| {
            config.apps = ["a.exe", "b.exe"]
                .map(|name| AppRule::new(AppName::new(name), None))
                .to_vec();
        });
        window.render_frame(cx);
        window.click(page_item(PageId::Apps), cx);
        window.render_frame(cx);
        for app in [1_usize, 2] {
            window.within(("group", app)).click("toggle-app", cx);
        }
        window.render_frame(cx);
        window
            .within(("group", 1_usize))
            .within(("item", 2_usize))
            .click("switch", cx);
        window
            .within(("group", 2_usize))
            .within(("item", 3_usize))
            .click("switch", cx);
        window
            .within(("group", 2_usize))
            .within(("item", 4_usize))
            .click("switch", cx);
        let rules: Vec<_> = harness
            .saved()
            .apps
            .iter()
            .map(|rule| (rule.new_windows, rule.restored_windows, rule.triggers))
            .collect();
        assert_eq!(rules, [(true, false, true), (false, true, false)]);
        window.within(("group", 1_usize)).click("remove-app", cx);
        assert_eq!(harness.saved().apps.len(), 1);
        window.render_frame(cx);
        assert_eq!(window.find("add-app").focused(), Some(true));
    })
    .unwrap();
}

#[gpui_kit::test]
async fn options_for_automatic_centering_need_their_switch(cx: &mut TestAppContext) {
    let harness = Harness::open_settings("automatic", cx).await;
    let new_windows = || harness.saved().new_windows;
    cx.update_window(harness.window, |_, window, cx| {
        window.render_frame(cx);
        window.click(page_item(PageId::Automatic), cx);
        window.render_frame(cx);
        let click = |window: &mut Window, cx: &mut gpui_kit::App, group: usize, item: usize| {
            window
                .within(("group", group))
                .within(("item", item))
                .click("switch", cx);
            window.render_frame(cx);
        };
        click(window, cx, 0, 2);
        assert!(!new_windows().dialogs, "it is disabled");
        click(window, cx, 0, 0);
        assert!(new_windows().enabled);
        assert!(!harness.saved().restored_windows.enabled);
        click(window, cx, 0, 2);
        assert!(new_windows().dialogs);
        click(window, cx, 1, 0);
        assert!(harness.saved().restored_windows.enabled);
        window
            .within(("group", 1_usize))
            .within(("item", 1_usize))
            .click("choice", cx);
    })
    .unwrap();
    for key in ["down", "enter"] {
        cx.run_until_parked();
        cx.update_window(harness.window, |_, window, cx| {
            window.render_frame(cx);
            window.press(key, cx);
        })
        .unwrap();
    }
    cx.run_until_parked();
    let saved = harness.saved();
    assert_eq!(saved.restored_windows.size, AutoSize::First);
    assert_eq!(saved.new_windows.size, AutoSize::Keep);
}

#[gpui_kit::test]
async fn a_size_can_switch_to_pixels_and_back(cx: &mut TestAppContext) {
    let build = |window: &mut Window, cx: &mut gpui_kit::App| {
        cx.new(|cx| PresetList::new(SizesOf::AllApps, window, cx))
    };
    let harness = Harness::open("units", build, cx).await;
    let mut step = |act: &dyn Fn(&mut Window, &mut gpui_kit::App)| {
        cx.update_window(harness.window, |_, window, cx| {
            window.render_frame(cx);
            act(window, cx);
        })
        .unwrap();
        cx.run_until_parked();
    };
    let first = || harness.saved().size.presets[0];
    let open = |window: &mut Window, cx: &mut gpui_kit::App| {
        window.within(("preset", 0_usize)).click("choice", cx);
    };
    // The menu starts at the current unit.
    step(&open);
    step(&|window, cx| window.press("down", cx));
    step(&|window, cx| window.press("enter", cx));
    let pixels = first();
    assert_eq!(pixels.unit, Unit::Pixels);
    assert!(pixels.width > 100, "it is converted");
    step(&open);
    step(&|window, cx| window.press("down", cx));
    step(&|window, cx| window.press("enter", cx));
    assert_eq!(first(), Preset::percent(90, 90));
}

#[gpui_kit::test]
async fn an_app_can_have_its_own_sizes(cx: &mut TestAppContext) {
    let harness = Harness::open_settings("app-sizes", cx).await;
    let shared = Config::default().size.presets;
    cx.update_window(harness.window, |_, window, cx| {
        Store::edit(cx, |config| {
            let mut rule = AppRule::new(AppName::new("a.exe"), None);
            rule.size = AppSize::Own;
            rule.presets = vec![Preset::pixels(800, 600)];
            config.apps = vec![rule];
        });
        window.render_frame(cx);
        window.click(page_item(PageId::Apps), cx);
        window.render_frame(cx);
        assert!(window.try_find("add-preset").is_none(), "it starts closed");
        window.click("toggle-app", cx);
        window.render_frame(cx);
        window.click("add-preset", cx);
        let saved = harness.saved();
        let expected = [Preset::pixels(800, 600), Preset::percent(50, 50)];
        assert_eq!(saved.apps[0].presets, expected);
        assert_eq!(saved.size.presets, shared, "others keep theirs");

        // Someone edits the file meanwhile.
        let mut edited = saved;
        edited.apps[0].presets = vec![Preset::percent(30, 30)];
        config::save(&harness.folder.join("config.toml"), &edited).unwrap();
        Store::reload(cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(harness.window, |_, window, cx| {
        window.render_frame(cx);
        window.click("add-preset", cx);
        let expected = [30, 50].map(|percent| Preset::percent(percent, percent));
        assert_eq!(harness.saved().apps[0].presets, expected);
        window.render_frame(cx);
        window.click("toggle-app", cx);
        window.render_frame(cx);
        assert!(window.try_find("add-preset").is_none(), "it closes again");
    })
    .unwrap();
}
