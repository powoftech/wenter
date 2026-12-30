//! Notices edits that someone else makes to the settings file.

use std::{path::Path, thread, time::Duration};

use async_channel::TrySendError;
use gpui_kit::{App, Task};
use wenter_windows::FolderWatch;

/// Editors often save in several steps. Wait for them to finish.
const SETTLE: Duration = Duration::from_millis(100);

/// Calls `changed` after the file may have changed, until the task is dropped.
pub fn watch(path: &Path, cx: &App, changed: impl Fn(&mut App) + 'static) -> Task<()> {
    let (send, changes) = async_channel::bounded(1);
    // Tests must not depend on when Windows reports a change.
    if let Some(folder) = path.parent().filter(|_| !cfg!(test)).map(Path::to_owned) {
        thread::spawn(move || {
            let Ok(watch) = FolderWatch::new(&folder) else {
                return;
            };
            while watch.wait().is_ok() {
                // A full channel means that a reload is due anyway.
                if let Err(TrySendError::Closed(())) = send.try_send(()) {
                    return;
                }
            }
        });
    }
    cx.spawn(async move |cx| {
        while changes.recv().await.is_ok() {
            cx.background_executor().timer(SETTLE).await;
            let _ = changes.try_recv();
            cx.update(&changed);
        }
    })
}
