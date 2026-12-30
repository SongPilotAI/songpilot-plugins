//! Embedded fontdue rasterizer with glyph bitmap caching.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use fontdue::{Font, FontSettings};
use tiny_skia::{Color, Pixmap};

const SANS_REG_BYTES: &[u8] = include_bytes!("../assets/fonts/LiberationSans-Regular.ttf");
const SANS_BOLD_BYTES: &[u8] = include_bytes!("../assets/fonts/LiberationSans-Bold.ttf");
const MONO_REG_BYTES: &[u8] = include_bytes!("../assets/fonts/LiberationMono-Regular.ttf");
const MONO_BOLD_BYTES: &[u8] = include_bytes!("../assets/fonts/LiberationMono-Bold.ttf");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FontFace {
    SansRegular,
    SansBold,
    MonoRegular,
    MonoBold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct CacheKey {
    face: FontFace,
    ch: char,
    px_tenths: u32,
}

struct CachedGlyph {
    width: usize,
    height: usize,
    xmin: i32,
    ymin: i32,
    advance: f32,
    bitmap: Vec<u8>,
}

struct FontAtlas {
    sans_reg: Font,
    sans_bold: Font,
    mono_reg: Font,
    mono_bold: Font,
    cache: Mutex<HashMap<CacheKey, CachedGlyph>>,
}

impl FontAtlas {
    fn font(&self, face: FontFace) -> &Font {
        match face {
            FontFace::SansRegular => &self.sans_reg,
            FontFace::SansBold => &self.sans_bold,
            FontFace::MonoRegular => &self.mono_reg,
            FontFace::MonoBold => &self.mono_bold,
        }
    }
}

fn atlas() -> &'static FontAtlas {
    static ATLAS: OnceLock<FontAtlas> = OnceLock::new();
    ATLAS.get_or_init(|| FontAtlas {
        sans_reg: Font::from_bytes(SANS_REG_BYTES, FontSettings::default())
            .expect("embedded LiberationSans-Regular.ttf"),
        sans_bold: Font::from_bytes(SANS_BOLD_BYTES, FontSettings::default())
            .expect("embedded LiberationSans-Bold.ttf"),
        mono_reg: Font::from_bytes(MONO_REG_BYTES, FontSettings::default())
            .expect("embedded LiberationMono-Regular.ttf"),
        mono_bold: Font::from_bytes(MONO_BOLD_BYTES, FontSettings::default())
            .expect("embedded LiberationMono-Bold.ttf"),
        cache: Mutex::new(HashMap::with_capacity(512)),
    })
}

fn get_glyph(face: FontFace, ch: char, px: f32) -> (usize, usize, i32, i32, f32, Vec<u8>) {
    let a = atlas();
    let key = CacheKey {
        face,
        ch,
        px_tenths: (px * 10.0).round() as u32,
    };
    if let Ok(map) = a.cache.lock() {
        if let Some(g) = map.get(&key) {
            return (g.width, g.height, g.xmin, g.ymin, g.advance, g.bitmap.clone());
        }
    }
    let (metrics, bitmap) = a.font(face).rasterize(ch, px);
    let entry = CachedGlyph {
        width: metrics.width,
        height: metrics.height,
        xmin: metrics.xmin,
        ymin: metrics.ymin,
        advance: metrics.advance_width,
        bitmap: bitmap.clone(),
    };
    if let Ok(mut map) = a.cache.lock() {
        if map.len() < 4096 {
            map.insert(key, entry);
        }
    }
    (
        metrics.width,
        metrics.height,
        metrics.xmin,
        metrics.ymin,
        metrics.advance_width,
        bitmap,
    )
}

pub fn measure_text(face: FontFace, px_size: f32, tracking: f32, text: &str) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let font = atlas().font(face);
    let mut w = 0.0_f32;
    let chars: Vec<char> = text.chars().collect();
    for (i, &ch) in chars.iter().enumerate() {
        let m = font.metrics(ch, px_size);
        w += m.advance_width;
        if i + 1 < chars.len() {
            w += tracking;
        }
    }
    w
}

/// Draws anti-aliased text vertically centered on `cy` (cap-height optical center).
#[allow(clippy::too_many_arguments)]
pub fn draw_text(
    pixmap: &mut Pixmap,
    face: FontFace,
    px_size: f32,
    x: f32,
    cy: f32,
    align: TextAlign,
    color: Color,
    tracking: f32,
    text: &str,
) {
    if text.is_empty() || px_size <= 0.5 {
        return;
    }
    let total_w = measure_text(face, px_size, tracking, text);
    let mut cursor_x = match align {
        TextAlign::Left => x,
        TextAlign::Center => x - total_w * 0.5,
        TextAlign::Right => x - total_w,
    };

    // Exact optical cap-height center from 'H' metrics so pills/LEDs align within sub-pixel precision.
    let cap_metrics = atlas().font(face).metrics('H', px_size);
    let cap_h = (cap_metrics.height as f32).max(px_size * 0.68);
    let baseline_y = cy + cap_metrics.ymin as f32 + cap_h * 0.5;

    let pw = pixmap.width() as i32;
    let ph = pixmap.height() as i32;
    let data = pixmap.pixels_mut();

    let sr = color.red();
    let sg = color.green();
    let sb = color.blue();
    let sa = color.alpha();

    let chars: Vec<char> = text.chars().collect();
    for (idx, &ch) in chars.iter().enumerate() {
        let (gw, gh, xmin, ymin, adv, bitmap) = get_glyph(face, ch, px_size);
        let gx0 = cursor_x.round() as i32 + xmin;
        let gy0 = baseline_y.round() as i32 - gh as i32 - ymin;

        for row in 0..gh {
            let py = gy0 + row as i32;
            if py < 0 || py >= ph {
                continue;
            }
            for col in 0..gw {
                let px = gx0 + col as i32;
                if px < 0 || px >= pw {
                    continue;
                }
                let cov = bitmap[row * gw + col] as f32 / 255.0;
                let a = cov * sa;
                if a <= 0.002 {
                    continue;
                }
                let dst = &mut data[(py * pw + px) as usize];
                let dr = dst.red() as f32 / 255.0;
                let dg = dst.green() as f32 / 255.0;
                let db = dst.blue() as f32 / 255.0;
                let inv = 1.0 - a;
                let nr = ((sr * a + dr * inv).clamp(0.0, 1.0) * 255.0).round() as u8;
                let ng = ((sg * a + dg * inv).clamp(0.0, 1.0) * 255.0).round() as u8;
                let nb = ((sb * a + db * inv).clamp(0.0, 1.0) * 255.0).round() as u8;
                if let Some(c) = tiny_skia::PremultipliedColorU8::from_rgba(nr, ng, nb, 255) {
                    *dst = c;
                }
            }
        }
        cursor_x += adv;
        if idx + 1 < chars.len() {
            cursor_x += tracking;
        }
    }
}
