use image::{Rgb, RgbImage};
use imageproc::{
    drawing::{draw_hollow_circle_mut, draw_polygon_mut},
    point::Point,
};

pub fn draw_sharp_line(
    img: &mut RgbImage,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    thickness: f32,
    color: Rgb<u8>,
) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let len = dx.hypot(dy);
    if len < 0.001 {
        return;
    }
    let nx = -dy / len * (thickness * 0.5);
    let ny = dx / len * (thickness * 0.5);

    let pts = [
        Point::new((x0 + nx).round() as i32, (y0 + ny).round() as i32),
        Point::new((x1 + nx).round() as i32, (y1 + ny).round() as i32),
        Point::new((x1 - nx).round() as i32, (y1 - ny).round() as i32),
        Point::new((x0 - nx).round() as i32, (y0 - ny).round() as i32),
    ];
    draw_polygon_mut(img, &pts, color);
}

pub fn draw_four_point_sparkle(img: &mut RgbImage, cx: f32, cy: f32, radius: f32, color: Rgb<u8>) {
    let steps = 64;
    let mut pts = Vec::with_capacity(steps);
    for i in 0..steps {
        let theta = (i as f32 / steps as f32) * 2.0 * std::f32::consts::PI;
        let cos_t = theta.cos();
        let sin_t = theta.sin();
        let x = cx + radius * cos_t.abs().powf(2.6) * cos_t.signum();
        let y = cy + radius * sin_t.abs().powf(2.6) * sin_t.signum();
        pts.push(Point::new(x.round() as i32, y.round() as i32));
    }
    draw_polygon_mut(img, &pts, color);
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

pub fn draw_crescent_o(
    img: &mut RgbImage,
    cx: i32,
    cy: i32,
    radius: i32,
    thickness: i32,
    fg: Rgb<u8>,
    bg: Rgb<u8>,
) {
    draw_heavy_o(img, cx, cy, radius, thickness, fg);
    let cut_r = (radius + thickness) as f32;
    draw_sharp_line(
        img,
        cx as f32 + 4.0,
        cy as f32 - 4.0,
        cx as f32 + cut_r,
        cy as f32 - cut_r * 0.4,
        cut_r * 0.9,
        bg,
    );
}

pub fn draw_heart(img: &mut RgbImage, cx: f32, cy: f32, scale: f32, color: Rgb<u8>) {
    let s = 14.0 * scale;
    let pts = [
        Point::new(cx.round() as i32, (cy - s * 0.45).round() as i32),
        Point::new((cx + s * 0.75).round() as i32, (cy - s * 1.1).round() as i32),
        Point::new((cx + s * 1.45).round() as i32, (cy - s * 0.35).round() as i32),
        Point::new(cx.round() as i32, (cy + s * 1.25).round() as i32),
        Point::new((cx - s * 1.45).round() as i32, (cy - s * 0.35).round() as i32),
        Point::new((cx - s * 0.75).round() as i32, (cy - s * 1.1).round() as i32),
    ];
    draw_polygon_mut(img, &pts, color);
}

pub fn draw_double_heart(img: &mut RgbImage, cx: f32, cy: f32, scale: f32, fg: Rgb<u8>, bg: Rgb<u8>) {
    draw_heart(img, cx, cy, scale, fg);
    draw_heart(img, cx, cy, scale * 0.76, bg);
    draw_heart(img, cx, cy, scale * 0.52, fg);
    draw_heart(img, cx, cy, scale * 0.28, bg);
}
