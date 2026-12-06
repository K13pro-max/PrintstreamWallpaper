use super::primitives::{
    draw_checkerboard, draw_corner_brackets, draw_crescent_o, draw_heart, draw_heavy_o,
    draw_hollow_heart, draw_icon_box, draw_printstream_barcode, draw_sharp_line, draw_slanted_bar,
};
use ab_glyph::{FontRef, PxScale};
use image::{Rgb, RgbImage};
use imageproc::{
    drawing::{draw_filled_rect_mut, draw_text_mut, text_size},
    rect::Rect,
};
use rand::{rngs::StdRng, seq::SliceRandom, Rng};

pub fn draw_right_section(
    img: &mut RgbImage,
    rng: &mut StdRng,
    seed: u64,
    fg: Rgb<u8>,
    bg: Rgb<u8>,
    font_opt: Option<&[u8]>,
) {
    let rx = 1530;

    // A1. Box z sercem
    let heart_box = Rect::at(rx, 120).of_size(420, 280);
    draw_corner_brackets(img, heart_box, 28, 5, fg);
    if rng.gen_bool(0.5) {
        draw_heart(img, (rx + 145) as f32, 250.0, 3.6, fg);
        draw_hollow_heart(img, (rx + 285) as f32, 250.0, 3.6, fg);
    } else {
        draw_hollow_heart(img, (rx + 105) as f32, 250.0, 2.8, fg);
        draw_heart(img, (rx + 210) as f32, 250.0, 3.2, fg);
        draw_hollow_heart(img, (rx + 315) as f32, 250.0, 2.8, fg);
    }

    // A2. Box obok serca (kod kreskowy lub pikselowe schodki)
    let barcode_box = Rect::at(rx + 450, 120).of_size(450, 280);
    draw_corner_brackets(img, barcode_box, 28, 5, fg);
    if rng.gen_bool(0.6) {
        let mut bx = rx + 485;
        while bx < rx + 865 {
            let thick = rng.gen_range(6..20);
            let gap = rng.gen_range(8..20);
            if bx + thick <= rx + 865 {
                draw_filled_rect_mut(img, Rect::at(bx, 165).of_size(thick as u32, 190), fg);
            }
            bx += thick + gap;
        }
    } else {
        let sq = 22;
        for col in 0..17 {
            let row_off = match col % 4 {
                0 => 1,
                1 => 0,
                2 => 1,
                _ => 2,
            };
            draw_filled_rect_mut(
                img,
                Rect::at(rx + 488 + col * sq, 185 + row_off * sq).of_size(sq as u32, sq as u32),
                fg,
            );
            draw_filled_rect_mut(
                img,
                Rect::at(rx + 488 + col * sq, 285 + (2 - row_off) * sq).of_size(sq as u32, sq as u32),
                fg,
            );
        }
    }

    // B. Środkowy pas
    if rng.gen_bool(0.55) {
        draw_checkerboard(img, rx, 435, 25, 3, 36, fg);
    } else {
        for idx in 0..6 {
            let ox = rx + 75 + idx * 150;
            let oy = 490;
            if idx % 2 == 0 {
                draw_heavy_o(img, ox, oy, 46, 14, fg);
            } else {
                draw_crescent_o(img, ox, oy, 46, 14, fg, bg);
            }
        }
    }

    // C1. Lewy blok tekstowy
    let cmd_box = Rect::at(rx, 575).of_size(530, 150);
    draw_corner_brackets(img, cmd_box, 22, 4, fg);
    if let Some(fdata) = font_opt {
        if let Ok(font) = FontRef::try_from_slice(fdata) {
            let labels = [
                "_precise_flick;",
                "_MANTRA_SYSTEM;",
                "PRNT_STRM // 001",
                "WHITE_PEARL;",
            ];
            let lbl = labels[rng.gen_range(0..labels.len())];
            draw_text_mut(img, fg, rx + 28, 628, PxScale::from(42.0), &font, lbl);
        }
    }

    // C2. Prawy blok obok: celownik + ID
    let side_box = Rect::at(rx + 560, 575).of_size(340, 150);
    draw_corner_brackets(img, side_box, 22, 4, fg);

    let target_cx = rx + 635;
    let target_cy = 650;
    draw_heavy_o(img, target_cx, target_cy, 32, 6, fg);
    draw_sharp_line(img, (target_cx - 46) as f32, target_cy as f32, (target_cx + 46) as f32, target_cy as f32, 4.0, fg);
    draw_sharp_line(img, target_cx as f32, (target_cy - 46) as f32, target_cx as f32, (target_cy + 46) as f32, 4.0, fg);

    if let Some(fdata) = font_opt {
        if let Ok(font) = FontRef::try_from_slice(fdata) {
            let tag = format!("ID // {:03}", seed);
            draw_text_mut(img, fg, rx + 705, 622, PxScale::from(26.0), &font, &tag);
            draw_text_mut(img, fg, rx + 705, 658, PxScale::from(20.0), &font, "FINISH_OK;");
        }
    }

    // D. Rząd ikon wektorowych (tasowana kolejność)
    let mut icon_order = [0u8, 1, 2, 3];
    icon_order.shuffle(rng);
    for (slot, &icon_id) in icon_order.iter().enumerate() {
        let ix = rx + 65 + (slot as i32) * 115;
        let iy = 835;
        match icon_id {
            0 => {
                draw_heavy_o(img, ix, iy, 40, 13, fg);
                draw_sharp_line(img, (ix - 42) as f32, (iy + 42) as f32, (ix + 42) as f32, (iy - 42) as f32, 11.0, fg);
            }
            1 => draw_crescent_o(img, ix, iy, 40, 13, fg, bg),
            2 => draw_icon_box(img, ix - 38, iy - 38, 76, false, fg),
            _ => {
                let plus_box = Rect::at(ix - 38, iy - 38).of_size(76, 76);
                draw_corner_brackets(img, plus_box, 15, 4, fg);
                draw_sharp_line(img, (ix - 16) as f32, iy as f32, (ix + 16) as f32, iy as f32, 6.0, fg);
                draw_sharp_line(img, ix as f32, (iy - 16) as f32, ix as f32, (iy + 16) as f32, 6.0, fg);
            }
        }
    }

    let arrow_dir = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
    for a in 0..3 {
        let ax = (rx + 550 + a * 120) as f32;
        draw_sharp_line(img, ax - 28.0 * arrow_dir, 785.0, ax + 24.0 * arrow_dir, 835.0, 16.0, fg);
        draw_sharp_line(img, ax + 24.0 * arrow_dir, 835.0, ax - 28.0 * arrow_dir, 885.0, 16.0, fg);
    }

    // E1. Górny box tekstowy
    let label_box = Rect::at(rx, 940).of_size(430, 155);
    draw_corner_brackets(img, label_box, 20, 4, fg);
    if let Some(fdata) = font_opt {
        if let Ok(font) = FontRef::try_from_slice(fdata) {
            let labels = ["XX // 02", "PRNT-STRM", "WHITE // BLK", "SYS // 387", "X — X"];
            let lbl = labels[rng.gen_range(0..labels.len())];
            let scale = PxScale::from(68.0);
            let (tw, th) = text_size(scale, &font, lbl);
            let tx = rx + (430 - tw as i32) / 2;
            let ty = 940 + (155 - th as i32) / 2;
            draw_text_mut(img, fg, tx, ty, scale, &font, lbl);
        }
    }

    // E2. Dolny box z kodem kreskowym "PRINTSTREAM"
    let bc_bottom_box = Rect::at(rx, 1125).of_size(430, 165);
    draw_corner_brackets(img, bc_bottom_box, 20, 4, fg);
    draw_printstream_barcode(img, rx + 30, 1152, 370, 110, fg);

    // E3. Prawy dolny box (poziome pasy przechodzące w ukośne o idealnie poziomych ścięciach)
    let stripe_box = Rect::at(rx + 460, 940).of_size(440, 350);
    draw_corner_brackets(img, stripe_box, 22, 4, fg);
    match rng.gen_range(0..3) {
        0 => {
            for h_idx in 0..4 {
                let hy = 1140 + h_idx * 26;
                draw_filled_rect_mut(img, Rect::at(rx + 490, hy).of_size(145, 13), fg);
            }
            for s in 0..5 {
                let sx = (rx + 642 + s * 42) as f32;
                draw_slanted_bar(img, sx, 1231.0, sx + 55.0, 995.0, 18.0, fg);
            }
        }
        1 => {
            for s in 0..8 {
                let sx = (rx + 505 + s * 46) as f32;
                draw_slanted_bar(img, sx, 1240.0, sx + 55.0, 990.0, 18.0, fg);
            }
        }
        _ => {
            for sy in 0..3 {
                for sx in 0..4 {
                    let ix = rx + 505 + sx * 92;
                    let iy = 985 + sy * 92;
                    draw_icon_box(img, ix, iy, 68, (sx + sy) % 2 == 0, fg);
                }
            }
        }
    }
}
