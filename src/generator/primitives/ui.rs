use super::shapes::draw_sharp_line;
use image::{Rgb, RgbImage};
use imageproc::{
    drawing::{draw_filled_rect_mut, draw_line_segment_mut},
    rect::Rect,
};

pub fn draw_icon_box(img: &mut RgbImage, x0: i32, y0: i32, size: i32, is_plus: bool, fg: Rgb<u8>) {
    let th = 4.0;
    let x1 = (x0 + size) as f32;
    let y1 = (y0 + size) as f32;
    let fx0 = x0 as f32;
    let fy0 = y0 as f32;

    draw_sharp_line(img, fx0, fy0, x1, fy0, th, fg);
    draw_sharp_line(img, x1, fy0, x1, y1, th, fg);
    draw_sharp_line(img, x1, y1, fx0, y1, th, fg);
    draw_sharp_line(img, fx0, y1, fx0, fy0, th, fg);

    let cx = fx0 + size as f32 * 0.5;
    let cy = fy0 + size as f32 * 0.5;
    let arm = size as f32 * 0.24;
    if is_plus {
        draw_sharp_line(img, cx - arm, cy, cx + arm, cy, 4.0, fg);
        draw_sharp_line(img, cx, cy - arm, cx, cy + arm, 4.0, fg);
    } else {
        draw_sharp_line(img, cx - arm, cy - arm, cx + arm, cy + arm, 4.0, fg);
        draw_sharp_line(img, cx - arm, cy + arm, cx + arm, cy - arm, 4.0, fg);
    }
}

pub fn draw_corner_brackets(img: &mut RgbImage, rect: Rect, arm_len: i32, thick: i32, color: Rgb<u8>) {
    let l = rect.left();
    let r = rect.right();
    let t = rect.top();
    let b = rect.bottom();

    for i in 0..thick {
        draw_line_segment_mut(img, (l as f32, (t + i) as f32), ((l + arm_len) as f32, (t + i) as f32), color);
        draw_line_segment_mut(img, ((l + i) as f32, t as f32), ((l + i) as f32, (t + arm_len) as f32), color);

        draw_line_segment_mut(img, ((r - arm_len) as f32, (t + i) as f32), (r as f32, (t + i) as f32), color);
        draw_line_segment_mut(img, ((r - i) as f32, t as f32), ((r - i) as f32, (t + arm_len) as f32), color);

        draw_line_segment_mut(img, (l as f32, (b - i) as f32), ((l + arm_len) as f32, (b - i) as f32), color);
        draw_line_segment_mut(img, ((l + i) as f32, (b - arm_len) as f32), ((l + i) as f32, b as f32), color);

        draw_line_segment_mut(img, ((r - arm_len) as f32, (b - i) as f32), (r as f32, (b - i) as f32), color);
        draw_line_segment_mut(img, ((r - i) as f32, (b - arm_len) as f32), ((r - i) as f32, b as f32), color);
    }
}

pub fn draw_checkerboard(img: &mut RgbImage, x0: i32, y0: i32, cols: i32, rows: i32, sq: i32, color: Rgb<u8>) {
    for r in 0..rows {
        for c in 0..cols {
            if (r + c) % 2 == 0 {
                draw_filled_rect_mut(
                    img,
                    Rect::at(x0 + c * sq, y0 + r * sq).of_size(sq as u32, sq as u32),
                    color,
                );
            }
        }
    }
}
