pub mod effects;
pub mod left_panel;
pub mod primitives;
pub mod right_panel;

use crate::windows_api;
use image::{Rgb, RgbImage};
use imageproc::rect::Rect;
use primitives::{draw_corner_brackets, draw_four_point_sparkle, draw_sharp_line};
use rand::{rngs::StdRng, Rng, SeedableRng};
use std::{fs, path::Path};

pub const W: u32 = 2560;
pub const H: u32 = 1440;

pub fn generate_wallpaper(output_path: &Path, force_white: bool) {
    let mut base_rng = rand::thread_rng();
    let seed: u64 = base_rng.gen_range(1..1000);
    let mut rng = StdRng::seed_from_u64(seed);

    let bg = if force_white {
        Rgb::from([245, 245, 248])
    } else {
        Rgb::from([0, 0, 0])
    };
    let fg = if force_white {
        Rgb::from([18, 18, 22])
    } else {
        Rgb::from([255, 255, 255])
    };
    let sparkle_color = if force_white {
        Rgb::from([222, 222, 230])
    } else {
        Rgb::from([24, 24, 30])
    };

    let mut img = RgbImage::from_pixel(W, H, bg);
    let font_opt = fs::read("C:\\Windows\\Fonts\\arialbd.ttf").ok();

    // 0. Losowe czteroramienne rozbłyski w tle
    let sparkle_count = rng.gen_range(3..=5);
    for _ in 0..sparkle_count {
        let sx = rng.gen_range(260..(W as i32 - 260)) as f32;
        let sy = rng.gen_range(220..(H as i32 - 220)) as f32;
        let srad = rng.gen_range(240..440) as f32;
        draw_four_point_sparkle(&mut img, sx, sy, srad, sparkle_color);
    }

    // 1. Zewnętrzna rama kadrująca i linia podziału kolumn
    let master_frame = Rect::at(75, 75).of_size(W - 150, H - 150);
    draw_corner_brackets(&mut img, master_frame, 48, 7, fg);
    draw_sharp_line(&mut img, 1480.0, 110.0, 1480.0, (H - 110) as f32, 4.0, fg);

    // 2. Renderowanie lewej i prawej sekcji arkusza
    left_panel::draw_left_section(&mut img, &mut rng, fg, bg, force_white, font_opt.as_deref());
    right_panel::draw_right_section(&mut img, &mut rng, seed, fg, bg, font_opt.as_deref());

    // 3. Znak wodny i połysk perłowy
    effects::draw_watermark(&mut img, force_white);
    effects::apply_pearlescent_sheen(&mut img, &mut rng);

    if img.save(output_path).is_ok() {
        windows_api::set_wallpaper(output_path);
    }
}
