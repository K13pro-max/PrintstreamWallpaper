use super::shapes::draw_sharp_line;
use image::{Rgb, RgbImage};
use imageproc::{drawing::draw_filled_rect_mut, rect::Rect};

pub fn draw_heavy_x(
    img: &mut RgbImage,
    cx: f32,
    cy: f32,
    half_size: f32,
    thickness: i32,
    color: Rgb<u8>,
) {
    let th = thickness as f32;
    draw_sharp_line(img, cx - half_size, cy - half_size, cx + half_size, cy + half_size, th, color);
    draw_sharp_line(img, cx - half_size, cy + half_size, cx + half_size, cy - half_size, th, color);
}

pub fn draw_checkered_x(
    img: &mut RgbImage,
    cx: f32,
    cy: f32,
    half_size: f32,
    thickness: i32,
    fg: Rgb<u8>,
    bg: Rgb<u8>,
) {
    draw_heavy_x(img, cx, cy, half_size, thickness, fg);

    let sq = (thickness as f32 * 0.24).round().max(4.0) as i32;
    for r in -2i32..=2 {
        for c in -2i32..=2 {
            if r.abs() + c.abs() <= 2 && (r + c).abs() % 2 == 0 {
                let px = cx.round() as i32 + c * sq - sq / 2;
                let py = cy.round() as i32 + r * sq - sq / 2;
                draw_filled_rect_mut(img, Rect::at(px, py).of_size(sq as u32, sq as u32), bg);
            }
        }
    }
}

pub fn draw_segmented_x(
    img: &mut RgbImage,
    cx: f32,
    cy: f32,
    half_size: f32,
    thickness: f32,
    fg: Rgb<u8>,
    bg: Rgb<u8>,
) {
    draw_sharp_line(img, cx - half_size, cy - half_size, cx + half_size, cy + half_size, thickness, fg);
    draw_sharp_line(img, cx - half_size, cy + half_size, cx + half_size, cy - half_size, thickness, fg);

    let inner = (thickness - 8.0).max(4.0);
    let hs_in = half_size - 3.0;
    draw_sharp_line(img, cx - hs_in, cy - hs_in, cx + hs_in, cy + hs_in, inner, bg);
    draw_sharp_line(img, cx - hs_in, cy + hs_in, cx + hs_in, cy - hs_in, inner, bg);

    for &t in &[-0.62, -0.26, 0.26, 0.62] {
        let px1 = cx + half_size * t;
        let py1 = cy + half_size * t;
        draw_sharp_line(img, px1 - 22.0, py1 + 22.0, px1 + 22.0, py1 - 22.0, 14.0, bg);

        let px2 = cx + half_size * t;
        let py2 = cy - half_size * t;
        draw_sharp_line(img, px2 - 22.0, py2 - 22.0, px2 + 22.0, py2 + 22.0, 14.0, bg);
    }

    for &t in &[-0.55, 0.0, 0.55] {
        let px = cx + half_size * t;
        let py = cy + half_size * t;
        draw_sharp_line(img, px - 8.0, py, px + 8.0, py, 3.0, fg);
        draw_sharp_line(img, px, py - 8.0, px, py + 8.0, 3.0, fg);
    }
}

pub fn draw_segmented_y(
    img: &mut RgbImage,
    cx: f32,
    cy: f32,
    half_size: f32,
    thickness: f32,
    fg: Rgb<u8>,
    bg: Rgb<u8>,
) {
    draw_sharp_line(img, cx - half_size, cy - half_size, cx, cy, thickness, fg);
    draw_sharp_line(img, cx + half_size, cy - half_size, cx, cy, thickness, fg);
    draw_sharp_line(img, cx, cy - 4.0, cx, cy + half_size, thickness, fg);

    let inner = (thickness - 8.0).max(4.0);
    let hs_in = half_size - 3.0;
    draw_sharp_line(img, cx - hs_in, cy - hs_in, cx, cy, inner, bg);
    draw_sharp_line(img, cx + hs_in, cy - hs_in, cx, cy, inner, bg);
    draw_sharp_line(img, cx, cy - 2.0, cx, cy + hs_in, inner, bg);

    for &t in &[0.35, 0.68] {
        let lx = cx - half_size * t;
        let ly = cy - half_size * t;
        draw_sharp_line(img, lx - 20.0, ly + 20.0, lx + 20.0, ly - 20.0, 14.0, bg);

        let rx = cx + half_size * t;
        let ry = cy - half_size * t;
        draw_sharp_line(img, rx - 20.0, ry - 20.0, rx + 20.0, ry + 20.0, 14.0, bg);

        let by = cy + half_size * t;
        draw_sharp_line(img, cx - 28.0, by, cx + 28.0, by, 14.0, bg);
    }
}
