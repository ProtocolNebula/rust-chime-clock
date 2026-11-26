//! Persistent user settings (pure data, no I/O).

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// How often the clock chimes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Frequency {
    Quarter,
    HalfHour,
    Hour,
}

impl Frequency {
    pub const ALL: [Frequency; 3] = [Frequency::Quarter, Frequency::HalfHour, Frequency::Hour];

    pub fn label(self) -> &'static str {
        match self {
            Frequency::Quarter => "Every 15 minutes",
            Frequency::HalfHour => "Every 30 minutes",
            Frequency::Hour => "Every hour",
        }
    }

    /// Whether this frequency chimes at the given minute (0, 15, 30 or 45).
    pub fn matches_minute(self, minute: u32) -> bool {
        match self {
            Frequency::Quarter => minute % 15 == 0,
            Frequency::HalfHour => minute % 30 == 0,
            Frequency::Hour => minute == 0,
        }
    }
}

/// Which sound is played.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SoundChoice {
    /// A sound shipped with the OS, identified by its display name.
    System(String),
    /// Any audio file picked by the user.
    Custom(PathBuf),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub sound: SoundChoice,
    pub frequency: Frequency,
    pub muted: bool,
    /// 0.0 ..= 1.0
    pub volume: f32,
    /// 0..=23
    pub start_hour: u8,
    /// 0..=23, inclusive (only the `:00` chime of this hour sounds).
    pub end_hour: u8,
    /// Monday = index 0 ... Sunday = index 6.
    pub weekdays: [bool; 7],
    /// Number of chimes at :00, :15, :30, :45 (in that order).
    pub chimes: [u8; 4],
    pub show_tray: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sound: SoundChoice::System(crate::platform::default_sound_name().to_string()),
            frequency: Frequency::Quarter,
            muted: false,
            volume: 0.7,
            start_hour: 8,
            end_hour: 22,
            weekdays: [true; 7],
            chimes: [1; 4],
            show_tray: true,
        }
    }
}

impl Settings {
    /// Clamp values that may come from a hand-edited or old file.
    pub fn sanitize(&mut self) {
        self.volume = self.volume.clamp(0.0, 1.0);
        self.start_hour = self.start_hour.min(23);
        self.end_hour = self.end_hour.min(23);
        for c in &mut self.chimes {
            *c = (*c).clamp(1, MAX_CHIMES);
        }
    }
}

pub const MAX_CHIMES: u8 = 12;

pub const WEEKDAY_LABELS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
