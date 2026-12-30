//! Names and icons of apps. Windows takes a while to find them, so they arrive
//! in the background and the file name stands in until then.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    thread,
};

use async_channel::{SendError, Sender};
use gpui_kit::{Context, RenderImage, SharedString, Task};
use image::{Frame, RgbaImage};
use wenter_core::config::{AppLocation, AppName};
use wenter_windows::{AppIcon, AppInfo, AppLookup, OpenApp, open_apps};

use crate::store::Store;

#[derive(Default)]
pub struct Catalog {
    entries: HashMap<String, Entry>,
    open: Vec<OpenApp>,
    search: Option<Task<()>>,
}

/// What is known about an app so far.
#[derive(Clone, Default)]
pub struct Entry {
    pub name: Option<SharedString>,
    pub icon: Option<Arc<RenderImage>>,
}

/// What the search tells as it goes.
enum Found {
    Open(Vec<OpenApp>),
    Info(AppName, AppInfo),
}

impl Catalog {
    pub fn new(cx: &mut Context<Self>) -> Self {
        let mut catalog = Self::default();
        catalog.refresh(cx);
        catalog
    }

    pub fn get(&self, app: &AppName) -> Entry {
        self.entries.get(&key(app)).cloned().unwrap_or_default()
    }

    /// Those that were open when the window last came to the front.
    pub fn open_apps(&self) -> &[OpenApp] {
        &self.open
    }

    /// Looks for open apps again, and finds out about those in the settings and
    /// the open ones.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        // Tests must not depend on what this PC has.
        if cfg!(test) {
            return;
        }
        let listed: Vec<_> = Store::config(cx)
            .apps
            .iter()
            .map(|rule| (rule.name.clone(), rule.location.clone()))
            .collect();
        let known: HashSet<String> = self.entries.keys().cloned().collect();
        let (send, found) = async_channel::unbounded();
        thread::spawn(move || {
            // Fails once nobody listens, because a newer search has begun.
            let _ = search(listed, &known, &send);
        });
        self.search = Some(cx.spawn(async move |this, cx| {
            while let Ok(found) = found.recv().await {
                let added = this.update(cx, |this, cx| {
                    match found {
                        Found::Open(open) => this.open = open,
                        Found::Info(name, info) => {
                            this.entries.insert(key(&name), info.into());
                        }
                    }
                    cx.notify();
                });
                if added.is_err() {
                    return;
                }
            }
        }));
    }
}

fn search(
    listed: Vec<(AppName, Option<AppLocation>)>,
    known: &HashSet<String>,
    send: &Sender<Found>,
) -> Result<(), SendError<Found>> {
    let open = open_apps();
    send.send_blocking(Found::Open(open.clone()))?;
    let Ok(lookup) = AppLookup::new() else {
        return Ok(());
    };
    for (name, location) in with_open_apps(listed, open) {
        if !known.contains(&key(&name))
            && let Some(info) = location.and_then(|location| lookup.get(&location))
        {
            send.send_blocking(Found::Info(name, info))?;
        }
    }
    Ok(())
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
