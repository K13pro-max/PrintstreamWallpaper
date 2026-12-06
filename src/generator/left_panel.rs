use super::primitives::{
    draw_checkerboard, draw_checkered_x, draw_corner_brackets, draw_heart, draw_heavy_o,
    draw_heavy_x, draw_icon_box, draw_printstream_barcode, draw_segmented_x, draw_segmented_y,
    draw_sharp_line, draw_slanted_bar,
};
use ab_glyph::{FontRef, PxScale};
use image::{Rgb, RgbImage};
use imageproc::{
    drawing::{draw_filled_rect_mut, draw_text_mut},
    rect::Rect,
};
use rand::{rngs::StdRng, Rng};

pub fn draw_left_section(
    img: &mut RgbImage,
    rng: &mut StdRng,
    fg: Rgb<u8>,
    bg: Rgb<u8>,
    white_theme: bool,
    font_opt: Option<&[u8]>,
) {
    let hs = 185.0;
    let th = 78;
    let c1_x = 420.0;
    let c2_x = 1040.0;
    let r1_y = 330.0;
    let r2_y = 770.0;

    // 1. Monumentalna siatka 2x2 (6 losowych układów)
    match rng.gen_range(0..6) {
        0 => {
            draw_checkered_x(img, c1_x, r1_y, hs, th, fg, bg);
            draw_segmented_x(img, c2_x, r1_y, hs, th as f32, fg, bg);
            draw_checkered_x(img, c1_x, r2_y, hs, th, fg, bg);
            draw_segmented_y(img, c2_x, r2_y, hs, th as f32, fg, bg);
        }
        1 => {
            draw_heavy_o(img, c1_x as i32, r1_y as i32, (hs * 0.92) as i32, th - 6, fg);
            draw_sharp_line(img, c1_x - hs * 0.85, r1_y + hs * 0.85, c1_x + hs * 0.85, r1_y - hs * 0.85, 28.0, fg);
            draw_checkered_x(img, c2_x, r1_y, hs, th, fg, bg);
            draw_segmented_x(img, c1_x, r2_y, hs, th as f32, fg, bg);
            draw_checkered_x(img, c2_x, r2_y, hs, th, fg, bg);
        }
        2 => {
            draw_checkered_x(img, c1_x, r1_y, hs, th, fg, bg);
            draw_heavy_x(img, c2_x, r1_y, hs, th, fg);
            draw_segmented_y(img, c1_x, r2_y, hs, th as f32, fg, bg);
            draw_heavy_o(img, c2_x as i32, r2_y as i32, (hs * 0.92) as i32, th - 6, fg);
            draw_sharp_line(img, c2_x - hs * 0.85, r2_y + hs * 0.85, c2_x + hs * 0.85, r2_y - hs * 0.85, 28.0, fg);
        }
        3 => {
            draw_segmented_x(img, c1_x, r1_y, hs, th as f32, fg, bg);
            draw_segmented_x(img, c2_x, r1_y, hs, th as f32, fg, bg);
            draw_checkered_x(img, c1_x, r2_y, hs, th, fg, bg);
            draw_checkered_x(img, c2_x, r2_y, hs, th, fg, bg);
        }
        4 => {
            draw_checkered_x(img, 480.0, 550.0, 290.0, 115, fg, bg);
            draw_segmented_x(img, 1080.0, r1_y, hs * 0.88, (th - 8) as f32, fg, bg);
            draw_segmented_y(img, 1080.0, r2_y, hs * 0.88, (th - 8) as f32, fg, bg);
        }
        _ => {
            draw_heavy_x(img, c1_x, r1_y, hs, th, fg);
            draw_checkered_x(img, c2_x, r1_y, hs, th, fg, bg);
            draw_checkered_x(img, c1_x, r2_y, hs, th, fg, bg);
            draw_segmented_x(img, c2_x, r2_y, hs, th as f32, fg, bg);
        }
    }

    // 2. Dolny lewy box
    let care_box = Rect::at(140, 1060).of_size(340, 230);
    draw_corner_brackets(img, care_box, 24, 5, fg);
    if rng.gen_bool(0.6) {
        if let Some(fdata) = font_opt {
            if let Ok(font) = FontRef::try_from_slice(fdata) {
                draw_text_mut(img, fg, 175, 1110, PxScale::from(42.0), &font, "HANDLE_");
                draw_text_mut(img, fg, 175, 1165, PxScale::from(42.0), &font, "WITH_CARE;");
                let mode_lbl = if white_theme { "// WHITEOUT_MODE" } else { "// OLED_SAFE_MODE" };
                draw_text_mut(img, fg, 175, 1230, PxScale::from(24.0), &font, mode_lbl);
            }
        }
    } else {
        draw_sharp_line(img, 215.0, 1175.0, 265.0, 1175.0, 7.0, fg);
        draw_sharp_line(img, 240.0, 1150.0, 240.0, 1200.0, 7.0, fg);
        draw_icon_box(img, 300, 1100, 64, false, fg);
        draw_icon_box(img, 380, 1100, 64, true, fg);
        draw_checkerboard(img, 300, 1185, 7, 3, 20, fg);
    }

    // 3. Dolny perłowy panel w negatywie
    let neg_panel = Rect::at(520, 1060).of_size(880, 230);
    draw_filled_rect_mut(img, neg_panel, fg);
    let p_cy = 1175.0;
    match rng.gen_range(0..3) {
        0 => {
            draw_checkered_x(img, 635.0, p_cy, 58.0, 26, bg, fg);
            draw_checkered_x(img, 785.0, p_cy, 58.0, 26, bg, fg);
            draw_heart(img, 945.0, p_cy - 10.0, 2.8, bg);
            for s in 0..7 {
                let sx = 1065.0 + s as f32 * 44.0;
                draw_slanted_bar(img, sx - 18.0, p_cy + 65.0, sx + 24.0, p_cy - 65.0, 18.0, bg);
            }
        }
        1 => {
            draw_heavy_o(img, 635, p_cy as i32, 56, 22, bg);
            draw_checkered_x(img, 785.0, p_cy, 58.0, 26, bg, fg);
            draw_printstream_barcode(img, 895, 1110, 460, 130, bg);
        }
        _ => {
            for a in 0..4 {
                let ax = (600 + a * 115) as f32;
                draw_sharp_line(img, ax - 32.0, p_cy - 52.0, ax + 28.0, p_cy, 20.0, bg);
                draw_sharp_line(img, ax + 28.0, p_cy, ax - 32.0, p_cy + 52.0, 20.0, bg);
            }
            draw_checkered_x(img, 1120.0, p_cy, 58.0, 26, bg, fg);
            draw_checkered_x(img, 1270.0, p_cy, 58.0, 26, bg, fg);
        }
    }
}
