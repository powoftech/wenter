//! Names and icons of apps. Windows takes a while to find them, so they arrive
//! in the background and the file name stands in until then.

use std::{collections::HashMap, sync::Arc, thread};

use gpui_kit::{prelude::*, *};
use image::{Frame, RgbaImage};
use wenter_core::config::{AppLocation, AppName, Config};
use wenter_windows::{AppIcon, AppInfo, AppLookup, OpenApp, open_apps};

#[derive(Default)]
pub struct Catalog {
    entries: HashMap<String, Entry>,
    _tasks: Vec<Task<()>>,
}

/// What is known about an app so far.
#[derive(Clone, Default)]
pub struct Entry {
    pub name: Option<SharedString>,
    pub icon: Option<Arc<RenderImage>>,
}

impl Catalog {
    /// Finds out about every app in the settings and every open one.
    pub fn load_all(config: &Config, cx: &mut Context<Self>) -> Self {
        let listed: Vec<_> = config
            .apps
            .iter()
            .map(|rule| (rule.name.clone(), rule.location.clone()))
            .collect();
        let mut catalog = Self::default();
        catalog.load(move || with_open_apps(listed, open_apps()), cx);
        catalog
    }

    /// Finds out about an app that was opened later.
    pub fn load_one(&mut self, app: &OpenApp, cx: &mut Context<Self>) {
        if !self.entries.contains_key(&key(&app.name)) {
            let app = (app.name.clone(), app.location.clone());
            self.load(move || vec![app], cx);
        }
    }

    pub fn get(&self, app: &AppName) -> Entry {
        self.entries.get(&key(app)).cloned().unwrap_or_default()
    }

    fn load(
        &mut self,
        apps: impl FnOnce() -> Vec<(AppName, Option<AppLocation>)> + Send + 'static,
        cx: &mut Context<Self>,
    ) {
        // Tests must not depend on what this PC has.
        if cfg!(test) {
            return;
        }
        let (send, found) = async_channel::unbounded();
        thread::spawn(move || {
            let Ok(lookup) = AppLookup::new() else {
                return;
            };
            for (name, location) in apps() {
                if let Some(info) = location.and_then(|location| lookup.get(&location))
                    && send.send_blocking((name, info)).is_err()
                {
                    return;
                }
            }
        });
        self._tasks.push(cx.spawn(async move |this, cx| {
            while let Ok((name, info)) = found.recv().await {
                let added = this.update(cx, |this, cx| {
                    this.entries.insert(key(&name), info.into());
                    cx.notify();
                });
                if added.is_err() {
                    return;
                }
            }
        }));
    }
}

impl From<AppInfo> for Entry {
    fn from(info: AppInfo) -> Self {
        Self {
            name: info.name.map(Into::into),
            icon: info.icon.and_then(to_image),
        }
    }
}

/// GPUI wants the same order of colors as Windows, whatever the type says.
fn to_image(icon: AppIcon) -> Option<Arc<RenderImage>> {
    let image = RgbaImage::from_raw(icon.width, icon.height, icon.pixels)?;
    Some(Arc::new(RenderImage::new(vec![Frame::new(image)])))
}

/// Like Windows, ignores upper and lower case.
fn key(app: &AppName) -> String {
    app.as_str().to_lowercase()
}

/// Rules written by hand don't say where the app is, but it may be open.
fn with_open_apps(
    mut listed: Vec<(AppName, Option<AppLocation>)>,
    open: Vec<OpenApp>,
) -> Vec<(AppName, Option<AppLocation>)> {
    for app in open {
        match listed.iter_mut().find(|(name, _)| *name == app.name) {
            // It is where it runs, even if it was somewhere else before.
            Some((_, location)) => *location = app.location.or_else(|| location.take()),
            None => listed.push((app.name, app.location)),
        }
    }
    listed
}

#[cfg(test)]
mod tests {
    use wenter_core::config::{AppLocation, AppName};
    use wenter_windows::OpenApp;

    use super::with_open_apps;

    #[test]
    fn open_apps_tell_where_listed_ones_are() {
        let place = |path: &str| AppLocation::program(path);
        let listed = vec![
            (AppName::new("a.exe"), None),
            (AppName::new("b.exe"), place(r"C:\old\b.exe")),
            (AppName::new("c.exe"), place(r"C:\c.exe")),
        ];
        let open = [
            ("A.exe", place(r"C:\a.exe")),
            ("b.exe", place(r"C:\new\b.exe")),
            ("c.exe", None),
            ("d.exe", None),
        ]
        .map(|(name, location)| OpenApp {
            name: AppName::new(name),
            location,
        });
        let places: Vec<_> = with_open_apps(listed, open.into())
            .into_iter()
            .map(|(_, location)| location)
            .collect();
        let expected = [
            place(r"C:\a.exe"),
            place(r"C:\new\b.exe"),
            place(r"C:\c.exe"),
            None,
        ];
        assert_eq!(places, expected);
    }
}
