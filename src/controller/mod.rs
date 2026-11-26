//! Controller: the only place that mutates settings. Every change is persisted
//! immediately and the scheduler is woken so it can recompute.

use crate::model::settings::Settings;
use crate::services::{audio, scheduler, storage};
use std::sync::{Arc, Condvar, Mutex};

/// State shared between the UI and the scheduler thread.
pub struct Shared {
    pub settings: Mutex<Settings>,
    /// Signalled whenever settings change.
    pub changed: Condvar,
}

#[derive(Clone)]
pub struct Controller {
    shared: Arc<Shared>,
}

impl Controller {
    /// Load settings from disk and start the scheduler thread.
    pub fn start() -> Self {
        let shared = Arc::new(Shared {
            settings: Mutex::new(storage::load()),
            changed: Condvar::new(),
        });
        scheduler::spawn(shared.clone());
        Self { shared }
    }

    pub fn settings(&self) -> Settings {
        self.shared.settings.lock().unwrap().clone()
    }

    /// Apply `f`; save and wake the scheduler only if something changed.
    pub fn update(&self, f: impl FnOnce(&mut Settings)) {
        let mut guard = self.shared.settings.lock().unwrap();
        let before = guard.clone();
        f(&mut guard);
        guard.sanitize();
        if *guard != before {
            storage::save(&guard);
            self.shared.changed.notify_all();
        }
    }

    pub fn toggle_mute(&self) {
        self.update(|s| s.muted = !s.muted);
    }

    /// Play the selected sound once, even when muted.
    pub fn test_sound(&self) {
        let s = self.settings();
        audio::play(&s.sound, s.volume, 1);
    }
}
