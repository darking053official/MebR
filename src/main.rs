#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod ui;
mod engine;
mod methods;
mod theme;

fn main() -> anyhow::Result<()> {
    env_logger::init();

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([720.0, 560.0])
            .with_min_inner_size([600.0, 480.0])
            .with_title("MEBR — Engelsiz Erişim")
            .with_icon(load_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "MEBR",
        options,
        Box::new(|cc| {
            theme::apply(&cc.egui_ctx);
            app::App::new(cc)          // Box::new yok — App::new zaten Box dönüyor
        }),
    )
    .map_err(|e| anyhow::anyhow!("eframe hatası: {}", e))?;

    Ok(())
}

fn load_icon() -> eframe::egui::IconData {
    let bytes = include_bytes!("../logo.ico");
    let img = image::load_from_memory(bytes)
        .expect("logo.ico okunamadı")
        .to_rgba8();
    let (w, h) = img.dimensions();
    eframe::egui::IconData {
        rgba: img.into_raw(),
        width: w,
        height: h,
    }
}
