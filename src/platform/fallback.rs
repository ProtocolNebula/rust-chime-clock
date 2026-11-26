//! Placeholder for OSes without a port yet (e.g. Windows: `C:\Windows\Media`).

use super::SystemSound;

pub fn default_sound_name() -> &'static str {
    ""
}

pub fn system_sounds() -> Vec<SystemSound> {
    Vec::new()
}

/// No Dock concept on this OS.
pub fn set_dock_visible(_visible: bool) {}
