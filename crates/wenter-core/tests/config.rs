use std::{fs, path::PathBuf};

use wenter_core::{
    config::{
        self, AccentChoice, AccentPreset, Action, AppLocation, AppName, AppRule, Appearance,
        AutoSize, Config, ModeChoice, NewWindows, Occasion, Preset, RestoredWindows, Rgb,
        SidebarState, StoreError, TapKey,
    },
    shortcut::{Shortcut, ShortcutError},
    text::LanguageChoice,
};

/// A file in its own temporary folder, removed afterwards.
struct TempFile(PathBuf);

impl TempFile {
    fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("wenter-{}-{name}", std::process::id()));
        Self(folder.join("config.toml"))
    }

    fn with(name: &str, text: &str) -> Self {
        let file = Self::new(name);
        fs::create_dir_all(file.0.parent().unwrap()).unwrap();
        fs::write(&file.0, text).unwrap();
        file
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(self.0.parent().unwrap());
    }
}

#[test]
fn missing_file_gives_defaults() {
    assert_eq!(
        config::load(&TempFile::new("missing").0).unwrap(),
        Config::default()
    );
}

#[test]
fn partial_file_keeps_other_defaults() {
    let file = TempFile::with("partial", "\u{feff}[tap]\nkey = \"LeftCtrl\"\n");
    let mut expected = Config::default();
    expected.tap.key = TapKey::LeftCtrl;
    assert_eq!(config::load(&file.0).unwrap(), expected);
}

#[test]
fn out_of_range_values_are_clamped() {
    let file = TempFile::with(
        "range",
        "[tap]\npresses = 99\ntimeout_ms = 1\n[size]\npresets = [{ width = 5, height = 200 }]\n",
    );
    let loaded = config::load(&file.0).unwrap();
    assert_eq!((loaded.tap.presses, loaded.tap.timeout_ms), (4, 300));
    assert_eq!(loaded.size.presets, [Preset::percent(20, 100)]);
}

#[test]
fn empty_and_overlong_preset_lists_are_fixed() {
    let empty = TempFile::with("empty", "[size]\npresets = []\n");
    assert_eq!(config::load(&empty.0).unwrap(), Config::default());

    let mut long = Config::default();
    long.size.presets = vec![Preset::percent(50, 50); 20];
    assert_eq!(long.normalized().size.presets.len(), config::MAX_PRESETS);
}

#[test]
fn invalid_files_are_errors() {
    for (name, text) in [
        ("syntax", "[tap"),
        ("color", "[appearance]\naccent = \"#12345\"\n"),
        ("mode", "[appearance]\nmode = \"blue\"\n"),
        ("shortcut", "[shortcut]\nkeys = \"C\"\n"),
    ] {
        let file = TempFile::with(name, text);
        assert!(
            matches!(config::load(&file.0), Err(StoreError::Parse(_))),
            "{name}"
        );
    }
}

#[test]
fn saves_and_reloads() {
    let file = TempFile::new("round-trip");
    let mut changed = Config::default();
    changed.shortcut.keys = "Win+Shift+F5".parse().unwrap();
    changed.size.presets = vec![Preset::percent(80, 70)];
    config::save(&file.0, &Config::default()).unwrap();
    config::save(&file.0, &changed).unwrap();
    assert_eq!(config::load(&file.0).unwrap(), changed);
    assert_eq!(fs::read_dir(file.0.parent().unwrap()).unwrap().count(), 1);
}

#[test]
fn shortcuts_parse_and_print() {
    let parse = |text: &str| text.parse::<Shortcut>();
    assert_eq!(parse(" alt + control+c").unwrap(), Shortcut::default());
    assert_eq!(Shortcut::default().to_string(), "Ctrl+Alt+C");
    assert_eq!(parse("Ctrl+F5").unwrap().key().virtual_key(), 0x74);
    assert_eq!(parse("Shift+C"), Err(ShortcutError::MissingModifier));
    assert_eq!(parse("Ctrl+Alt"), Err(ShortcutError::MissingKey));
    for bad in ["Ctrl+F12", "Ctrl+F25", "Ctrl+A+B", "Ctrl+é", "Ctrl+Fx"] {
        assert!(
            matches!(parse(bad), Err(ShortcutError::UnsupportedKey(_))),
            "{bad}"
        );
    }
}

#[test]
fn language_is_optional_and_saved_as_a_short_code() {
    let file = TempFile::with("old", "[general]\nstart_at_login = false\n");
    let mut config = config::load(&file.0).unwrap();
    assert_eq!(config.general.language, LanguageChoice::System);

    config.general.language = LanguageChoice::Vietnamese;
    config::save(&file.0, &config).unwrap();
    assert!(
        fs::read_to_string(&file.0)
            .unwrap()
            .contains("language = \"vi\"")
    );
    assert_eq!(config::load(&file.0).unwrap(), config);
}

#[test]
fn every_look_survives_saving() {
    let accents = [
        AccentChoice::System,
        AccentChoice::Custom(Rgb([0x00, 0xAB, 0x0F])),
    ]
    .into_iter()
    .chain(AccentPreset::ALL.map(AccentChoice::Preset));
    let file = TempFile::new("look");
    for accent in accents {
        for mode in ModeChoice::ALL {
            let config = Config {
                appearance: Appearance {
                    mode,
                    accent,
                    sidebar: SidebarState::Collapsed,
                },
                ..Config::default()
            };
            config::save(&file.0, &config).unwrap();
            assert_eq!(config::load(&file.0).unwrap(), config);
        }
    }
}

#[test]
fn colors_parse_and_print() {
    let parse = |text: &str| text.parse::<Rgb>();
    assert_eq!(parse(" #7a4fc0").unwrap().to_string(), "#7A4FC0");
    assert_eq!(parse("7A4FC0"), parse("#7a4fc0"));
    for bad in ["", "#", "#fff", "+12345", "#7A4FC0F", "#7A4FCG", "#éééé"] {
        assert!(parse(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn settings_open_at_the_first_start_or_when_asked_to() {
    let file = TempFile::new("first-start");
    let mut config = Config::default();
    assert!(config::opens_settings_at_start(&file.0, &config));
    config::remember_start(&file.0).unwrap();
    assert!(!config::opens_settings_at_start(&file.0, &config));
    config.general.open_settings_on_start = true;
    assert!(config::opens_settings_at_start(&file.0, &config));
}

#[test]
fn files_from_before_an_option_existed_still_load() {
    let file = TempFile::with(
        "older",
        "[general]\nstart_at_login = false\nlanguage = \"vi\"\n",
    );
    let general = config::load(&file.0).unwrap().general;
    assert!(!general.open_settings_on_start);
    assert!(!general.start_at_login);
}

#[test]
fn settings_from_0_1_0_load_as_they_are() {
    let file = TempFile::with(
        "0.1.0",
        "version = 1\n[tap]\npresses = 2\n[shortcut]\nenabled = false\nkeys = \"Ctrl+F5\"\n\
         [[size.presets]]\nwidth = 80\nheight = 70\n[appearance]\nmode = \"dark\"\n",
    );
    let loaded = config::load(&file.0).unwrap();
    assert_eq!(loaded.tap.presses, 2);
    assert_eq!(loaded.shortcut.keys.to_string(), "Ctrl+F5");
    assert_eq!(loaded.size.presets, [Preset::percent(80, 70)]);
    let new = Config::default();
    assert_eq!(loaded.undo, new.undo);
    assert_eq!(loaded.next_monitor, new.next_monitor);
    assert_eq!(loaded.new_windows, NewWindows::default());
    assert_eq!(loaded.restored_windows, RestoredWindows::default());
    assert!(!loaded.centers_automatically(), "nothing moves unasked");
    assert!(loaded.apps.is_empty());
}

#[test]
fn each_shortcut_has_its_own_defaults() {
    let file = TempFile::with(
        "shortcuts",
        "[undo]\nenabled = false\n[next_monitor]\nkeys = \"Win+F2\"\n",
    );
    let loaded = config::load(&file.0).unwrap();
    assert_eq!(loaded.undo.keys.to_string(), "Ctrl+Alt+Z");
    assert!(!loaded.undo.enabled && loaded.next_monitor.enabled);
    assert_eq!(loaded.next_monitor.keys.to_string(), "Win+F2");
}

#[test]
fn shared_keys_are_noticed_only_while_in_use() {
    let mut config = Config::default();
    for action in Action::ALL {
        assert_eq!(config.shares_keys_with(action), None, "{action:?}");
    }
    config.trigger_mut(Action::Undo).keys = Shortcut::default();
    assert_eq!(config.shares_keys_with(Action::Undo), Some(Action::Center));
    assert_eq!(config.shares_keys_with(Action::Center), Some(Action::Undo));
    config.shortcut.enabled = false;
    assert_eq!(config.shares_keys_with(Action::Undo), None);
}

#[test]
fn app_rules_load_save_and_match_like_windows() {
    let file = TempFile::with(
        "apps",
        "[new_windows]\nenabled = true\nsize = \"first\"\n\
         [[apps]]\nname = \" Chrome.exe \"\n\
         [[apps]]\nname = \"CHROME.EXE\"\ntriggers = false\n\
         [[apps]]\nname = \"C:\\\\game.exe\"\n\
         [[apps]]\nname = \"\"\n\
         [[apps]]\nname = \"game.exe\"\nnew_windows = true\ntriggers = false\n",
    );
    let loaded = config::load(&file.0).unwrap();
    assert_eq!(loaded.new_windows.size, AutoSize::First);
    let names: Vec<_> = loaded.apps.iter().map(|rule| rule.name.as_str()).collect();
    assert_eq!(names, ["Chrome.exe", "game.exe"]);
    let chrome = loaded.app(&AppName::new("chrome.EXE")).unwrap();
    assert!(chrome.triggers && !chrome.new_windows);
    let game = loaded.app(&AppName::new("game.exe")).unwrap();
    assert!(!game.triggers && game.new_windows);
    assert_eq!(loaded.app(&AppName::new("other.exe")), None);

    config::save(&file.0, &loaded).unwrap();
    assert_eq!(config::load(&file.0).unwrap(), loaded);
}

#[test]
fn the_app_list_has_a_limit() {
    let config = Config {
        apps: (0..500)
            .map(|n| AppRule::new(AppName::new(&format!("{n}.exe")), None))
            .collect(),
        ..Config::default()
    };
    assert_eq!(config.normalized().apps.len(), config::MAX_APPS);
}

#[test]
fn sizes_in_pixels_and_percent_share_a_list() {
    let file = TempFile::with(
        "units",
        "[size]\npresets = [{ width = 90, height = 1000 }, { width = 1280, height = 720, unit = \"px\" }, \
         { width = 10, height = 60000, unit = \"px\" }]\n",
    );
    let loaded = config::load(&file.0).unwrap();
    let expected = [
        Preset::percent(90, 100),
        Preset::pixels(1280, 720),
        Preset::pixels(200, 8000),
    ];
    assert_eq!(loaded.size.presets, expected);
    config::save(&file.0, &loaded).unwrap();
    assert_eq!(config::load(&file.0).unwrap(), loaded);
    assert_eq!(
        fs::read_to_string(&file.0).unwrap().matches("unit").count(),
        2,
        "percent stays as older versions wrote it"
    );
}

#[test]
fn sizes_are_written_short() {
    let written = [
        Preset::percent(75, 75),
        Preset::percent(75, 60),
        Preset::pixels(1280, 720),
        Preset::pixels(800, 800),
    ]
    .map(|preset| preset.to_string());
    assert_eq!(written, ["75%", "75 × 60%", "1280 × 720", "800 × 800"]);
}

#[test]
fn apps_can_have_their_own_sizes() {
    let file = TempFile::with(
        "app-sizes",
        "[size]\nresize = false\nforce_non_resizable = true\n\
         [[apps]]\nname = \"shared.exe\"\n\
         [[apps]]\nname = \"keep.exe\"\nsize = \"keep\"\n\
         [[apps]]\nname = \"own.exe\"\nsize = \"own\"\npresets = [{ width = 1, height = 50 }]\n\
         [[apps]]\nname = \"none.exe\"\nsize = \"own\"\n",
    );
    let mut config = config::load(&file.0).unwrap();
    let size = |config: &Config, name| config.size_for(config.app(&AppName::new(name)));
    assert_eq!(size(&config, "other.exe"), config.size);
    assert_eq!(size(&config, "shared.exe"), config.size);
    let own = size(&config, "own.exe");
    assert!(own.resize && own.force_non_resizable);
    assert_eq!(own.presets, [Preset::percent(20, 50)]);
    assert_eq!(
        size(&config, "none.exe").presets,
        Config::default().size.presets
    );
    config.size.resize = true;
    assert!(!size(&config, "keep.exe").resize);
}

#[test]
fn only_places_on_this_pc_are_looked_up() {
    for good in [r"C:\Program Files\App\app.exe", r"d:\ứng dụng.exe"] {
        assert!(AppLocation::program(good).is_some(), "{good}");
    }
    for bad in [
        "",
        "app.exe",
        r"\\server\share\app.exe",
        r"\\?\C:\app.exe",
        "C:app.exe",
        r"C:\",
        "//server/share",
        "C:\\a\u{0}b",
        r"shell:Downloads",
        "https://example.com",
    ] {
        assert!(AppLocation::program(bad).is_none(), "{bad}");
    }
    assert!(AppLocation::store_app("Microsoft.Paint_8wekyb3d8bbwe!App").is_some());
    for bad in ["", "Paint", r"..\x!App", r"\\server\x!App"] {
        assert!(AppLocation::store_app(bad).is_none(), "{bad}");
    }

    let file = TempFile::with(
        "location",
        "[[apps]]\nname = \"a.exe\"\nlocation = '\\\\server\\share\\a.exe'\n\
         [[apps]]\nname = \"b.exe\"\nlocation = 'C:\\b.exe'\n",
    );
    let apps = config::load(&file.0).unwrap().apps;
    assert_eq!(apps[0].location, None, "the rule stays");
    assert_eq!(apps[1].location, AppLocation::program(r"C:\b.exe"));
}

#[test]
fn automatic_centering_follows_each_occasion_and_app() {
    let file = TempFile::with(
        "automatic",
        "[new_windows]\nenabled = true\n[restored_windows]\nenabled = true\nsize = \"first\"\n\
         [[apps]]\nname = \"listed.exe\"\n\
         [[apps]]\nname = \"new.exe\"\nnew_windows = true\n\
         [[apps]]\nname = \"restored.exe\"\nrestored_windows = true\nsize = \"keep\"\n",
    );
    let mut config = config::load(&file.0).unwrap();
    config::save(&file.0, &config).unwrap();
    assert_eq!(config::load(&file.0).unwrap(), config);
    // Whether windows are resized, or `None` when they are left alone.
    let resizes = |config: &Config, name| {
        [Occasion::Opened, Occasion::Restored].map(|occasion| {
            config
                .automatic_size(occasion, config.app(&AppName::new(name)))
                .map(|size| size.resize)
        })
    };
    assert_eq!(resizes(&config, "other.exe"), [Some(false), Some(true)]);
    assert_eq!(resizes(&config, "listed.exe"), [None, None]);
    assert_eq!(resizes(&config, "new.exe"), [Some(false), None]);
    assert_eq!(resizes(&config, "restored.exe"), [None, Some(false)]);
    config.size.resize = false;
    assert_eq!(resizes(&config, "other.exe"), [Some(false), Some(false)]);
    config.restored_windows.enabled = false;
    assert_eq!(resizes(&config, "other.exe"), [Some(false), None]);
    assert!(config.centers_automatically());
}
