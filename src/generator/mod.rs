pub mod effects;
pub mod motifs;
pub mod primitives;

use crate::windows_api;
use ab_glyph::{FontRef, PxScale};
use image::{Rgb, RgbImage};
use imageproc::{
    drawing::{draw_filled_rect_mut, draw_text_mut},
    rect::Rect,
};
use primitives::{
    draw_checkerboard, draw_corner_brackets, draw_heart, draw_heavy_o, draw_heavy_x,
    draw_hollow_x, draw_hollow_y, draw_sharp_line,
};
use rand::{rngs::StdRng, Rng, SeedableRng};
use std::{fs, path::Path};

pub const W: u32 = 2560;
pub const H: u32 = 1440;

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

/// Rysuje zwarty, wieloelementowy "arkusz modułowy" Printstream (wzorowany na grafikach referencyjnych)
fn draw_sticker_cluster(
    img: &mut RgbImage,
    rng: &mut StdRng,
    x0: i32,
    y0: i32,
    fg: Rgb<u8>,
    bg: Rgb<u8>,
    variant: u32,
) {
    let outer = Rect::at(x0, y0).of_size(640, 460);
    // Ramka narożnikowa wokół całego modułu
    draw_corner_brackets(img, outer, 22, 4, fg);

    let font_opt = fs::read("C:\\Windows\\Fonts\\arialbd.ttf").ok();


    if variant == 0 {
        // Lewa sekcja: siatka 2x2 dużych znaków (pełne X, obrysowe X, pełne X, obrysowe Y)
        draw_heavy_x(img, x0 as f32 + 125.0, y0 as f32 + 115.0, 72.0, 32, fg);
        draw_hollow_x(img, x0 as f32 + 285.0, y0 as f32 + 115.0, 72.0, 32.0, fg, bg);
        draw_heavy_x(img, x0 as f32 + 125.0, y0 as f32 + 275.0, 72.0, 32, fg);
        draw_hollow_y(img, x0 as f32 + 285.0, y0 as f32 + 275.0, 72.0, 32.0, fg, bg);

        // Prawa kolumna detali: kanciaste serce w celowniku, szachownica, napis kodowy
        let heart_box = Rect::at(x0 + 410, y0 + 35).of_size(180, 130);
        draw_corner_brackets(img, heart_box, 16, 3, fg);
        draw_heart(img, x0 as f32 + 500.0, y0 as f32 + 95.0, 2.2, fg);

        // Szachownica
        draw_checkerboard(img, x0 + 410, y0 + 185, 9, 2, 20, fg);

        // Napis techniczny w nawiasach
        let text_box = Rect::at(x0 + 410, y0 + 240).of_size(180, 56);
        draw_corner_brackets(img, text_box, 10, 2, fg);
        if let Some(ref fdata) = font_opt {
            if let Ok(font) = FontRef::try_from_slice(fdata) {
                let labels = ["_precise_flick;", "_MANTRA;", "PRNT_STRM;", "SYS // 01"];
                let lbl = labels[rng.gen_range(0..labels.len())];
                draw_text_mut(img, fg, x0 + 422, y0 + 258, PxScale::from(18.0), &font, lbl);
            }
        }

        // Dolna sekcja prawa: O + przekreślone O + paski
        draw_heavy_o(img, x0 + 435, y0 + 345, 20, 7, fg);
        draw_heavy_o(img, x0 + 495, y0 + 345, 20, 7, fg);
        draw_sharp_line(img, x0 as f32 + 475.0, y0 as f32 + 365.0, x0 as f32 + 515.0, y0 as f32 + 325.0, 6.0, fg);

        for s in 0..5 {
            let sx = x0 as f32 + 535.0 + s as f32 * 14.0;
            draw_sharp_line(img, sx - 8.0, y0 as f32 + 365.0, sx + 8.0, y0 as f32 + 325.0, 4.0, fg);
        }

        // Dolny lewy podpis: HANDLE_WITH_CARE;
        if let Some(ref fdata) = font_opt {
            if let Ok(font) = FontRef::try_from_slice(fdata) {
                draw_text_mut(img, fg, x0 + 55, y0 + 382, PxScale::from(18.0), &font, "HANDLE_");
                draw_text_mut(img, fg, x0 + 55, y0 + 404, PxScale::from(18.0), &font, "WITH_CARE;");
            }
        }
        // Ukośne pasy na samym dole
        for s in 0..6 {
            let sx = x0 as f32 + 250.0 + s as f32 * 22.0;
            draw_sharp_line(img, sx - 10.0, y0 as f32 + 425.0, sx + 14.0, y0 as f32 + 385.0, 6.0, fg);
        }
    } else {
        // Wariant 1: Biały (perłowy) panel negatywowy na całą szerokość modułu + detale pod spodem
        let panel = Rect::at(x0 + 30, y0 + 35).of_size(580, 170);
        draw_filled_rect_mut(img, panel, fg);

        let cy = y0 as f32 + 120.0;
        draw_heavy_x(img, x0 as f32 + 115.0, cy, 46.0, 20, bg);
        draw_heavy_x(img, x0 as f32 + 225.0, cy, 46.0, 20, bg);
        draw_hollow_y(img, x0 as f32 + 335.0, cy, 46.0, 20.0, bg, fg);
        draw_heart(img, x0 as f32 + 445.0, cy - 6.0, 2.2, bg);
        draw_heavy_x(img, x0 as f32 + 540.0, cy, 46.0, 20, bg);

        // Pod panelem: kod kreskowy + szachownica + opis
        let mut bx = x0 + 35;
        while bx < x0 + 310 {
            let thick = rng.gen_range(4..12);
            let gap = rng.gen_range(5..12);
            draw_filled_rect_mut(img, Rect::at(bx, y0 + 235).of_size(thick as u32, 95), fg);
            bx += thick + gap;
        }

        draw_checkerboard(img, x0 + 340, y0 + 235, 13, 3, 20, fg);

        if let Some(ref fdata) = font_opt {
            if let Ok(font) = FontRef::try_from_slice(fdata) {
                draw_text_mut(
                    img,
                    fg,
                    x0 + 35,
                    y0 + 365,
                    PxScale::from(22.0),
                    &font,
                    "PRINTSTREAM // TECH_SPEC_V2",
                );
                draw_text_mut(
                    img,
                    fg,
                    x0 + 35,
                    y0 + 398,
                    PxScale::from(18.0),
                    &font,
                    "_WHITE_BLACK_PEARL_FINISH;",
                );
            }
        }
    }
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

    // 0. Strefa ochronna pod napis w prawym górnym rogu
    placed.push(Rect::at(W as i32 - 720, 0).of_size(720, 120));

    // 1. Subtelna ukośna linia konstrukcyjna przecinająca ekran w tle
    let angle_dir = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
    let start_y = if angle_dir > 0.0 { 1180.0 } else { 260.0 };
    let end_y = if angle_dir > 0.0 { 260.0 } else { 1180.0 };
    draw_sharp_line(&mut img, 0.0, start_y, W as f32, end_y, 5.0, fg);
    draw_sharp_line(&mut img, 0.0, start_y + 32.0, W as f32, end_y + 32.0, 2.0, fg);

    // 2. Rozmieszczamy 3 duże, zwarte "arkusze modułowe" (640x460) bez żadnych kolizji
    for variant in 0..3 {
        for _attempt in 0..80 {
            let px = rng.gen_range(80..(W as i32 - 720));
            let py = rng.gen_range(90..(H as i32 - 540));
            let cand = Rect::at(px, py).of_size(640, 460);

            if !collides(&placed, cand, 50) {
                placed.push(cand);
                // Czyścimy wnętrze modułu, żeby ukośna linia z tła nie przecinała napisów w środku
                draw_filled_rect_mut(&mut img, cand, bg);
                draw_sticker_cluster(&mut img, &mut rng, px, py, fg, bg, variant % 2);
                break;
            }
        }
    }

    // 3. Uzupełniamy wolne przestrzenie mniejszymi, ostrymi blokami satelitarnymi (bez kolizji!)
    for _ in 0..140 {
        let size = 150;
        let px = rng.gen_range(60..(W as i32 - size - 60));
        let py = rng.gen_range(60..(H as i32 - size - 60));
        let cand = Rect::at(px, py).of_size(size as u32, size as u32);

        if !collides(&placed, cand, 30) {
            placed.push(cand);
            draw_filled_rect_mut(&mut img, cand, bg);
            let mut sub_rng = StdRng::seed_from_u64(rng.gen());
            motifs::draw_motif(&mut img, &mut sub_rng, px, py, size, fg);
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
