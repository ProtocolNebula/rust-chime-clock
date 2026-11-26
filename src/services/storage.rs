//! Settings persistence (JSON in the OS config dir).

use crate::model::settings::Settings;
use directories::ProjectDirs;
use std::path::PathBuf;

fn settings_path() -> Option<PathBuf> {
    ProjectDirs::from("", "", "chime-clock").map(|d| d.config_dir().join("settings.json"))
}

/// Load saved settings, falling back to defaults when missing or invalid.
pub fn load() -> Settings {
    let mut settings: Settings = settings_path()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    settings.sanitize();
    settings
}

/// Save atomically (write temp file, then rename). Errors are logged, never fatal.
pub fn save(settings: &Settings) {
    let Some(path) = settings_path() else { return };
    let result = (|| -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension("json.tmp");
        let json = serde_json::to_string_pretty(settings)?;
        std::fs::write(&tmp, json)?;
        std::fs::rename(&tmp, &path)
    })();
    if let Err(err) = result {
        eprintln!("chime-clock: cannot save settings: {err}");
    }
}

#[cfg(test)]
mod tests {
    use crate::model::settings::Settings;

    #[test]
    fn settings_roundtrip_and_partial_files() {
        let s = Settings::default();
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), s);
        // Missing fields fall back to defaults.
        let partial: Settings = serde_json::from_str(r#"{"muted": true}"#).unwrap();
        assert!(partial.muted);
        assert_eq!(partial.frequency, s.frequency);
    }

    #[test]
    fn sanitize_clamps() {
        let mut s = Settings::default();
        s.volume = 5.0;
        s.start_hour = 99;
        s.chimes = [0, 200, 1, 1];
        s.sanitize();
        assert_eq!(s.volume, 1.0);
        assert_eq!(s.start_hour, 23);
        assert_eq!(s.chimes[0], 1);
        assert_eq!(s.chimes[1], crate::model::settings::MAX_CHIMES);
    }
}
