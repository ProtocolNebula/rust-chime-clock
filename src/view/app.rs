//! eframe application: wires the tray, the window and the controller.

use super::main_window;
use super::tray::{self, Tray};
use crate::controller::Controller;
use crate::platform::{self, SystemSound};
use eframe::egui;
use std::sync::mpsc::{channel, Receiver};

pub struct App {
    ctl: Controller,
    sounds: Vec<SystemSound>,
    tray: Option<Tray>,
    menu_rx: Receiver<String>,
    visible: bool,
    /// Frames left before the startup window is hidden (eframe shows it after frame 1).
    hide_countdown: u8,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, ctl: Controller) -> Self {
        main_window::apply_style(&cc.egui_ctx);
        let settings = ctl.settings();

        // Tray events wake the UI loop; Quit is handled right here so it works
        // even if the window is hidden and no frame is running.
        let (tx, menu_rx) = channel();
        let ctx = cc.egui_ctx.clone();
        tray_icon::menu::MenuEvent::set_event_handler(Some(
            move |event: tray_icon::menu::MenuEvent| {
                if event.id.0 == tray::ID_QUIT {
                    std::process::exit(0);
                }
                let _ = tx.send(event.id.0);
                ctx.request_repaint();
            },
        ));

        let tray = if settings.show_tray {
            Tray::new(settings.muted)
        } else {
            None
        };
        if tray.is_some() {
            // Starting in the tray: no Dock icon until the window is shown.
            platform::set_dock_visible(false);
        }
        Self {
            ctl,
            sounds: platform::system_sounds(),
            visible: tray.is_none(),
            hide_countdown: if tray.is_none() { 0 } else { 2 },
            tray,
            menu_rx,
        }
    }

    /// True when the app starts without a window (tray enabled).
    pub fn starts_hidden(ctl: &Controller) -> bool {
        ctl.settings().show_tray
    }

    fn set_visible(&mut self, ctx: &egui::Context, visible: bool) {
        self.visible = visible;
        // Dock icon follows the window; the tray icon stays as the way back in.
        platform::set_dock_visible(visible);
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(visible));
        if visible {
            if let Some(center) = egui::ViewportCommand::center_on_screen(ctx) {
                ctx.send_viewport_cmd(center);
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            ctx.request_repaint();
        }
    }

    fn handle_tray_events(&mut self, ctx: &egui::Context) {
        while let Ok(id) = self.menu_rx.try_recv() {
            match id.as_str() {
                tray::ID_SHOW => self.set_visible(ctx, true),
                tray::ID_MUTE => self.ctl.toggle_mute(),
                tray::ID_TEST => self.ctl.test_sound(),
                _ => {}
            }
        }
    }

    /// Create or drop the tray icon to follow the setting; keep its mute state in sync.
    fn sync_tray(&mut self) {
        let settings = self.ctl.settings();
        match (&mut self.tray, settings.show_tray) {
            (None, true) => self.tray = Tray::new(settings.muted),
            (Some(_), false) => self.tray = None,
            (Some(tray), true) => tray.set_muted(settings.muted),
            (None, false) => {}
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.hide_countdown > 0 {
            // Startup in the tray: the window is parked off screen until eframe has
            // painted its first frame, then hidden for good.
            self.hide_countdown -= 1;
            if self.hide_countdown == 0 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            } else {
                ctx.request_repaint();
            }
            return;
        }
        self.handle_tray_events(ctx);
        self.sync_tray();

        if ctx.input(|i| i.viewport().close_requested()) && self.tray.is_some() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.set_visible(ctx, false);
            return;
        }
        if !self.visible {
            return;
        }

        egui::CentralPanel::default()
            .frame(
                egui::Frame::default()
                    .fill(ctx.style().visuals.panel_fill)
                    .inner_margin(16.0),
            )
            .show(ctx, |ui| main_window::show(ui, &self.ctl, &self.sounds));
    }
}
