//! Scheduler thread: sleeps until the next quarter-hour boundary (no busy polling).
//! Waits are capped so the wall clock is re-checked after system sleep or clock changes.

use super::audio;
use crate::controller::Shared;
use crate::model::schedule::{chimes_at, next_boundary};
use chrono::{Duration, Local};
use std::sync::Arc;
use std::time::Duration as StdDuration;

/// A chime later than this after its boundary is considered missed and skipped.
const GRACE: Duration = Duration::seconds(30);
/// Longest single wait; bounds the drift after the machine wakes from sleep.
const MAX_WAIT: StdDuration = StdDuration::from_secs(60);

pub fn spawn(shared: Arc<Shared>) {
    std::thread::Builder::new()
        .name("chime-scheduler".into())
        .spawn(move || run(shared))
        .expect("cannot start scheduler thread");
}

fn run(shared: Arc<Shared>) {
    let mut target = next_boundary(Local::now().naive_local());
    let mut guard = shared.settings.lock().unwrap();
    loop {
        let now = Local::now().naive_local();
        if now >= target {
            if now - target <= GRACE {
                if let Some(count) = chimes_at(&guard, target) {
                    audio::play(&guard.sound, guard.volume, count);
                }
            }
            target = next_boundary(now);
            continue;
        }
        let wait = (target - now).to_std().unwrap_or(MAX_WAIT).min(MAX_WAIT);
        // Wakes on timeout or when settings change; both just loop again.
        guard = shared.changed.wait_timeout(guard, wait).unwrap().0;
    }
}
