use wenter_core::text::Language;

#[test]
fn picks_a_language_from_the_windows_tag() {
    for (tag, expected) in [
        ("vi-VN", Language::Vietnamese),
        ("vi", Language::Vietnamese),
        ("VI_vn", Language::Vietnamese),
        ("en-US", Language::English),
        ("vie-x", Language::English),
        ("fr-FR", Language::English),
        ("", Language::English),
    ] {
        assert_eq!(Language::from_tag(tag), expected, "{tag:?}");
    }
}

#[test]
fn menu_access_keys_do_not_clash() {
    for language in Language::ALL {
        let tray = &language.text().tray;
        for first in [tray.pause, tray.resume] {
            let mut keys = [first, tray.settings, tray.exit].map(|label| {
                let (_, rest) = label.split_once('&').expect("every item has an access key");
                rest.chars().next().unwrap().to_ascii_lowercase()
            });
            assert!(keys.iter().all(char::is_ascii_alphabetic), "{keys:?}");
            keys.sort_unstable();
            assert!(keys.windows(2).all(|pair| pair[0] != pair[1]), "{keys:?}");
        }
    }
}
