use super::shapes::draw_sharp_line;
use image::{Rgb, RgbImage};
use imageproc::{drawing::draw_polygon_mut, point::Point};

/// Rysuje autentyczny znak X z poziomymi końcówkami ramion (jak w oryginale Printstream)
pub fn draw_heavy_x(
    img: &mut RgbImage,
    cx: f32,
    cy: f32,
    half_size: f32,
    thickness: i32,
    color: Rgb<u8>,
) {
    // Pozioma szerokość ramienia (thickness * sqrt(2))
    let arm_w = thickness as f32 * 1.4142;
    let half_arm = arm_w * 0.5;
    let left_outer = cx - half_size;
    let right_outer = cx + half_size;
    let top_y = cy - half_size;
    let bottom_y = cy + half_size;

    // Ramię 1: lewy-górny -> prawy-dolny (z poziomymi końcówkami)
    let arm1 = [
        Point::new((left_outer - half_arm).round() as i32, top_y.round() as i32),
        Point::new((left_outer + half_arm).round() as i32, top_y.round() as i32),
        Point::new((right_outer + half_arm).round() as i32, bottom_y.round() as i32),
        Point::new((right_outer - half_arm).round() as i32, bottom_y.round() as i32),
    ];
    draw_polygon_mut(img, &arm1, color);

    // Ramię 2: lewy-dolny -> prawy-górny (z poziomymi końcówkami)
    let arm2 = [
        Point::new((left_outer - half_arm).round() as i32, bottom_y.round() as i32),
        Point::new((left_outer + half_arm).round() as i32, bottom_y.round() as i32),
        Point::new((right_outer + half_arm).round() as i32, top_y.round() as i32),
        Point::new((right_outer - half_arm).round() as i32, top_y.round() as i32),
    ];
    draw_polygon_mut(img, &arm2, color);
}

/// Rysuje znak X z obróconą o 45° szachownicą 3x3 (5 wyciętych rombów) w centrum przecięcia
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

    // Szerokość prostopadła ramienia to `thickness`, dzielimy przecięcie na siatkę 3x3 obróconą o 45°
    let cell = thickness as f32 / 3.0;
    let inv_sqrt2 = std::f32::consts::FRAC_1_SQRT_2;
    // Wektory jednostkowe wzdłuż obu przekątnych X
    let ux = inv_sqrt2;
    let uy = inv_sqrt2;
    let vx = -inv_sqrt2;
    let vy = inv_sqrt2;

    for r in -1i32..=1 {
        for c in -1i32..=1 {
            // Wycinamy 5 rombów tworzących X (środek oraz 4 narożniki siatki 3x3)
            if (r + c).abs() % 2 == 0 {
                let off_u = c as f32 * cell;
                let off_v = r as f32 * cell;
                let scx = cx + off_u * ux + off_v * vx;
                let scy = cy + off_u * uy + off_v * vy;
                let hc = cell * 0.5;

                let diamond = [
                    Point::new((scx - hc * ux - hc * vx).round() as i32, (scy - hc * uy - hc * vy).round() as i32),
                    Point::new((scx + hc * ux - hc * vx).round() as i32, (scy + hc * uy - hc * vy).round() as i32),
                    Point::new((scx + hc * ux + hc * vx).round() as i32, (scy + hc * uy + hc * vy).round() as i32),
                    Point::new((scx - hc * ux + hc * vx).round() as i32, (scy - hc * uy + hc * vy).round() as i32),
                ];
                draw_polygon_mut(img, &diamond, bg);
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
