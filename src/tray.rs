use crate::app::App;
use crate::engine::Engine;
use std::sync::{Arc, Mutex};
use tray_icon::{TrayIconBuilder, Icon, menu::{Menu, MenuItem}};

pub fn start(_engine: Arc<Mutex<Engine>>) -> anyhow::Result<()> {
    let icon_bytes = include_bytes!("../assets/icon.png");
    let img = image::load_from_memory(icon_bytes)?.to_rgba8();
    let (w, h) = img.dimensions();
    let icon = Icon::from_rgba(img.into_raw(), w, h)?;

    let open_item = MenuItem::new("Aç", true, None);
    let quit_item = MenuItem::new("Çıkış", true, None);
    let menu = Menu::new();
    menu.append(&open_item)?;
    menu.append(&quit_item)?;

    let _tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("MEB Engel Açıcı")
        .with_icon(icon)
        .build()?;

    // Not: tray-icon event loop ayrı thread ister.
    // Basitlik için burada başlatıyoruz; üretimde event loop'a bağla.

    Ok(())
}
