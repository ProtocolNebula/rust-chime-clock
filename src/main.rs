mod controller;
mod model;
mod platform;
mod services;
mod view;

use controller::Controller;
use eframe::egui;
use view::app::App;

fn main() -> eframe::Result<()> {
    let ctl = Controller::start();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Chime Clock")
        .with_inner_size([420.0, 560.0])
        .with_resizable(false);
    if App::starts_hidden(&ctl) {
        // eframe always shows the window after its first frame; park it off screen.
        viewport = viewport.with_position([-10_000.0, -10_000.0]);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Chime Clock",
        options,
        Box::new(move |cc| Ok(Box::new(App::new(cc, ctl)))),
    )
}
