use image::{Rgb, RgbImage};
use imageproc::{drawing::draw_polygon_mut, point::Point};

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

/// Rysuje równoległobok (ukośny pasek) z idealnie poziomymi krawędziami na górze i dole
pub fn draw_slanted_bar(
    img: &mut RgbImage,
    x_bottom: f32,
    y_bottom: f32,
    x_top: f32,
    y_top: f32,
    horiz_width: f32,
    color: Rgb<u8>,
) {
    let hw = horiz_width * 0.5;
    let pts = [
        Point::new((x_top - hw).round() as i32, y_top.round() as i32),
        Point::new((x_top + hw).round() as i32, y_top.round() as i32),
        Point::new((x_bottom + hw).round() as i32, y_bottom.round() as i32),
        Point::new((x_bottom - hw).round() as i32, y_bottom.round() as i32),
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
    let r_in = (radius as f32 - thickness as f32 * 0.5).max(0.0);
    let r_out = radius as f32 + thickness as f32 * 0.5;
    let r_in_sq = r_in * r_in;
    let r_out_sq = r_out * r_out;

    let min_x = (cx - r_out.ceil() as i32).max(0);
    let max_x = (cx + r_out.ceil() as i32).min(img.width() as i32 - 1);
    let min_y = (cy - r_out.ceil() as i32).max(0);
    let max_y = (cy + r_out.ceil() as i32).min(img.height() as i32 - 1);

    for y in min_y..=max_y {
        let dy = (y - cy) as f32;
        for x in min_x..=max_x {
            let dx = (x - cx) as f32;
            let dist_sq = dx * dx + dy * dy;
            if dist_sq >= r_in_sq && dist_sq <= r_out_sq {
                img.put_pixel(x as u32, y as u32, color);
            }
        }
    }
}

pub fn draw_crescent_o(
    img: &mut RgbImage,
    cx: i32,
    cy: i32,
    radius: i32,
    thickness: i32,
    fg: Rgb<u8>,
    _bg: Rgb<u8>,
) {
    let r_in = (radius as f32 - thickness as f32 * 0.5).max(0.0);
    let r_out = radius as f32 + thickness as f32 * 0.5;
    let r_in_sq = r_in * r_in;
    let r_out_sq = r_out * r_out;

    let min_x = (cx - r_out.ceil() as i32).max(0);
    let max_x = (cx + r_out.ceil() as i32).min(img.width() as i32 - 1);
    let min_y = (cy - r_out.ceil() as i32).max(0);
    let max_y = (cy + r_out.ceil() as i32).min(img.height() as i32 - 1);

    let gap_angle = 0.78_f32;

    for y in min_y..=max_y {
        let dy = (y - cy) as f32;
        for x in min_x..=max_x {
            let dx = (x - cx) as f32;
            let dist_sq = dx * dx + dy * dy;
            if dist_sq >= r_in_sq && dist_sq <= r_out_sq {
                let angle = dy.atan2(dx);
                if angle.abs() > gap_angle {
                    img.put_pixel(x as u32, y as u32, fg);
                }
            }
        }
    }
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

fn dist_to_segment(px: f32, py: f32, x0: f32, y0: f32, x1: f32, y1: f32) -> f32 {
    let vx = x1 - x0;
    let vy = y1 - y0;
    let wx = px - x0;
    let wy = py - y0;
    let len_sq = vx * vx + vy * vy;
    let t = if len_sq > 0.0 {
        (wx * vx + wy * vy) / len_sq
    } else {
        0.0
    }
        .clamp(0.0, 1.0);
    let proj_x = x0 + t * vx;
    let proj_y = y0 + t * vy;
    (px - proj_x).hypot(py - proj_y)
}

fn point_in_poly(px: f32, py: f32, poly: &[(f32, f32)]) -> bool {
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        let intersect = ((yi > py) != (yj > py))
            && (px < (xj - xi) * (py - yi) / (yj - yi + 1e-6) + xi);
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}

pub fn draw_hollow_heart(img: &mut RgbImage, cx: f32, cy: f32, scale: f32, fg: Rgb<u8>) {
    let s = 22.0 * scale;
    let poly = [
        (cx, cy - s * 0.35),
        (cx + s * 0.55, cy - s * 0.90),
        (cx + s * 1.10, cy - s * 0.35),
        (cx, cy + s * 0.75),
        (cx - s * 1.10, cy - s * 0.35),
        (cx - s * 0.55, cy - s * 0.90),
    ];

    let stroke_w = 3.4 * scale;

    let min_x = (cx - s * 1.2).floor().max(0.0) as u32;
    let max_x = (cx + s * 1.2).ceil().min(img.width() as f32 - 1.0) as u32;
    let min_y = (cy - s * 1.0).floor().max(0.0) as u32;
    let max_y = (cy + s * 0.9).ceil().min(img.height() as f32 - 1.0) as u32;

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            let px = x as f32 + 0.5;
            let py = y as f32 + 0.5;
            if point_in_poly(px, py, &poly) {
                let mut min_d = f32::MAX;
                for i in 0..poly.len() {
                    let (x0, y0) = poly[i];
                    let (x1, y1) = poly[(i + 1) % poly.len()];
                    min_d = min_d.min(dist_to_segment(px, py, x0, y0, x1, y1));
                }
                if min_d <= stroke_w {
                    img.put_pixel(x, y, fg);
                }
            }
        }
    }
}
/// Rysuje idealnie ostry szewron (strzałkę '>' lub '<') jako jeden spójny 6-kąt bez wcięcia na czubku
pub fn draw_chevron(
    img: &mut RgbImage,
    tip_x: f32,
    cy: f32,
    arm_w: f32,
    half_h: f32,
    thickness: f32,
    dir: f32, // 1.0 dla '>', -1.0 dla '<'
    color: Rgb<u8>,
) {
    // Pozioma grubość ramienia (dla kąta ~45° to thickness * sqrt(2))
    let horiz_t = thickness * 1.4142;
    let back_x = tip_x - dir * arm_w;

    let pts = [
        Point::new((back_x - dir * horiz_t).round() as i32, (cy - half_h).round() as i32),
        Point::new(back_x.round() as i32, (cy - half_h).round() as i32),
        Point::new(tip_x.round() as i32, cy.round() as i32),
        Point::new(back_x.round() as i32, (cy + half_h).round() as i32),
        Point::new((back_x - dir * horiz_t).round() as i32, (cy + half_h).round() as i32),
        Point::new((tip_x - dir * horiz_t).round() as i32, cy.round() as i32),
    ];
    draw_polygon_mut(img, &pts, color);
}

