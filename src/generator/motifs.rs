use super::primitives::{draw_heart, draw_heavy_o, draw_heavy_x, draw_thick_line};
use ab_glyph::{FontRef, PxScale};
use image::{Rgb, RgbImage};
use imageproc::{
    drawing::{draw_filled_circle_mut, draw_filled_rect_mut, draw_text_mut, text_size},
    rect::Rect,
};
use rand::{rngs::StdRng, Rng};
use std::fs;

pub fn draw_motif(
    img: &mut RgbImage,
    rng: &mut StdRng,
    x0: i32,
    y0: i32,
    size: i32,
    fg_color: Rgb<u8>,
) {
    let empty_chance = if size >= 320 {
        0.35
    } else if size >= 160 {
        0.52
    } else {
        0.62
    };
    if rng.gen_bool(empty_chance) {
        return;
    }

    let s = size as f32;
    let cx = x0 as f32 + s * 0.5;
    let cy = y0 as f32 + s * 0.5;
    let k = s / 160.0;

    match rng.gen_range(0..10) {
        0 => {
            // 1. Kultowe podwójne "XX"
            let off = 34.0 * k;
            let hs = 24.0 * k;
            let th = (12.0 * k).round().max(4.0) as i32;
            draw_heavy_x(img, cx - off, cy, hs, th, fg_color);
            draw_heavy_x(img, cx + off, cy, hs, th, fg_color);
        }
        1 => {
            // 2. "OX" lub "XO"
            let off = 34.0 * k;
            let rad = (24.0 * k).round() as i32;
            let hs = 24.0 * k;
            let th = (11.0 * k).round().max(4.0) as i32;
            if rng.gen_bool(0.5) {
                draw_heavy_o(img, (cx - off) as i32, cy as i32, rad, th, fg_color);
                draw_heavy_x(img, cx + off, cy, hs, th + 1, fg_color);
            } else {
                draw_heavy_x(img, cx - off, cy, hs, th + 1, fg_color);
                draw_heavy_o(img, (cx + off) as i32, cy as i32, rad, th, fg_color);
            }
        }
        2 => {
            // 3. Prawdziwy kod kreskowy (paski o różnej grubości i nierównych odstępach)
            let margin = (22.0 * k).round() as i32;
            let bar_len = (100.0 * k).round().max(16.0) as u32;
            let mut cur_x = x0 + margin;
            let max_x = x0 + size - margin;
            while cur_x < max_x - (8.0 * k) as i32 {
                let thick = ((rng.gen_range(2..9) as f32) * k).round().max(2.0) as u32;
                let gap = ((rng.gen_range(4..12) as f32) * k).round().max(3.0) as i32;
                if cur_x + thick as i32 <= max_x {
                    draw_filled_rect_mut(
                        img,
                        Rect::at(cur_x, y0 + margin + (8.0 * k) as i32).of_size(thick, bar_len),
                        fg_color,
                    );
                }
                cur_x += thick as i32 + gap;
            }
        }
        3 => {
            // 4. Potrójne szewrony kierunkowe ">>>" lub "<<<"
            let dir = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
            let th = (7.0 * k).round().max(3.0) as i32;
            let arm = 22.0 * k;
            for i in -1..=1 {
                let offset_x = cx + (i as f32) * 26.0 * k;
                let tip_x = offset_x + dir * 12.0 * k;
                let back_x = offset_x - dir * 12.0 * k;
                draw_thick_line(img, back_x, cy - arm, tip_x, cy, th, fg_color);
                draw_thick_line(img, tip_x, cy, back_x, cy + arm, th, fg_color);
            }
        }
        4 => {
            // 5. Serce Printstream + mały krzyżyk obok
            draw_heart(img, cx - 10.0 * k, cy, 1.5 * k, fg_color);
            draw_heavy_x(
                img,
                cx + 32.0 * k,
                cy - 18.0 * k,
                8.0 * k,
                (3.0 * k).round().max(2.0) as i32,
                fg_color,
            );
        }
        5 => {
            // 6. Celownik techniczny "⊕" oraz nawiasy narożne "[ ]"
            let rad = (26.0 * k).round().max(8.0) as i32;
            let th = (4.0 * k).round().max(2.0) as i32;
            let cross = 36.0 * k;
            draw_heavy_o(img, cx as i32, cy as i32, rad, th, fg_color);
            draw_thick_line(img, cx - cross, cy, cx + cross, cy, th, fg_color);
            draw_thick_line(img, cx, cy - cross, cx, cy + cross, th, fg_color);

            // Nawiasy narożne [ ]
            let bx = 48.0 * k;
            let by = 44.0 * k;
            let tab = 12.0 * k;
            draw_thick_line(img, cx - bx, cy - by, cx - bx + tab, cy - by, th, fg_color);
            draw_thick_line(img, cx - bx, cy - by, cx - bx, cy + by, th, fg_color);
            draw_thick_line(img, cx - bx, cy + by, cx - bx + tab, cy + by, th, fg_color);

            draw_thick_line(img, cx + bx, cy - by, cx + bx - tab, cy - by, th, fg_color);
            draw_thick_line(img, cx + bx, cy - by, cx + bx, cy + by, th, fg_color);
            draw_thick_line(img, cx + bx, cy + by, cx + bx - tab, cy + by, th, fg_color);
        }
        6 => {
            // 7. Ukośne pasy techniczne (jak na tłumiku M4A1-S Printstream)
            let th = (8.0 * k).round().max(3.0) as i32;
            for i in -2..=2 {
                let shift = (i as f32) * 22.0 * k;
                let x_start = (cx - 28.0 * k + shift).clamp(x0 as f32 + 16.0 * k, x0 as f32 + s - 16.0 * k);
                let x_end = (cx + 28.0 * k + shift).clamp(x0 as f32 + 16.0 * k, x0 as f32 + s - 16.0 * k);
                draw_thick_line(
                    img,
                    x_start,
                    cy + 34.0 * k,
                    x_end,
                    cy - 34.0 * k,
                    th,
                    fg_color,
                );
            }
        }
        7 => {
            // 8. Siatka 3x3 drobnych symboli ("x", "o", "+")
            for sy in 0..3 {
                for sx in 0..3 {
                    let px = x0 as f32 + (32.0 + sx as f32 * 48.0) * k;
                    let py = y0 as f32 + (32.0 + sy as f32 * 48.0) * k;
                    let sub_hs = (7.0 * k).max(3.0);
                    let sub_th = (3.0 * k).round().max(2.0) as i32;
                    match rng.gen_range(0..3) {
                        0 => draw_heavy_x(img, px, py, sub_hs, sub_th, fg_color),
                        1 => draw_heavy_o(img, px as i32, py as i32, sub_hs as i32, sub_th, fg_color),
                        _ => {
                            draw_thick_line(img, px - sub_hs, py, px + sub_hs, py, sub_th, fg_color);
                            draw_thick_line(img, px, py - sub_hs, px, py + sub_hs, sub_th, fg_color);
                        }
                    }
                }
            }
        }
        8 => {
            // 9. Oznaczenia typograficzne Printstream (tylko dla średnich i dużych kratek)
            if size >= 160 {
                let labels = ["PRNT-STRM", "X—X", "001", "WHITE // BLACK", "XX // 02"];
                let label = labels[rng.gen_range(0..labels.len())];
                if let Ok(font_data) = fs::read("C:\\Windows\\Fonts\\arialbd.ttf") {
                    if let Ok(font) = FontRef::try_from_slice(&font_data) {
                        let scale = PxScale::from(20.0 * k);
                        let (tw, th) = text_size(scale, &font, label);
                        let tx = (cx - tw as f32 * 0.5).round() as i32;
                        let ty = (cy - th as f32 * 0.5).round() as i32;
                        draw_text_mut(img, fg_color, tx, ty, scale, &font, label);
                    }
                }
            } else {
                draw_heavy_x(img, cx, cy, 22.0 * k, 5, fg_color);
            }
        }
        _ => {
            // 10. Konstelacja małych kropek
            let dots = if size <= 80 { 6 } else { rng.gen_range(10..20) };
            let pad = (18.0 * k).round().max(8.0) as i32;
            for _ in 0..dots {
                let dx = rng.gen_range(pad..(size - pad).max(pad + 1));
                let dy = rng.gen_range(pad..(size - pad).max(pad + 1));
                let rad = ((rng.gen_range(2..5) as f32) * k).round().max(2.0) as i32;
                draw_filled_circle_mut(img, (x0 + dx, y0 + dy), rad, fg_color);
            }
        }
    }
}
