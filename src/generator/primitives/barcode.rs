use image::{Rgb, RgbImage};
use imageproc::{drawing::draw_filled_rect_mut, rect::Rect};
use rand::{rngs::StdRng, Rng};

pub enum BarcodeWord {
    Printstream,
    Cargo,
    FadeToBlack,
    Wallpaper,
}

impl BarcodeWord {
    pub fn random(rng: &mut StdRng) -> Self {
        match rng.gen_range(0..4) {
            0 => Self::Printstream,
            1 => Self::Cargo,
            2 => Self::FadeToBlack,
            _ => Self::Wallpaper,
        }
    }

    fn modules(&self) -> &'static [u8] {
        match self {
            // "PRINTSTREAM" (Code 128B)
            Self::Printstream => &[
                2, 1, 1, 2, 1, 4, // Start B
                1, 3, 1, 2, 2, 2, // P
                1, 2, 1, 1, 2, 4, // R
                1, 2, 2, 1, 2, 3, // I
                1, 1, 2, 2, 2, 3, // N
                1, 2, 2, 2, 1, 3, // T
                1, 1, 2, 1, 2, 4, // S
                1, 2, 2, 2, 1, 3, // T
                1, 2, 1, 1, 2, 4, // R
                1, 1, 2, 2, 1, 4, // E
                1, 1, 1, 2, 2, 4, // A
                1, 2, 1, 2, 2, 3, // M
                1, 3, 2, 1, 1, 3, // Checksum
                2, 3, 3, 1, 1, 1, 2, // Stop
            ],
            // "CARGO" (Code 128B)
            Self::Cargo => &[
                2, 1, 1, 2, 1, 4, // Start B
                1, 2, 1, 1, 2, 4, // C
                1, 1, 1, 2, 2, 4, // A
                1, 2, 1, 1, 2, 4, // R
                1, 2, 2, 1, 1, 4, // G
                1, 1, 2, 3, 2, 2, // O
                1, 1, 2, 2, 1, 4, // Checksum
                2, 3, 3, 1, 1, 1, 2, // Stop
            ],
            // "FADE TO BLACK" (Code 128B)
            Self::FadeToBlack => &[
                2, 1, 1, 2, 1, 4, // Start B
                1, 1, 2, 4, 1, 2, // F
                1, 1, 1, 2, 2, 4, // A
                1, 2, 1, 4, 2, 1, // D
                1, 1, 2, 2, 1, 4, // E
                2, 1, 2, 2, 2, 2, // [Space]
                1, 2, 2, 2, 1, 3, // T
                1, 1, 2, 3, 2, 2, // O
                2, 1, 2, 2, 2, 2, // [Space]
                1, 1, 1, 4, 2, 2, // B
                1, 3, 2, 1, 1, 3, // L
                1, 1, 1, 2, 2, 4, // A
                1, 2, 1, 1, 2, 4, // C
                1, 2, 2, 3, 2, 1, // K
                1, 2, 1, 2, 2, 3, // Checksum
                2, 3, 3, 1, 1, 1, 2, // Stop
            ],
            // "WALLPAPER" (Code 128B)
            Self::Wallpaper => &[
                2, 1, 1, 2, 1, 4, // Start B
                1, 2, 3, 1, 2, 2, // W
                1, 1, 1, 2, 2, 4, // A
                1, 3, 2, 1, 1, 3, // L
                1, 3, 2, 1, 1, 3, // L
                1, 3, 1, 2, 2, 2, // P
                1, 1, 1, 2, 2, 4, // A
                1, 3, 1, 2, 2, 2, // P
                1, 1, 2, 2, 1, 4, // E
                1, 2, 1, 1, 2, 4, // R
                1, 1, 2, 1, 2, 4, // Checksum
                2, 3, 3, 1, 1, 1, 2, // Stop
            ],
        }
    }
}

/// Rysuje losowy kod kreskowy (PRINTSTREAM / CARGO / FADE TO BLACK / WALLPAPER) bez podpisu na dole
pub fn draw_random_barcode(
    img: &mut RgbImage,
    rng: &mut StdRng,
    x0: i32,
    y0: i32,
    width: i32,
    height: u32,
    color: Rgb<u8>,
) {
    let word = BarcodeWord::random(rng);
    let modules = word.modules();

    let total_units: i32 = modules.iter().map(|&m| m as i32).sum();
    let unit_w = (width as f32) / (total_units as f32);

    let mut cur_x = x0 as f32;
    for (idx, &m) in modules.iter().enumerate() {
        let bar_w = (m as f32) * unit_w;
        if idx % 2 == 0 {
            let px = cur_x.round() as i32;
            let pw = bar_w.round().max(1.0) as u32;
            draw_filled_rect_mut(img, Rect::at(px, y0).of_size(pw, height), color);
        }
        cur_x += bar_w;
    }
}
