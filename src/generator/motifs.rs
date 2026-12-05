use super::primitives::{draw_heavy_o, draw_heavy_x, draw_thick_line};
use image::{Rgb, RgbImage};
use imageproc::{
    drawing::{draw_filled_circle_mut, draw_filled_rect_mut},
    rect::Rect,
};
use rand::{rngs::StdRng, Rng};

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

    match rng.gen_range(0..7) {
        0 => {
            let off = 34.0 * k;
            let hs = 24.0 * k;
            let th = (12.0 * k).round().max(4.0) as i32;
            draw_heavy_x(img, cx - off, cy, hs, th, fg_color);
            draw_heavy_x(img, cx + off, cy, hs, th, fg_color);
        }
        1 => {
            let off = 34.0 * k;
            let rad = (24.0 * k).round() as i32;
            let hs = 24.0 * k;
            let th = (11.0 * k).round().max(4.0) as i32;
            draw_heavy_o(img, (cx - off) as i32, cy as i32, rad, th, fg_color);
            draw_heavy_x(img, cx + off, cy, hs, th + 1, fg_color);
        }
        2 => {
            let count = if size <= 80 { 3 } else { rng.gen_range(4..7) };
            let horizontal = rng.gen_bool(0.5);
            let margin = (22.0 * k).round() as i32;
            let bar_len = (110.0 * k).round().max(10.0) as u32;
            let bar_thick = (7.0 * k).round().max(3.0) as u32;
            let step = ((size - 2 * margin) / count).max(6);

            for i in 0..count {
                let offset = margin + i * step;
                if horizontal {
                    draw_filled_rect_mut(
                        img,
                        Rect::at(x0 + margin, y0 + offset).of_size(bar_len, bar_thick),
                        fg_color,
                    );
                } else {
                    draw_filled_rect_mut(
                        img,
                        Rect::at(x0 + offset, y0 + margin).of_size(bar_thick, bar_len),
                        fg_color,
                    );
                }
            }
        }
        3 => {
            let r = 42.0 * k;
            let th = (5.0 * k).round().max(2.0) as i32;
            draw_thick_line(img, cx, cy - r, cx + r, cy, th, fg_color);
            draw_thick_line(img, cx + r, cy, cx, cy + r, th, fg_color);
            draw_thick_line(img, cx, cy + r, cx - r, cy, th, fg_color);
            draw_thick_line(img, cx - r, cy, cx, cy - r, th, fg_color);
            draw_heavy_x(img, cx, cy, 10.0 * k, (4.0 * k).max(2.0) as i32, fg_color);
        }
        4 => {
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
        5 => {
            let hs = 38.0 * k;
            let th = (14.0 * k).round().max(4.0) as i32;
            draw_heavy_x(img, cx, cy, hs, th, fg_color);
            let corner_off = (26.0 * k).round() as i32;
            draw_heavy_o(
                img,
                x0 + corner_off,
                y0 + corner_off,
                (9.0 * k).max(4.0) as i32,
                (3.0 * k).max(2.0) as i32,
                fg_color,
            );
        }
        _ => {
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
