//! Chime playback. The audio device is opened only while a chime plays,
//! so the app costs nothing when idle.

use crate::model::settings::SoundChoice;
use crate::platform;
use rodio::{Decoder, OutputStream, Sink};
use std::io::Cursor;
use std::path::PathBuf;

/// Resolve a sound choice to a file on disk.
pub fn resolve_path(choice: &SoundChoice) -> Option<PathBuf> {
    match choice {
        SoundChoice::Custom(path) => Some(path.clone()),
        SoundChoice::System(name) => platform::system_sounds()
            .into_iter()
            .find(|s| &s.name == name)
            .map(|s| s.path),
    }
}

/// Play `count` chimes without blocking the caller.
pub fn play(choice: &SoundChoice, volume: f32, count: u8) {
    let Some(path) = resolve_path(choice) else {
        eprintln!("chime-clock: sound not found: {choice:?}");
        return;
    };
    std::thread::spawn(move || {
        if let Err(err) = play_blocking(&path, volume, count) {
            eprintln!("chime-clock: cannot play {}: {err}", path.display());
        }
    });
}

fn play_blocking(path: &PathBuf, volume: f32, count: u8) -> Result<(), Box<dyn std::error::Error>> {
    let bytes = std::fs::read(path)?;
    let (_stream, handle) = OutputStream::try_default()?;
    let sink = Sink::try_new(&handle)?;
    sink.set_volume(volume.clamp(0.0, 1.0));
    for _ in 0..count.max(1) {
        sink.append(Decoder::new(Cursor::new(bytes.clone()))?);
    }
    sink.sleep_until_end();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// System sounds (aiff on macOS) must be decodable by the bundled codecs.
    #[test]
    fn system_sounds_decode() {
        for sound in platform::system_sounds() {
            let bytes = std::fs::read(&sound.path).unwrap();
            Decoder::new(Cursor::new(bytes))
                .unwrap_or_else(|e| panic!("{} failed to decode: {e}", sound.name));
        }
    }
}
