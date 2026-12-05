use image::{Rgb, RgbImage};
use imageproc::{
    drawing::{draw_filled_rect_mut, draw_hollow_circle_mut, draw_line_segment_mut, draw_polygon_mut},
    point::Point,
    rect::Rect,
};

/// Rysuje ostrą, kanciastą grubą linię jako wielokąt (bez zaokrąglonych końcówek)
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

/// Rysuje pełny, kanciasty znak X (jak na arkuszu naklejek)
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

/// Rysuje obrysowy (pusty w środku) znak X z charakterystycznym krzyżykiem wewnątrz
pub fn draw_hollow_x(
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
    let inner = (thickness - 6.0).max(2.0);
    let hs_in = half_size - 2.0;
    draw_sharp_line(img, cx - hs_in, cy - hs_in, cx + hs_in, cy + hs_in, inner, bg);
    draw_sharp_line(img, cx - hs_in, cy + hs_in, cx + hs_in, cy - hs_in, inner, bg);
    // Drobne przecięcie w centrum
    draw_sharp_line(img, cx - 10.0, cy - 10.0, cx + 10.0, cy + 10.0, 3.0, fg);
    draw_sharp_line(img, cx - 10.0, cy + 10.0, cx + 10.0, cy - 10.0, 3.0, fg);
}

/// Rysuje obrysowy znak Y (charakterystyczny dla układów XXY z referencji)
pub fn draw_hollow_y(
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

    let inner = (thickness - 6.0).max(2.0);
    let hs_in = half_size - 2.0;
    draw_sharp_line(img, cx - hs_in, cy - hs_in, cx, cy, inner, bg);
    draw_sharp_line(img, cx + hs_in, cy - hs_in, cx, cy, inner, bg);
    draw_sharp_line(img, cx, cy - 2.0, cx, cy + hs_in, inner, bg);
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

/// Rysuje kanciaste, geometryczne serce Printstream (złożone z ostrego wielokąta)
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

/// Rysuje narożniki kadrujące [ ] wokół danego prostokąta
pub fn draw_corner_brackets(img: &mut RgbImage, rect: Rect, arm_len: i32, thick: i32, color: Rgb<u8>) {
    let l = rect.left();
    let r = rect.right();
    let t = rect.top();
    let b = rect.bottom();

    for i in 0..thick {
        // Lewy górny
        draw_line_segment_mut(img, (l as f32, (t + i) as f32), ((l + arm_len) as f32, (t + i) as f32), color);
        draw_line_segment_mut(img, ((l + i) as f32, t as f32), ((l + i) as f32, (t + arm_len) as f32), color);
        // Prawy górny
        draw_line_segment_mut(img, ((r - arm_len) as f32, (t + i) as f32), (r as f32, (t + i) as f32), color);
        draw_line_segment_mut(img, ((r - i) as f32, t as f32), ((r - i) as f32, (t + arm_len) as f32), color);
        // Lewy dolny
        draw_line_segment_mut(img, (l as f32, (b - i) as f32), ((l + arm_len) as f32, (b - i) as f32), color);
        draw_line_segment_mut(img, ((l + i) as f32, (b - arm_len) as f32), ((l + i) as f32, b as f32), color);
        // Prawy dolny
        draw_line_segment_mut(img, ((r - arm_len) as f32, (b - i) as f32), (r as f32, (b - i) as f32), color);
        draw_line_segment_mut(img, ((r - i) as f32, (b - arm_len) as f32), ((r - i) as f32, b as f32), color);
    }
}

/// Rysuje szachownicę techniczną (jak na arkuszu referencyjnym)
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
/// Rysuje autentyczny kod kreskowy Code 128B zakodowany dokładnie z tekstu "PRINTSTREAM" (bez podpisu pod spodem)
pub fn draw_printstream_barcode(
    img: &mut RgbImage,
    x0: i32,
    y0: i32,
    width: i32,
    height: u32,
    color: Rgb<u8>,
) {
    // Dokładne szerokości modułów Code 128B dla: [START B] P R I N T S T R E A M [CHECKSUM 'L'] [STOP]
    const MODULES: &[u8] = &[
        2, 1, 1, 2, 1, 4, // Start B (104)
        1, 1, 1, 2, 2, 4, // P (48)
        1, 2, 1, 1, 2, 4, // R (50)
        1, 2, 2, 1, 2, 3, // I (41)
        1, 1, 2, 2, 2, 3, // N (46)
        1, 2, 2, 2, 1, 3, // T (52)
        1, 1, 2, 1, 2, 4, // S (51)
        1, 2, 2, 2, 1, 3, // T (52)
        1, 2, 1, 1, 2, 4, // R (50)
        1, 1, 2, 2, 1, 4, // E (37)
        1, 1, 1, 2, 2, 4, // A (33)
        1, 2, 1, 2, 2, 3, // M (45)
        1, 1, 2, 1, 1, 5, // Checksum = 44 ('L')
        2, 3, 3, 1, 1, 1, 2, // Stop
    ];

    let total_units: i32 = MODULES.iter().map(|&m| m as i32).sum(); // 156 jednostek
    let unit_w = (width as f32) / (total_units as f32);

    let mut cur_x = x0 as f32;
    for (idx, &m) in MODULES.iter().enumerate() {
        let bar_w = (m as f32) * unit_w;
        // Parzyste indeksy to paski (rysujemy), nieparzyste to przerwy (pomijamy)
        if idx % 2 == 0 {
            let px = cur_x.round() as i32;
            let pw = bar_w.round().max(1.0) as u32;
            draw_filled_rect_mut(img, Rect::at(px, y0).of_size(pw, height), color);
        }
        cur_x += bar_w;
    }
}