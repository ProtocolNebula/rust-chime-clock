use super::SystemSound;
use std::path::Path;

const SOUNDS_DIR: &str = "/System/Library/Sounds";

pub fn default_sound_name() -> &'static str {
    "Glass"
}

/// Sounds shipped with macOS, sorted by name.
pub fn system_sounds() -> Vec<SystemSound> {
    let mut sounds: Vec<SystemSound> = std::fs::read_dir(Path::new(SOUNDS_DIR))
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let name = path.file_stem()?.to_str()?.to_string();
            Some(SystemSound { name, path })
        })
        .collect();
    sounds.sort_by(|a, b| a.name.cmp(&b.name));
    sounds
}
