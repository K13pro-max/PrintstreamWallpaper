use super::{H, W};
use image::{Rgb, RgbImage};
use imageproc::drawing::{draw_filled_circle_mut, draw_hollow_circle_mut, draw_line_segment_mut};

pub fn draw_thick_line(
    img: &mut RgbImage,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    thickness: i32,
    color: Rgb<u8>,
) {
    let dist = (x1 - x0).hypot(y1 - y0);
    let steps = (dist.ceil() as i32).max(1);
    let radius = (thickness / 2).max(1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let cx = (x0 + t * (x1 - x0)).round() as i32;
        let cy = (y0 + t * (y1 - y0)).round() as i32;
        draw_filled_circle_mut(img, (cx, cy), radius, color);
    }
}

pub fn draw_heavy_x(
    img: &mut RgbImage,
    cx: f32,
    cy: f32,
    half_size: f32,
    thickness: i32,
    color: Rgb<u8>,
) {
    draw_thick_line(
        img,
        cx - half_size,
        cy - half_size,
        cx + half_size,
        cy + half_size,
        thickness,
        color,
    );
    draw_thick_line(
        img,
        cx - half_size,
        cy + half_size,
        cx + half_size,
        cy - half_size,
        thickness,
        color,
    );
}

pub fn draw_heavy_o(
    img: &mut RgbImage,
    cx: i32,
    cy: i32,
    radius: i32,
    thickness: i32,
    color: Rgb<u8>,
) {
    let start_r = (radius - thickness / 2).max(1);
    let end_r = radius + thickness / 2;
    for r in start_r..=end_r {
        draw_hollow_circle_mut(img, (cx, cy), r, color);
    }
}

pub fn draw_cell_border(img: &mut RgbImage, x0: i32, y0: i32, size: i32, color: Rgb<u8>) {
    let x1 = (x0 + size).min(W as i32 - 1) as f32;
    let y1 = (y0 + size).min(H as i32 - 1) as f32;
    let fx0 = x0 as f32;
    let fy0 = y0 as f32;

    draw_line_segment_mut(img, (fx0, fy0), (x1, fy0), color);
    draw_line_segment_mut(img, (x1, fy0), (x1, y1), color);
    draw_line_segment_mut(img, (x1, y1), (fx0, y1), color);
    draw_line_segment_mut(img, (fx0, y1), (fx0, fy0), color);
}
