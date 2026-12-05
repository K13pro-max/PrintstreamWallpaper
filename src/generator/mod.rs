pub mod effects;
pub mod motifs;
pub mod primitives;

use crate::windows_api;
use image::{Rgb, RgbImage};
use imageproc::{drawing::draw_filled_rect_mut, rect::Rect};
use primitives::{draw_heart, draw_heavy_o, draw_heavy_x, draw_thick_line};
use rand::{rngs::StdRng, Rng, SeedableRng};
use std::path::Path;

pub const W: u32 = 2560;
pub const H: u32 = 1440;

/// Sprawdza, czy prostokąt `candidate` (z marginesem `pad`) koliduje z jakimkolwiek istniejącym elementem
fn collides(placed: &[Rect], candidate: Rect, pad: i32) -> bool {
    let c_left = candidate.left() - pad;
    let c_right = candidate.right() + pad;
    let c_top = candidate.top() - pad;
    let c_bottom = candidate.bottom() + pad;

    for r in placed {
        if c_left < r.right() && c_right > r.left() && c_top < r.bottom() && c_bottom > r.top() {
            return true;
        }
    }
    false
}

pub fn generate_wallpaper(output_path: &Path, ico_path: &Path) {
    let mut base_rng = rand::thread_rng();
    let seed: u64 = base_rng.gen_range(1..1000);
    let is_387 = seed == 387;
    let mut rng = StdRng::seed_from_u64(seed);

    let bg = if is_387 { Rgb::from([245, 245, 248]) } else { Rgb::from([0, 0, 0]) };
    let fg = if is_387 { Rgb::from([18, 18, 22]) } else { Rgb::from([255, 255, 255]) };

    let mut img = RgbImage::from_pixel(W, H, bg);
    let mut placed: Vec<Rect> = Vec::new();

    // 0. Rezerwujemy strefę ochronną pod napis w prawym górnym rogu
    placed.push(Rect::at(W as i32 - 680, 0).of_size(680, 110));

    // 1. Dwie ukośne linie konstrukcyjne w tle (reszta elementów będzie rysowana NA nich bez nachodzenia na siebie)
    let angle_dir = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
    let start_y = if angle_dir > 0.0 { 1180.0 } else { 260.0 };
    let end_y = if angle_dir > 0.0 { 260.0 } else { 1180.0 };

    draw_thick_line(&mut img, 0.0, start_y, W as f32, end_y, 6, fg);
    draw_thick_line(&mut img, 0.0, start_y + 38.0, W as f32, end_y + 38.0, 2, fg);

    // 2. Duże kotwice "XX" w przeciwnych rogach (rezerwujemy ich obszar, żeby nic w nie nie weszło!)
    let hero1_rect = Rect::at(140, 160).of_size(360, 180);
    placed.push(hero1_rect);
    draw_heavy_x(&mut img, 235.0, 250.0, 62.0, 25, fg);
    draw_heavy_x(&mut img, 405.0, 250.0, 62.0, 25, fg);

    let hero2_x = W as i32 - 540;
    let hero2_y = H as i32 - 320;
    let hero2_rect = Rect::at(hero2_x, hero2_y).of_size(450, 180);
    placed.push(hero2_rect);
    draw_heavy_x(&mut img, hero2_x as f32 + 95.0, hero2_y as f32 + 90.0, 62.0, 25, fg);
    draw_heavy_x(&mut img, hero2_x as f32 + 265.0, hero2_y as f32 + 90.0, 62.0, 25, fg);
    draw_heart(&mut img, hero2_x as f32 + 390.0, hero2_y as f32 + 65.0, 2.0, fg);

    // 3. Białe (perłowe) panele w negatywie (4 panele w różnych częściach ekranu, bez kolizji)
    for panel_type in 0..4 {
        let (pw, ph) = match panel_type {
            0 => (460u32, 130u32),
            1 => (540u32, 150u32),
            2 => (420u32, 120u32),
            _ => (380u32, 110u32),
        };

        for _attempt in 0..50 {
            let px = rng.gen_range(100..(W as i32 - pw as i32 - 100));
            let py = rng.gen_range(100..(H as i32 - ph as i32 - 100));
            let cand = Rect::at(px, py).of_size(pw, ph);

            if !collides(&placed, cand, 45) {
                placed.push(cand);
                draw_filled_rect_mut(&mut img, cand, fg);
                let cy = py as f32 + ph as f32 * 0.5;

                match panel_type {
                    0 => {
                        draw_heavy_x(&mut img, px as f32 + 75.0, cy, 34.0, 15, bg);
                        draw_heavy_x(&mut img, px as f32 + 165.0, cy, 34.0, 15, bg);
                        for s in 0..5 {
                            let sx = px as f32 + 255.0 + s as f32 * 34.0;
                            draw_thick_line(&mut img, sx - 14.0, cy + 40.0, sx + 18.0, cy - 40.0, 11, bg);
                        }
                    }
                    1 => {
                        draw_heavy_o(&mut img, px + 85, cy as i32, 38, 15, bg);
                        draw_heavy_x(&mut img, px as f32 + 190.0, cy, 38.0, 16, bg);
                        draw_heart(&mut img, px as f32 + 295.0, cy - 10.0, 1.8, bg);
                        for a in 0..3 {
                            let ax = px as f32 + 375.0 + a as f32 * 42.0;
                            draw_thick_line(&mut img, ax - 14.0, cy - 28.0, ax + 12.0, cy, 9, bg);
                            draw_thick_line(&mut img, ax + 12.0, cy, ax - 14.0, cy + 28.0, 9, bg);
                        }
                    }
                    2 => {
                        let mut bx = px + 28;
                        while bx < px + pw as i32 - 28 {
                            let thick = rng.gen_range(4..14);
                            let gap = rng.gen_range(6..16);
                            if bx + thick <= px + pw as i32 - 24 {
                                draw_filled_rect_mut(
                                    &mut img,
                                    Rect::at(bx, py + 20).of_size(thick as u32, ph - 40),
                                    bg,
                                );
                            }
                            bx += thick + gap;
                        }
                    }
                    _ => {
                        draw_heavy_x(&mut img, px as f32 + 70.0, cy, 28.0, 13, bg);
                        draw_heavy_o(&mut img, px + 155, cy as i32, 28, 12, bg);
                        draw_heavy_x(&mut img, px as f32 + 240.0, cy, 28.0, 13, bg);
                        draw_heavy_x(&mut img, px as f32 + 320.0, cy, 28.0, 13, bg);
                    }
                }
                break;
            }
        }
    }

    // 4. Zaludniamy resztę ekranu (szukamy wolnych miejsc na średnie 160x160 oraz duże 240x240 klastry)
    for _ in 0..180 {
        let size = if rng.gen_bool(0.35) { 220 } else { 150 };
        let px = rng.gen_range(60..(W as i32 - size - 60));
        let py = rng.gen_range(60..(H as i32 - size - 60));
        let cand = Rect::at(px, py).of_size(size as u32, size as u32);

        if !collides(&placed, cand, 24) {
            placed.push(cand);
            // Wymuszamy rysowanie (bez losowego pomijania wewnątrz draw_motif, bo miejsce jest już sprawdzone)
            draw_non_empty_motif(&mut img, &mut rng, px, py, size, fg);
        }
    }

    effects::apply_pearlescent_sheen(&mut img, &mut rng);
    effects::draw_watermark(&mut img, seed, is_387);

    if img.save(output_path).is_ok() {
        windows_api::set_wallpaper(output_path);
        if is_387 {
            windows_api::show_whiteout_toast(ico_path);
        }
    }
}

/// Wywołuje draw_motif aż wylosuje symbol (ponieważ miejsce na ekranie jest już zweryfikowane pod kątem braku kolizji)
fn draw_non_empty_motif(
    img: &mut RgbImage,
    rng: &mut StdRng,
    x0: i32,
    y0: i32,
    size: i32,
    fg: Rgb<u8>,
) {
    // Tworzymy lokalny generator, który nie odrzuci pustej kratki
    let s = size as f32;
    let cx = x0 as f32 + s * 0.5;
    let cy = y0 as f32 + s * 0.5;
    let k = s / 160.0;

    // Losujemy spośród najciekawszych detali Printstream (pomijając rzadkie puste trafienia)
    let mut sub_rng = StdRng::seed_from_u64(rng.gen());
    // Ustawiamy wysoki rozmiar w wywołaniu lub rysujemy bezpośrednio:
    for _ in 0..10 {
        let before = img.get_pixel(cx as u32, cy as u32).0;
        motifs::draw_motif(img, &mut sub_rng, x0, y0, size, fg);
        // Sprawdzamy, czy coś zostało narysowane w obrębie kafelka
        let mut drew_anything = false;
        'check: for dy in (10..size - 10).step_by(12) {
            for dx in (10..size - 10).step_by(12) {
                if img.get_pixel((x0 + dx) as u32, (y0 + dy) as u32).0 != before {
                    drew_anything = true;
                    break 'check;
                }
            }
        }
        if drew_anything {
            return;
        }
    }
    // Awaryjnie rysujemy klasyczne XX
    draw_heavy_x(img, cx - 30.0 * k, cy, 22.0 * k, (10.0 * k) as i32, fg);
    draw_heavy_x(img, cx + 30.0 * k, cy, 22.0 * k, (10.0 * k) as i32, fg);
}
