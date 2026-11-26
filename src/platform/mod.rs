//! OS-specific bits. Add a new `<os>.rs` exposing the same functions to port the app.

use std::path::PathBuf;

#[derive(Clone, Debug)]
pub struct SystemSound {
    pub name: String,
    pub path: PathBuf,
}

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{default_sound_name, set_dock_visible, system_sounds};

#[cfg(not(target_os = "macos"))]
mod fallback;
#[cfg(not(target_os = "macos"))]
pub use fallback::{default_sound_name, set_dock_visible, system_sounds};
