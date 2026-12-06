pub mod effects;
pub mod primitives;

use crate::windows_api;
use ab_glyph::{FontRef, PxScale};
use image::{Rgb, RgbImage};
use imageproc::{
    drawing::{draw_filled_rect_mut, draw_text_mut, text_size},
    rect::Rect,
};
use primitives::{
    draw_checkerboard, draw_checkered_x, draw_corner_brackets, draw_crescent_o,
    draw_double_heart, draw_four_point_sparkle, draw_heart, draw_heavy_o, draw_icon_box,
    draw_printstream_barcode, draw_segmented_x, draw_segmented_y, draw_sharp_line,
};
use rand::{rngs::StdRng, Rng, SeedableRng};
use std::{fs, path::Path};

pub const W: u32 = 2560;
pub const H: u32 = 1440;

pub fn generate_wallpaper(output_path: &Path, force_white: bool) {
    let mut base_rng = rand::thread_rng();
    let seed: u64 = base_rng.gen_range(1..1000);
    let white_theme = force_white;
    let mut rng = StdRng::seed_from_u64(seed);

    let bg = if white_theme {
        Rgb::from([245, 245, 248])
    } else {
        Rgb::from([0, 0, 0])
    };
    let fg = if white_theme {
        Rgb::from([18, 18, 22])
    } else {
        Rgb::from([255, 255, 255])
    };
    let sparkle_color = if white_theme {
        Rgb::from([222, 222, 230])
    } else {
        Rgb::from([24, 24, 30])
    };

    let mut img = RgbImage::from_pixel(W, H, bg);
    let font_opt = fs::read("C:\\Windows\\Fonts\\arialbd.ttf").ok();

    // 0. Losowe czteroramienne rozbłyski (sparkles) w tle — przesuwają się zależnie od patternu
    let sparkle_count = rng.gen_range(3..=5);
    for _ in 0..sparkle_count {
        let sx = rng.gen_range(260..(W as i32 - 260)) as f32;
        let sy = rng.gen_range(220..(H as i32 - 220)) as f32;
        let srad = rng.gen_range(240..440) as f32;
        draw_four_point_sparkle(&mut img, sx, sy, srad, sparkle_color);
    }

    // 1. Zewnętrzna rama kadrująca cały arkusz
    let master_frame = Rect::at(75, 75).of_size(W - 150, H - 150);
    draw_corner_brackets(&mut img, master_frame, 48, 7, fg);

    let split_x = 1480;
    draw_sharp_line(&mut img, split_x as f32, 110.0, split_x as f32, (H - 110) as f32, 4.0, fg);

    // 2. LEWA SEKCJA GŁÓWNA: Monumentalna siatka 2x2 (Checkered X + Segmented CAD X/Y)
    let hs = 185.0;
    let th = 78;

    let c1_x = 420.0;
    let c2_x = 1040.0;
    let r1_y = 330.0;
    let r2_y = 770.0;

    match rng.gen_range(0..3) {
        0 => {
            draw_checkered_x(&mut img, c1_x, r1_y, hs, th, fg, bg);
            draw_segmented_x(&mut img, c2_x, r1_y, hs, th as f32, fg, bg);
            draw_checkered_x(&mut img, c1_x, r2_y, hs, th, fg, bg);
            draw_segmented_y(&mut img, c2_x, r2_y, hs, th as f32, fg, bg);
        }
        1 => {
            draw_heavy_o(&mut img, c1_x as i32, r1_y as i32, (hs * 0.92) as i32, th - 6, fg);
            draw_sharp_line(&mut img, c1_x - hs * 0.85, r1_y + hs * 0.85, c1_x + hs * 0.85, r1_y - hs * 0.85, 28.0, fg);
            draw_checkered_x(&mut img, c2_x, r1_y, hs, th, fg, bg);
            draw_segmented_x(&mut img, c1_x, r2_y, hs, th as f32, fg, bg);
            draw_checkered_x(&mut img, c2_x, r2_y, hs, th, fg, bg);
        }
        _ => {
            draw_checkered_x(&mut img, c1_x, r1_y, hs, th, fg, bg);
            draw_checkered_x(&mut img, c2_x, r1_y, hs, th, fg, bg);
            draw_segmented_y(&mut img, c1_x, r2_y, hs, th as f32, fg, bg);
            draw_heavy_o(&mut img, c2_x as i32, r2_y as i32, (hs * 0.92) as i32, th - 6, fg);
            draw_sharp_line(&mut img, c2_x - hs * 0.85, r2_y + hs * 0.85, c2_x + hs * 0.85, r2_y - hs * 0.85, 28.0, fg);
        }
    }

    // Dolny lewy moduł: HANDLE_WITH_CARE
    let care_box = Rect::at(140, 1060).of_size(340, 230);
    draw_corner_brackets(&mut img, care_box, 24, 5, fg);
    if let Some(ref fdata) = font_opt {
        if let Ok(font) = FontRef::try_from_slice(fdata) {
            draw_text_mut(&mut img, fg, 175, 1110, PxScale::from(42.0), &font, "HANDLE_");
            draw_text_mut(&mut img, fg, 175, 1165, PxScale::from(42.0), &font, "WITH_CARE;");
            let mode_lbl = if white_theme { "// WHITEOUT_MODE" } else { "// OLED_SAFE_MODE" };
            draw_text_mut(&mut img, fg, 175, 1230, PxScale::from(24.0), &font, mode_lbl);
        }
    }

    // Dolny perłowy panel w negatywie z Checkered XX + sercem + ukośnymi pasami
    let neg_panel = Rect::at(520, 1060).of_size(880, 230);
    draw_filled_rect_mut(&mut img, neg_panel, fg);
    let p_cy = 1175.0;
    draw_checkered_x(&mut img, 635.0, p_cy, 58.0, 26, bg, fg);
    draw_checkered_x(&mut img, 785.0, p_cy, 58.0, 26, bg, fg);
    draw_heart(&mut img, 945.0, p_cy - 10.0, 2.8, bg);
    for s in 0..7 {
        let sx = 1065.0 + s as f32 * 44.0;
        draw_sharp_line(&mut img, sx - 18.0, p_cy + 65.0, sx + 24.0, p_cy - 65.0, 14.0, bg);
    }

    // 3. PRAWA KOLUMNA DETALI
    let rx = 1530;

    // A. Podwójne serce + pełne serce w celowniku oraz kod kreskowy
    let heart_box = Rect::at(rx, 120).of_size(420, 280);
    draw_corner_brackets(&mut img, heart_box, 28, 5, fg);
    draw_double_heart(&mut img, (rx + 145) as f32, 250.0, 3.6, fg, bg);
    draw_heart(&mut img, (rx + 285) as f32, 250.0, 3.6, fg);

    let barcode_box = Rect::at(rx + 450, 120).of_size(450, 280);
    draw_corner_brackets(&mut img, barcode_box, 28, 5, fg);
    let mut bx = rx + 485;
    while bx < rx + 865 {
        let thick = rng.gen_range(6..20);
        let gap = rng.gen_range(8..20);
        if bx + thick <= rx + 865 {
            draw_filled_rect_mut(&mut img, Rect::at(bx, 165).of_size(thick as u32, 190), fg);
        }
        bx += thick + gap;
    }

    // B. Szachownica
    draw_checkerboard(&mut img, rx, 435, 25, 3, 36, fg);

    // C1. Lewy blok tekstowy
    let cmd_box = Rect::at(rx, 575).of_size(530, 150);
    draw_corner_brackets(&mut img, cmd_box, 22, 4, fg);
    if let Some(ref fdata) = font_opt {
        if let Ok(font) = FontRef::try_from_slice(fdata) {
            let labels = [
                "_precise_flick;",
                "_MANTRA_SYSTEM;",
                "PRNT_STRM // 001",
                "WHITE_PEARL;",
            ];
            let lbl = labels[rng.gen_range(0..labels.len())];
            draw_text_mut(&mut img, fg, rx + 28, 628, PxScale::from(42.0), &font, lbl);
        }
    }

    // C2. Prawy blok obok: celownik techniczny ⊕ + ID
    let side_box = Rect::at(rx + 560, 575).of_size(340, 150);
    draw_corner_brackets(&mut img, side_box, 22, 4, fg);

    let target_cx = rx + 635;
    let target_cy = 650;
    draw_heavy_o(&mut img, target_cx, target_cy, 32, 6, fg);
    draw_sharp_line(&mut img, (target_cx - 46) as f32, target_cy as f32, (target_cx + 46) as f32, target_cy as f32, 4.0, fg);
    draw_sharp_line(&mut img, target_cx as f32, (target_cy - 46) as f32, target_cx as f32, (target_cy + 46) as f32, 4.0, fg);

    if let Some(ref fdata) = font_opt {
        if let Ok(font) = FontRef::try_from_slice(fdata) {
            let tag = format!("ID // {:03}", seed);
            draw_text_mut(&mut img, fg, rx + 705, 622, PxScale::from(26.0), &font, &tag);
            draw_text_mut(&mut img, fg, rx + 705, 658, PxScale::from(20.0), &font, "FINISH_OK;");
        }
    }

    // D. Rząd ikon wektorowych z SVG: Ø + niepełny łuk C + kwadratowa ikona [x] + celownik [ + ]
    draw_heavy_o(&mut img, rx + 65, 835, 42, 14, fg);
    draw_sharp_line(&mut img, (rx + 20) as f32, 880.0, (rx + 110) as f32, 790.0, 12.0, fg);

    draw_crescent_o(&mut img, rx + 185, 835, 42, 14, fg, bg);

    draw_icon_box(&mut img, rx + 265, 795, 80, false, fg);

    let plus_box = Rect::at(rx + 375, 795).of_size(80, 80);
    draw_corner_brackets(&mut img, plus_box, 16, 4, fg);
    draw_sharp_line(&mut img, (rx + 398) as f32, 835.0, (rx + 432) as f32, 835.0, 6.0, fg);
    draw_sharp_line(&mut img, (rx + 415) as f32, 818.0, (rx + 415) as f32, 852.0, 6.0, fg);

    // Prawa część rzędu D: 3 strzałki >>>
    for a in 0..3 {
        let ax = (rx + 540 + a * 125) as f32;
        draw_sharp_line(&mut img, ax - 30.0, 785.0, ax + 26.0, 835.0, 16.0, fg);
        draw_sharp_line(&mut img, ax + 26.0, 835.0, ax - 30.0, 885.0, 16.0, fg);
    }

    // E1. Górny box tekstowy
    let label_box = Rect::at(rx, 940).of_size(430, 155);
    draw_corner_brackets(&mut img, label_box, 20, 4, fg);
    if let Some(ref fdata) = font_opt {
        if let Ok(font) = FontRef::try_from_slice(fdata) {
            let labels = ["XX // 02", "PRNT-STRM", "WHITE // BLK", "SYS // 387", "X — X"];
            let lbl = labels[rng.gen_range(0..labels.len())];
            let scale = PxScale::from(68.0);
            let (tw, th) = text_size(scale, &font, lbl);
            let tx = rx + (430 - tw as i32) / 2;
            let ty = 940 + (155 - th as i32) / 2;
            draw_text_mut(&mut img, fg, tx, ty, scale, &font, lbl);
        }
    }

    // E2. Dolny box z prawdziwym kodem kreskowym "PRINTSTREAM" (bez podpisu)
    let bc_bottom_box = Rect::at(rx, 1125).of_size(430, 165);
    draw_corner_brackets(&mut img, bc_bottom_box, 20, 4, fg);
    draw_printstream_barcode(&mut img, rx + 30, 1152, 370, 110, fg);

    // E3. Prawy dolny box: Poziome pasy przechodzące płynnie w ukośne pasy (===//// z arkusza SVG)
    let stripe_box = Rect::at(rx + 460, 940).of_size(440, 350);
    draw_corner_brackets(&mut img, stripe_box, 22, 4, fg);

    for h_idx in 0..4 {
        let hy = 1140 + h_idx * 26;
        draw_filled_rect_mut(&mut img, Rect::at(rx + 490, hy).of_size(140, 13), fg);
    }
    for s in 0..5 {
        let sx = (rx + 650 + s * 42) as f32;
        draw_sharp_line(&mut img, sx - 25.0, 1230.0, sx + 35.0, 1000.0, 14.0, fg);
    }

    // 4. Napis "// PRINTSTREAM" przed połyskiem, żeby też dostał efekt perłowy
    effects::draw_watermark(&mut img, white_theme);
    effects::apply_pearlescent_sheen(&mut img, &mut rng);

    if img.save(output_path).is_ok() {
        windows_api::set_wallpaper(output_path);
    }
}
