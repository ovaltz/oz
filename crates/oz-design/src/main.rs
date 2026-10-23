//! OZ Design: design do OZ Suite Studio (Windows).
#![cfg_attr(not(test), windows_subsystem = "windows")]

mod app;
mod arquivo;
mod documento;
mod efeitos;
mod exemplo;
mod preferencias;
mod visor;

fn main() -> eframe::Result {
    let opcoes = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("oz design").with_inner_size([1440.0, 900.0]).with_min_inner_size([1100.0, 680.0]).with_drag_and_drop(true),
        ..Default::default()
    };
    eframe::run_native("oz design", opcoes, Box::new(|cc| Ok(Box::new(app::OzDesign::new(cc)))))
}
