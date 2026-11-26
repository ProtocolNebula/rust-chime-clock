//! Menu bar / system tray icon and its menu.

use tray_icon::menu::{Menu, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

pub const ID_SHOW: &str = "show";
pub const ID_MUTE: &str = "mute";
pub const ID_TEST: &str = "test";
pub const ID_QUIT: &str = "quit";

pub struct Tray {
    icon: TrayIcon,
    mute_item: MenuItem,
    muted: bool,
}

impl Tray {
    pub fn new(muted: bool) -> Option<Self> {
        let mute_item = MenuItem::with_id(ID_MUTE, mute_label(muted), true, None);
        let menu = Menu::new();
        menu.append_items(&[
            &MenuItem::with_id(ID_SHOW, "Show Chime Clock", true, None),
            &PredefinedMenuItem::separator(),
            &mute_item,
            &MenuItem::with_id(ID_TEST, "Test sound", true, None),
            &PredefinedMenuItem::separator(),
            &MenuItem::with_id(ID_QUIT, "Quit", true, None),
        ])
        .ok()?;
        let icon = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("Chime Clock")
            .with_icon(bell_icon(muted)?)
            .with_icon_as_template(true)
            .build()
            .map_err(|e| eprintln!("chime-clock: cannot create tray icon: {e}"))
            .ok()?;
        Some(Self {
            icon,
            mute_item,
            muted,
        })
    }

    /// Reflect the mute state in the icon (stroked bell) and the menu label.
    pub fn set_muted(&mut self, muted: bool) {
        if muted == self.muted {
            return;
        }
        self.muted = muted;
        self.mute_item.set_text(mute_label(muted));
        if let Some(icon) = bell_icon(muted) {
            let _ = self.icon.set_icon_with_as_template(Some(icon), true);
        }
    }
}

fn mute_label(muted: bool) -> &'static str {
    if muted {
        "Unmute"
    } else {
        "Mute"
    }
}

const SIZE: u32 = 44;

/// Draw a bell (black + alpha, used as a template image). Muted adds a diagonal stroke.
fn bell_icon(muted: bool) -> Option<Icon> {
    let mut rgba = vec![0u8; (SIZE * SIZE * 4) as usize];
    for py in 0..SIZE {
        for px in 0..SIZE {
            // 3x3 supersampling for smooth edges.
            let mut hits = 0u32;
            for sy in 0..3 {
                for sx in 0..3 {
                    let x = px as f32 + (sx as f32 + 0.5) / 3.0;
                    let y = py as f32 + (sy as f32 + 0.5) / 3.0;
                    if covered(x, y, muted) {
                        hits += 1;
                    }
                }
            }
            let i = ((py * SIZE + px) * 4) as usize;
            rgba[i + 3] = (hits * 255 / 9) as u8;
        }
    }
    Icon::from_rgba(rgba, SIZE, SIZE).ok()
}

fn dist_to_segment(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (abx, aby) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * abx + (p.1 - a.1) * aby) / (abx * abx + aby * aby)).clamp(0.0, 1.0);
    let (cx, cy) = (a.0 + t * abx, a.1 + t * aby);
    ((p.0 - cx).powi(2) + (p.1 - cy).powi(2)).sqrt()
}

fn covered(x: f32, y: f32, muted: bool) -> bool {
    let c = 22.0;
    let knob = (x - c).hypot(y - 7.0) <= 2.6;
    let body = (9.0..=31.0).contains(&y) && {
        let t = (y - 9.0) / 22.0;
        (x - c).abs() <= 5.5 + 10.5 * t.powf(1.6)
    };
    let rim = (30.0..=34.0).contains(&y) && (x - c).abs() <= 17.0;
    let clapper = (x - c).hypot(y - 38.0) <= 3.4;
    let bell = knob || body || rim || clapper;
    if !muted {
        return bell;
    }
    let d = dist_to_segment((x, y), (6.0, 6.0), (38.0, 38.0));
    // Stroke on top, with a transparent gap around it so it reads as "crossed out".
    d <= 1.8 || (bell && d > 4.6)
}
