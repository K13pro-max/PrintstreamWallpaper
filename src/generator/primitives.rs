use image::{Rgb, RgbImage};
use imageproc::drawing::{draw_filled_circle_mut, draw_hollow_circle_mut};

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

/// Rysuje geometryczne serce Printstream (złożone z dwóch okręgów i trójkąta)
pub fn draw_heart(img: &mut RgbImage, cx: f32, cy: f32, scale: f32, color: Rgb<u8>) {
    let r = (10.0 * scale).round().max(3.0) as i32;
    let rf = r as f32;
    let left_x = (cx - rf * 0.85).round() as i32;
    let right_x = (cx + rf * 0.85).round() as i32;
    let top_y = (cy - rf * 0.45).round() as i32;

    draw_filled_circle_mut(img, (left_x, top_y), r, color);
    draw_filled_circle_mut(img, (right_x, top_y), r, color);

    // Wypełnienie dolnego stożka serca poziomymi odcinkami
    let bottom_y = cy + rf * 1.45;
    let start_y = top_y as f32;
    let steps = (bottom_y - start_y).ceil() as i32;
    for i in 0..=steps {
        let t = i as f32 / steps.max(1) as f32;
        let y = (start_y + t * (bottom_y - start_y)).round() as i32;
        let half_w = (rf * 1.82 * (1.0 - t)).round() as i32;
        if half_w > 0 {
            draw_thick_line(
                img,
                cx - half_w as f32,
                y as f32,
                cx + half_w as f32,
                y as f32,
                2,
                color,
            );
        }
    }
}
