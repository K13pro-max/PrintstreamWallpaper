use super::W;
use ab_glyph::{FontRef, PxScale};
use image::{Rgb, RgbImage};
use imageproc::drawing::{draw_text_mut, text_size};
use rand::{rngs::StdRng, Rng};
use rayon::prelude::*;
use std::fs;

pub fn apply_pearlescent_sheen(img: &mut RgbImage, rng: &mut StdRng) {
    let phase = rng.gen_range(0.0..(2.0 * std::f32::consts::PI));
    let raw_pixels = img.as_mut();
    raw_pixels
        .par_chunks_mut((W * 3) as usize)
        .enumerate()
        .for_each(|(y, row)| {
            let fy = y as f32 * 0.0025;
            for (x, pixel) in row.chunks_exact_mut(3).enumerate() {
                if pixel[0] > 200 && pixel[1] > 200 && pixel[2] > 200 {
                    let fx = x as f32 * 0.002;
                    let wave = (fx + fy + phase).sin();
                    if wave > 0.0 {
                        // Wyraźniejszy perłowy turkus / mięta
                        pixel[0] = (255.0 - wave * 58.0) as u8;
                        pixel[1] = (255.0 - wave * 12.0) as u8;
                        pixel[2] = 255;
                    } else {
                        // Wyraźniejszy perłowy róż / lawenda
                        let w = -wave;
                        pixel[0] = 255;
                        pixel[1] = (255.0 - w * 54.0) as u8;
                        pixel[2] = (255.0 - w * 14.0) as u8;
                    }
                }
            }
        });
}

pub fn draw_watermark(img: &mut RgbImage, seed: u64, is_387: bool) {
    if let Ok(font_data) = fs::read("C:\\Windows\\Fonts\\arial.ttf") {
        if let Ok(font) = FontRef::try_from_slice(&font_data) {
            let tekst = if is_387 {
                format!("PRINTSTREAM // pattern index: {} [WHITEOUT]", seed)
            } else {
                format!("PRINTSTREAM // pattern index: {}", seed)
            };
            let scale = PxScale::from(22.0);
            let (tw, _th) = text_size(scale, &font, &tekst);

            let pos_x = (W - 24).saturating_sub(tw) as i32;
            let pos_y = 24;

            let text_color = if is_387 {
                Rgb::from([20u8, 20u8, 24u8])
            } else {
                Rgb::from([210u8, 210u8, 220u8])
            };
            draw_text_mut(img, text_color, pos_x, pos_y, scale, &font, &tekst);
        }
    }
}
