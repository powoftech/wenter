//! Writes the settings file without keeping the window waiting. Edits that
//! follow each other closely, as while typing a number, become one write.

use std::{
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

use gpui_kit::*;
use wenter_core::config::{self, Config, StoreError};

/// Tells how a write went.
pub struct Saved(pub Result<(), StoreError>);

pub struct Saver {
    delay: Duration,
    file: Arc<File>,
    /// Not known to be written yet.
    pending: Option<Edit>,
    edits: usize,
    /// Runs while there is something to write.
    task: Option<Task<()>>,
}

#[derive(Clone)]
struct Edit {
    /// Counts up, so that newer ones can be told from older ones.
    number: usize,
    config: Config,
}

struct File {
    path: PathBuf,
    /// The number of the edit that was written last.
    written: Mutex<usize>,
}

impl File {
    /// One write happens at a time, and an older one never replaces a newer one.
    fn write(&self, edit: &Edit) -> Result<(), StoreError> {
        let mut written = self.written.lock().unwrap_or_else(PoisonError::into_inner);
        if *written < edit.number {
            config::save(&self.path, &edit.config)?;
            *written = edit.number;
        }
        Ok(())
    }
}

impl EventEmitter<Saved> for Saver {}

impl Saver {
    /// Waits this long for more edits before it writes.
    pub fn new(path: PathBuf, delay: Duration) -> Self {
        Self {
            delay,
            file: Arc::new(File {
                path,
                written: Mutex::new(0),
            }),
            pending: None,
            edits: 0,
            task: None,
        }
    }

    /// Writes this soon, unless something newer comes first.
    pub fn save(&mut self, config: Config, cx: &mut Context<Self>) {
        self.edits += 1;
        self.pending = Some(Edit {
            number: self.edits,
            config,
        });
        if self.delay.is_zero() {
            self.flush(cx);
        } else if self.task.is_none() {
            self.task = Some(cx.spawn(Self::write_all));
        }
    }

    async fn write_all(this: WeakEntity<Self>, cx: &mut AsyncApp) {
        let Ok((delay, file)) = this.read_with(cx, |this, _| (this.delay, this.file.clone()))
        else {
            return;
        };
        loop {
            cx.background_executor().timer(delay).await;
            // It stays pending until it is written, in case the window closes.
            let Ok(Some(edit)) = this.read_with(cx, |this, _| this.pending.clone()) else {
                break;
            };
            let (file, number) = (file.clone(), edit.number);
            let result = cx
                .background_executor()
                .spawn(async move { file.write(&edit) })
                .await;
            let done = this.update(cx, |this, cx| {
                this.pending.take_if(|pending| pending.number == number);
                cx.emit(Saved(result));
                this.pending.is_none()
            });
            if done.unwrap_or(true) {
                break;
            }
        }
        let _ = this.update(cx, |this, _| this.task = None);
    }

    /// Writes what is waiting now.
    pub fn flush(&mut self, cx: &mut Context<Self>) {
        if let Some(edit) = self.pending.take() {
            cx.emit(Saved(self.file.write(&edit)));
        }
    }

    /// Whether the file is behind the settings on screen.
    pub fn is_busy(&self) -> bool {
        self.pending.is_some() || self.task.is_some()
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, fs, rc::Rc};

    use wenter_core::config::Preset;

    // GPUI has a test attribute too, for tests with a window.
    use core::prelude::v1::test;

    use super::*;

    const DELAY: Duration = Duration::from_millis(100);

    struct Setup {
        folder: PathBuf,
        saver: Entity<Saver>,
        /// How many writes there were.
        writes: Rc<RefCell<usize>>,
        _subscription: Subscription,
    }

    impl Setup {
        fn new(name: &str, cx: &mut TestAppContext) -> Self {
            let folder =
                std::env::temp_dir().join(format!("wenter-saver-{}-{name}", std::process::id()));
            let path = folder.join("config.toml");
            let saver = cx.update(|cx| cx.new(|_| Saver::new(path, DELAY)));
            let writes = Rc::new(RefCell::new(0));
            let counted = writes.clone();
            let subscription = cx.update(|cx| {
                cx.subscribe(&saver, move |_, saved: &Saved, _| {
                    assert!(saved.0.is_ok());
                    *counted.borrow_mut() += 1;
                })
            });
            Self {
                folder,
                saver,
                writes,
                _subscription: subscription,
            }
        }

        fn save(&self, percent: u16, cx: &mut TestAppContext) {
            self.saver.update(cx, |saver, cx| {
                let mut config = Config::default();
                config.size.presets = vec![Preset::percent(percent, percent)];
                saver.save(config, cx);
            });
        }

        fn saved(&self) -> Option<u16> {
            let path = self.folder.join("config.toml");
            path.exists()
                .then(|| config::load(&path).unwrap().size.presets[0].width)
        }
    }

    impl Drop for Setup {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.folder);
        }
    }

    #[gpui_kit::test]
    fn edits_in_a_row_become_one_write(cx: &mut TestAppContext) {
        let setup = Setup::new("merge", cx);
        for percent in [20, 30, 40] {
            setup.save(percent, cx);
        }
        assert_eq!(setup.saved(), None);
        cx.executor().advance_clock(DELAY);
        cx.run_until_parked();
        assert_eq!((setup.saved(), *setup.writes.borrow()), (Some(40), 1));
        assert!(!setup.saver.read_with(cx, |saver, _| saver.is_busy()));
        // It starts again for later ones.
        setup.save(50, cx);
        cx.executor().advance_clock(DELAY);
        cx.run_until_parked();
        assert_eq!((setup.saved(), *setup.writes.borrow()), (Some(50), 2));
    }

    #[test]
    fn an_older_edit_never_comes_last() {
        let folder = std::env::temp_dir().join(format!("wenter-saver-{}-old", std::process::id()));
        let file = File {
            path: folder.join("config.toml"),
            written: Mutex::new(0),
        };
        let edit = |number, percent| {
            let mut config = Config::default();
            config.size.presets = vec![Preset::percent(percent, percent)];
            Edit { number, config }
        };
        file.write(&edit(2, 40)).unwrap();
        file.write(&edit(1, 20)).unwrap();
        let saved = config::load(&file.path).unwrap();
        fs::remove_dir_all(&folder).unwrap();
        assert_eq!(saved, edit(2, 40).config);
    }

    #[gpui_kit::test]
    fn closing_writes_at_once_and_only_once(cx: &mut TestAppContext) {
        let setup = Setup::new("flush", cx);
        setup.save(20, cx);
        setup.saver.update(cx, |saver, cx| saver.flush(cx));
        assert_eq!(setup.saved(), Some(20));
        cx.executor().advance_clock(DELAY * 3);
        cx.run_until_parked();
        assert_eq!(*setup.writes.borrow(), 1);
        assert!(!setup.saver.read_with(cx, |saver, _| saver.is_busy()));
    }
}
