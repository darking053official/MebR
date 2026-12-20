// src/tray.rs
use tray_icon::{TrayIconBuilder, Icon, menu::{Menu, MenuItem}};

pub fn start() -> anyhow::Result<()> {
    // logo.ico'dan tray ikonu üret
    let bytes = include_bytes!("../logo.ico");
    let img = image::load_from_memory(bytes)?
        .to_rgba8();
    let (w, h) = img.dimensions();
    let icon = Icon::from_rgba(img.into_raw(), w, h)?;

    let open_item = MenuItem::new("MEBR'ı Aç", true, None);
    let quit_item = MenuItem::new("Çıkış", true, None);
    let menu = Menu::new();
    menu.append(&open_item)?;
    menu.append(&quit_item)?;

    let _tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("MEBR — Engelsiz Erişim")
        .with_icon(icon)
        .build()?;

    Ok(())
}
