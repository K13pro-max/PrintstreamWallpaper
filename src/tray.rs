use crate::generator::primitives::draw_heavy_x;
use image::{Rgb, RgbImage, RgbaImage};
use std::path::Path;
use tray_icon::{
    menu::{Menu, MenuId, MenuItem},
    Icon, TrayIcon, TrayIconBuilder,
};

pub fn prepare_icons(ico_path: &Path) -> Icon {
    let size = 64u32;
    let mut img = RgbImage::from_pixel(size, size, Rgb::from([0u8, 0u8, 0u8]));
    let white = Rgb::from([255u8, 255u8, 255u8]);

    draw_heavy_x(&mut img, 18.0, 32.0, 10.0, 5, white);
    draw_heavy_x(&mut img, 46.0, 32.0, 10.0, 5, white);

    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for pixel in img.pixels() {
        let brightness = pixel.0[0];
        rgba.push(255);
        rgba.push(255);
        rgba.push(255);
        rgba.push(brightness);
    }

    if let Some(img_buf) = RgbaImage::from_raw(size, size, rgba.clone()) {
        let _ = img_buf.save(ico_path);
    }

    Icon::from_rgba(rgba, size, size).expect("Nie udało się utworzyć ikonki")
}

pub fn build_tray(icon: Icon) -> (TrayIcon, MenuId, MenuId, MenuId) {
    let tray_menu = Menu::new();
    let item_next = MenuItem::new("Losuj nowy pattern teraz", true, None);
    let item_theme = MenuItem::new("Przełącz tło (Czarne / Białe)", true, None);
    let item_quit = MenuItem::new("Zamknij", true, None);

    tray_menu.append(&item_next).unwrap();
    tray_menu.append(&item_theme).unwrap();
    tray_menu.append(&item_quit).unwrap();

    let next_id = item_next.id().clone();
    let theme_id = item_theme.id().clone();
    let quit_id = item_quit.id().clone();

    let tray_icon = TrayIconBuilder::new()
        .with_menu(Box::new(tray_menu))
        .with_tooltip("Printstream OLED Wallpaper")
        .with_icon(icon)
        .build()
        .unwrap();

    (tray_icon, next_id, theme_id, quit_id)
}
