#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod ui;
mod engine;
mod methods;
mod tray;

fn main() -> anyhow::Result<()> {
    env_logger::init();

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([720.0, 560.0])
            .with_min_inner_size([600.0, 480.0])
            .with_title("MEB Engel Açıcı")
            .with_icon(load_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "MEB Engel Açıcı",
        options,
        Box::new(|cc| Box::new(app::App::new(cc))),
    )?;

    Ok(())
}

fn load_icon() -> eframe::egui::IconData {
    let bytes = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory(bytes).unwrap().to_rgba8();
    let (w, h) = img.dimensions();
    eframe::egui::IconData {
        rgba: img.into_raw(),
        width: w,
        height: h,
    }
}
