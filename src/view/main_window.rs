//! The settings window. Pure drawing: edits a copy of the settings and hands
//! the result to the controller, which saves it.

use crate::controller::Controller;
use crate::model::settings::{Frequency, Settings, SoundChoice, MAX_CHIMES, WEEKDAY_LABELS};
use crate::platform::SystemSound;
use eframe::egui::{self, Color32, RichText};

const ACCENT: Color32 = Color32::from_rgb(0xE8, 0xA8, 0x3C);
const MUTED_RED: Color32 = Color32::from_rgb(0xD9, 0x5C, 0x5C);

pub fn apply_style(ctx: &egui::Context) {
    ctx.set_visuals(egui::Visuals::dark());
    ctx.style_mut(|style| {
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(10.0, 5.0);
        style.spacing.interact_size.y = 26.0;
        let rounding = egui::Rounding::same(6.0);
        let w = &mut style.visuals.widgets;
        w.noninteractive.rounding = rounding;
        w.inactive.rounding = rounding;
        w.hovered.rounding = rounding;
        w.active.rounding = rounding;
        w.open.rounding = rounding;
        style.visuals.selection.bg_fill = ACCENT;
        style.visuals.selection.stroke =
            egui::Stroke::new(1.0_f32, Color32::from_rgb(0x1E, 0x16, 0x05));
        style.visuals.panel_fill = Color32::from_rgb(0x1B, 0x1C, 0x20);
        style.visuals.window_rounding = egui::Rounding::same(10.0);
    });
}

pub fn show(ui: &mut egui::Ui, ctl: &Controller, sounds: &[SystemSound]) {
    let original = ctl.settings();
    let mut s = original.clone();
    let mut test = false;

    header(ui, &mut s);
    ui.add_space(6.0);

    section(ui, "Sound", |ui| {
        test = sound_section(ui, &mut s, sounds);
    });
    section(ui, "Schedule", |ui| schedule_section(ui, &mut s));
    section(ui, "Chimes per slot", |ui| chimes_section(ui, &mut s));

    ui.add_space(2.0);
    ui.checkbox(
        &mut s.show_tray,
        "Show menu bar icon (keeps chiming when closed)",
    );

    if s != original {
        ctl.update(|current| *current = s);
    }
    if test {
        ctl.test_sound();
    }
}

fn section(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.label(RichText::new(title).small().strong().color(Color32::GRAY));
    egui::Frame::group(ui.style())
        .fill(Color32::from_rgb(0x24, 0x25, 0x2B))
        .stroke(egui::Stroke::NONE)
        .rounding(egui::Rounding::same(8.0))
        .inner_margin(egui::Margin::same(12.0))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
    ui.add_space(4.0);
}

fn header(ui: &mut egui::Ui, s: &mut Settings) {
    ui.horizontal(|ui| {
        ui.heading(RichText::new("Chime Clock").strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (label, fill) = if s.muted {
                ("Muted", MUTED_RED)
            } else {
                ("Sound on", Color32::from_rgb(0x3A, 0x3C, 0x45))
            };
            let button = egui::Button::new(RichText::new(label).strong())
                .fill(fill)
                .min_size(egui::vec2(90.0, 28.0));
            if ui
                .add(button)
                .on_hover_text("Mute or unmute all chimes")
                .clicked()
            {
                s.muted = !s.muted;
            }
        });
    });
}

/// Returns true when the Test button was pressed.
fn sound_section(ui: &mut egui::Ui, s: &mut Settings, sounds: &[SystemSound]) -> bool {
    let mut test = false;
    let selected_text = match &s.sound {
        SoundChoice::System(name) => name.clone(),
        SoundChoice::Custom(path) => path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Custom file".into()),
    };
    ui.horizontal(|ui| {
        egui::ComboBox::from_id_salt("sound")
            .selected_text(selected_text)
            .width(170.0)
            .show_ui(ui, |ui| {
                for sound in sounds {
                    let choice = SoundChoice::System(sound.name.clone());
                    ui.selectable_value(&mut s.sound, choice, &sound.name);
                }
            });
        if ui.button("Custom file…").clicked() {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter(
                    "Audio",
                    &["wav", "mp3", "aiff", "aif", "flac", "ogg", "m4a"],
                )
                .pick_file()
            {
                s.sound = SoundChoice::Custom(path);
            }
        }
        if ui.button("Test").clicked() {
            test = true;
        }
    });
    ui.horizontal(|ui| {
        ui.label("Volume");
        ui.add(
            egui::Slider::new(&mut s.volume, 0.0..=1.0)
                .show_value(false)
                .trailing_fill(true),
        );
        ui.label(format!("{:>3}%", (s.volume * 100.0).round() as u32));
    });
    test
}

fn schedule_section(ui: &mut egui::Ui, s: &mut Settings) {
    ui.horizontal(|ui| {
        for f in Frequency::ALL {
            ui.selectable_value(&mut s.frequency, f, f.label());
        }
    });
    ui.horizontal(|ui| {
        ui.label("From");
        hour_picker(ui, "start_hour", &mut s.start_hour);
        ui.label("to");
        hour_picker(ui, "end_hour", &mut s.end_hour);
        if s.start_hour > s.end_hour {
            ui.label(RichText::new("overnight").small().color(Color32::GRAY));
        }
    });
    ui.horizontal(|ui| {
        for (i, label) in WEEKDAY_LABELS.iter().enumerate() {
            if ui.selectable_label(s.weekdays[i], *label).clicked() {
                s.weekdays[i] = !s.weekdays[i];
            }
        }
    });
}

fn hour_picker(ui: &mut egui::Ui, id: &str, hour: &mut u8) {
    egui::ComboBox::from_id_salt(id)
        .selected_text(format!("{:02}:00", *hour))
        .width(70.0)
        .show_ui(ui, |ui| {
            for h in 0..24u8 {
                ui.selectable_value(hour, h, format!("{h:02}:00"));
            }
        });
}

fn chimes_section(ui: &mut egui::Ui, s: &mut Settings) {
    ui.horizontal(|ui| {
        for (i, label) in [":00", ":15", ":30", ":45"].iter().enumerate() {
            let minute = (i as u32) * 15;
            let active = s.frequency.matches_minute(minute);
            ui.add_enabled_ui(active, |ui| {
                ui.label(*label);
                ui.add(
                    egui::DragValue::new(&mut s.chimes[i])
                        .range(1..=MAX_CHIMES)
                        .suffix("×"),
                );
            });
            ui.add_space(6.0);
        }
    });
}
