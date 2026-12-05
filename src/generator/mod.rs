pub mod effects;
pub mod motifs;
pub mod primitives;

use crate::windows_api;
use image::{Rgb, RgbImage};
use rand::{rngs::StdRng, Rng, SeedableRng};
use std::path::Path;

pub const W: u32 = 2560;
pub const H: u32 = 1440;

pub fn generate_wallpaper(output_path: &Path, ico_path: &Path) {
    let mut base_rng = rand::thread_rng();
    let seed: u64 = base_rng.gen_range(1..1000);
    let is_387 = seed == 387;
    let mut rng = StdRng::seed_from_u64(seed);

    let bg_color = if is_387 {
        Rgb::from([245u8, 245u8, 248u8])
    } else {
        Rgb::from([0u8, 0u8, 0u8])
    };
    let fg_color = if is_387 {
        Rgb::from([18u8, 18u8, 22u8])
    } else {
        Rgb::from([255u8, 255u8, 255u8])
    };

    let mut img = RgbImage::from_pixel(W, H, bg_color);

    let macro_size = 320i32;
    let macro_cols = (W as i32) / macro_size; // 8 kolumn (0..7)
    let macro_rows = ((H as i32) + macro_size - 1) / macro_size; // 5 wierszy
    let mut occupied = vec![vec![false; macro_cols as usize]; macro_rows as usize];

    for mr in 0..macro_rows {
        for mc in 0..macro_cols {
            if occupied[mr as usize][mc as usize] {
                continue;
            }

            let x0 = mc * macro_size;
            let y0 = mr * macro_size;
            let fits_full_macro = (y0 + macro_size) <= H as i32;

            // Strefa ochronna pod napis: prawy górny róg (wiersz 0, ostatnie 3 makro-kolumny = 960 px)
            let is_watermark_zone = mr == 0 && mc >= (macro_cols - 3);

            // Duży blok 320x320 losujemy tylko poza strefą napisu
            if !is_watermark_zone && fits_full_macro && rng.gen_bool(0.25) {
                occupied[mr as usize][mc as usize] = true;
                motifs::draw_motif(&mut img, &mut rng, x0, y0, macro_size, fg_color);
            } else {
                occupied[mr as usize][mc as usize] = true;
                let med_size = 160i32;
                let sub_rows = if fits_full_macro { 2 } else { 1 };

                for sr in 0..sub_rows {
                    for sc in 0..2 {
                        // Pomijamy górny rząd średnich kratek (y = 0..160) w strefie napisu (prawy górny róg)
                        if is_watermark_zone && sr == 0 {
                            continue;
                        }

                        let mx = x0 + sc * med_size;
                        let my = y0 + sr * med_size;

                        if rng.gen_bool(0.35) {
                            let small_size = 80i32;
                            for tr in 0..2 {
                                for tc in 0..2 {
                                    let sx = mx + tc * small_size;
                                    let sy = my + tr * small_size;
                                    motifs::draw_motif(&mut img, &mut rng, sx, sy, small_size, fg_color);
                                }
                            }
                        } else {
                            motifs::draw_motif(&mut img, &mut rng, mx, my, med_size, fg_color);
                        }
                    }
                }
            }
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
