//! Branded 1200×630 social and Open Graph cards.
//!
//! Every post can render one of these from its title, even when the author
//! never uploads a photo. An optional background image (from the AI hook)
//! is cropped to the same frame and given a left-side scrim so the type stays sharp.

use std::sync::OnceLock;

use ab_glyph::{Font, FontArc, Glyph, GlyphId, Point, PxScale, ScaleFont};
use image::{DynamicImage, Rgba, RgbaImage};

pub const COVER_WIDTH: u32 = 1200;
pub const COVER_HEIGHT: u32 = 630;

const FONT_BOLD: &[u8] = include_bytes!("../assets/fonts/DejaVuSans-Bold.ttf");
const FONT_REGULAR: &[u8] = include_bytes!("../assets/fonts/DejaVuSans.ttf");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoverTheme {
    Ink,
    Ocean,
    Ember,
    Forest,
    Dusk,
}

impl CoverTheme {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "ink" => Some(Self::Ink),
            "ocean" => Some(Self::Ocean),
            "ember" => Some(Self::Ember),
            "forest" => Some(Self::Forest),
            "dusk" => Some(Self::Dusk),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ink => "ink",
            Self::Ocean => "ocean",
            Self::Ember => "ember",
            Self::Forest => "forest",
            Self::Dusk => "dusk",
        }
    }

    fn palette(self) -> Palette {
        match self {
            Self::Ink => Palette {
                top: [28, 25, 22],
                bottom: [48, 42, 36],
                ink: [246, 241, 231],
                muted: [201, 191, 178],
                accent: [232, 168, 124],
            },
            Self::Ocean => Palette {
                top: [14, 42, 54],
                bottom: [22, 78, 96],
                ink: [243, 247, 248],
                muted: [197, 213, 218],
                accent: [127, 209, 199],
            },
            Self::Ember => Palette {
                top: [58, 29, 20],
                bottom: [112, 52, 32],
                ink: [255, 246, 239],
                muted: [240, 210, 196],
                accent: [255, 197, 138],
            },
            Self::Forest => Palette {
                top: [19, 38, 28],
                bottom: [30, 74, 52],
                ink: [243, 247, 242],
                muted: [201, 215, 204],
                accent: [214, 226, 122],
            },
            Self::Dusk => Palette {
                top: [36, 24, 51],
                bottom: [68, 42, 92],
                ink: [247, 243, 251],
                muted: [221, 212, 234],
                accent: [240, 163, 194],
            },
        }
    }
}

struct Palette {
    top: [u8; 3],
    bottom: [u8; 3],
    ink: [u8; 3],
    muted: [u8; 3],
    accent: [u8; 3],
}

pub struct CoverOptions {
    pub title: String,
    pub subtitle: Option<String>,
    pub tag: Option<String>,
    pub theme: CoverTheme,
    pub brand: String,
    pub background: Option<DynamicImage>,
}

pub fn render_cover_png(options: &CoverOptions) -> Result<Vec<u8>, String> {
    let image = render_cover(options)?;
    let mut bytes = std::io::Cursor::new(Vec::new());
    DynamicImage::ImageRgba8(image)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .map_err(|err| err.to_string())?;
    Ok(bytes.into_inner())
}

pub fn render_cover(options: &CoverOptions) -> Result<RgbaImage, String> {
    let palette = options.theme.palette();
    let photographic = options.background.is_some();
    let mut canvas = match &options.background {
        Some(background) => {
            let fitted = background.resize_to_fill(
                COVER_WIDTH,
                COVER_HEIGHT,
                image::imageops::FilterType::Lanczos3,
            );
            let mut rgba = fitted.to_rgba8();
            apply_scrim(&mut rgba);
            rgba
        }
        None => gradient_canvas(&palette),
    };

    let ink = if photographic {
        rgba([255, 250, 244])
    } else {
        rgba(palette.ink)
    };
    let muted = if photographic {
        rgba([232, 226, 216])
    } else {
        rgba(palette.muted)
    };
    let accent = rgba(palette.accent);

    fill_rect(&mut canvas, accent, 0, 0, COVER_WIDTH as i32, 8);
    fill_rect(
        &mut canvas,
        accent,
        0,
        COVER_HEIGHT as i32 - 8,
        COVER_WIDTH as i32,
        8,
    );

    let bold = bold_font();
    let regular = regular_font();
    let brand = options
        .brand
        .trim()
        .chars()
        .take(22)
        .collect::<String>()
        .to_uppercase();
    let brand = if brand.is_empty() {
        "FOLIO".to_string()
    } else {
        brand
    };
    draw_text_top(&mut canvas, accent, 76.0, 72.0, 20.0, bold, &brand);

    let title = {
        let trimmed = options.title.trim();
        if trimmed.is_empty() {
            "Untitled".to_string()
        } else {
            trimmed.chars().take(140).collect()
        }
    };

    let (title_scale, title_lines) = fit_title(bold, &title, 1000.0);
    let mut cursor = 148.0;
    let title_step = line_height(bold, title_scale);
    for line in &title_lines {
        draw_text_top(&mut canvas, ink, 76.0, cursor, title_scale, bold, line);
        cursor += title_step;
    }

    let tag_top = COVER_HEIGHT as f32 - 92.0;
    if let Some(subtitle) = options
        .subtitle
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        let subtitle: String = subtitle.chars().take(160).collect();
        let lines = wrap_text(regular, 28.0, &subtitle, 980.0);
        let lines: Vec<_> = lines.into_iter().take(2).collect();
        let block = lines.len() as f32 * line_height(regular, 28.0);
        if cursor + 12.0 + block < tag_top - 28.0 {
            cursor += 14.0;
            for line in &lines {
                draw_text_top(&mut canvas, muted, 76.0, cursor, 28.0, regular, line);
                cursor += line_height(regular, 28.0);
            }
        }
    }

    fill_rect(&mut canvas, accent, 76, (tag_top - 22.0) as i32, 64, 4);

    let tag = options
        .tag
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("Notes");
    let tag: String = tag.chars().take(28).collect::<String>().to_uppercase();
    draw_text_top(&mut canvas, accent, 76.0, tag_top, 20.0, bold, &tag);

    Ok(canvas)
}

fn fit_title(font: &FontArc, title: &str, max_width: f32) -> (f32, Vec<String>) {
    for scale in [64.0, 54.0, 46.0, 38.0] {
        let lines = wrap_text(font, scale, title, max_width);
        if lines.len() <= 4 {
            return (scale, clamp_lines(lines, 4));
        }
    }
    let lines = wrap_text(font, 38.0, title, max_width);
    (38.0, clamp_lines(lines, 4))
}

fn clamp_lines(mut lines: Vec<String>, max: usize) -> Vec<String> {
    if lines.len() <= max {
        return lines;
    }
    lines.truncate(max);
    if let Some(last) = lines.last_mut() {
        let trimmed = last.trim_end().trim_end_matches('.').to_string();
        *last = format!("{trimmed}…");
    }
    lines
}

fn gradient_canvas(palette: &Palette) -> RgbaImage {
    let mut image = RgbaImage::new(COVER_WIDTH, COVER_HEIGHT);
    for y in 0..COVER_HEIGHT {
        for x in 0..COVER_WIDTH {
            image.put_pixel(x, y, gradient_pixel(palette, x, y));
        }
    }
    image
}

fn gradient_pixel(palette: &Palette, x: u32, y: u32) -> Rgba<u8> {
    let ty = y as f32 / (COVER_HEIGHT - 1) as f32;
    let tx = x as f32 / (COVER_WIDTH - 1) as f32;
    let mix = (ty * 0.86 + tx * 0.14).clamp(0.0, 1.0);
    rgba([
        lerp(palette.top[0], palette.bottom[0], mix),
        lerp(palette.top[1], palette.bottom[1], mix),
        lerp(palette.top[2], palette.bottom[2], mix),
    ])
}

fn apply_scrim(image: &mut RgbaImage) {
    let width = image.width();
    let height = image.height();
    for y in 0..height {
        for x in 0..width {
            let t = x as f32 / (width - 1) as f32;
            let shade = ((1.0 - t).powf(1.2) * 0.8 + 0.12).clamp(0.0, 0.9);
            let pixel = image.get_pixel(x, y);
            let toward = [12, 10, 8];
            image.put_pixel(
                x,
                y,
                Rgba([
                    lerp(pixel[0], toward[0], shade),
                    lerp(pixel[1], toward[1], shade),
                    lerp(pixel[2], toward[2], shade),
                    255,
                ]),
            );
        }
    }
}

fn bold_font() -> &'static FontArc {
    static FONT: OnceLock<FontArc> = OnceLock::new();
    FONT.get_or_init(|| FontArc::try_from_slice(FONT_BOLD).expect("embedded DejaVu Sans Bold"))
}

fn regular_font() -> &'static FontArc {
    static FONT: OnceLock<FontArc> = OnceLock::new();
    FONT.get_or_init(|| FontArc::try_from_slice(FONT_REGULAR).expect("embedded DejaVu Sans"))
}

fn wrap_text(font: &FontArc, scale: f32, text: &str, max_width: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let trial = if current.is_empty() {
            word.to_string()
        } else {
            format!("{current} {word}")
        };
        if text_width(font, scale, &trial) > max_width && !current.is_empty() {
            lines.push(std::mem::take(&mut current));
            current = word.to_string();
        } else {
            current = trial;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

fn text_width(font: &FontArc, scale: f32, text: &str) -> f32 {
    let scaled = font.as_scaled(PxScale::from(scale));
    let mut width = 0.0;
    let mut previous: Option<GlyphId> = None;
    for ch in text.chars() {
        let id = scaled.glyph_id(ch);
        if let Some(prev) = previous {
            width += scaled.kern(prev, id);
        }
        width += scaled.h_advance(id);
        previous = Some(id);
    }
    width
}

fn line_height(font: &FontArc, scale: f32) -> f32 {
    let scaled = font.as_scaled(PxScale::from(scale));
    (scaled.ascent() - scaled.descent() + scaled.line_gap()).max(scale * 1.15)
}

fn draw_text_top(
    image: &mut RgbaImage,
    color: Rgba<u8>,
    x: f32,
    top: f32,
    scale: f32,
    font: &FontArc,
    text: &str,
) {
    let px = PxScale::from(scale);
    let scaled = font.as_scaled(px);
    draw_text_baseline(image, color, x, top + scaled.ascent(), px, font, text);
}

fn draw_text_baseline(
    image: &mut RgbaImage,
    color: Rgba<u8>,
    x: f32,
    baseline: f32,
    scale: PxScale,
    font: &FontArc,
    text: &str,
) {
    let scaled = font.as_scaled(scale);
    let mut pen_x = x;
    let mut previous: Option<GlyphId> = None;
    for ch in text.chars() {
        let id = scaled.glyph_id(ch);
        if let Some(prev) = previous {
            pen_x += scaled.kern(prev, id);
        }
        let glyph = Glyph {
            id,
            scale,
            position: Point {
                x: pen_x,
                y: baseline,
            },
        };
        if let Some(outlined) = scaled.outline_glyph(glyph) {
            let bounds = outlined.px_bounds();
            outlined.draw(|gx, gy, coverage| {
                if coverage < 0.04 {
                    return;
                }
                let px = (bounds.min.x + gx as f32).round() as i32;
                let py = (bounds.min.y + gy as f32).round() as i32;
                if px < 0 || py < 0 || px >= COVER_WIDTH as i32 || py >= COVER_HEIGHT as i32 {
                    return;
                }
                let current = *image.get_pixel(px as u32, py as u32);
                image.put_pixel(px as u32, py as u32, blend(current, color, coverage));
            });
        }
        pen_x += scaled.h_advance(id);
        previous = Some(id);
    }
}

fn fill_rect(image: &mut RgbaImage, color: Rgba<u8>, x: i32, y: i32, w: i32, h: i32) {
    for yy in y..(y + h) {
        for xx in x..(x + w) {
            if xx < 0 || yy < 0 || xx >= COVER_WIDTH as i32 || yy >= COVER_HEIGHT as i32 {
                continue;
            }
            image.put_pixel(xx as u32, yy as u32, color);
        }
    }
}

fn blend(dst: Rgba<u8>, src: Rgba<u8>, coverage: f32) -> Rgba<u8> {
    let coverage = coverage.clamp(0.0, 1.0);
    let inverse = 1.0 - coverage;
    Rgba([
        (src[0] as f32 * coverage + dst[0] as f32 * inverse).round() as u8,
        (src[1] as f32 * coverage + dst[1] as f32 * inverse).round() as u8,
        (src[2] as f32 * coverage + dst[2] as f32 * inverse).round() as u8,
        255,
    ])
}

fn rgba(rgb: [u8; 3]) -> Rgba<u8> {
    Rgba([rgb[0], rgb[1], rgb[2], 255])
}

fn lerp(from: u8, to: u8, t: f32) -> u8 {
    (from as f32 + (to as f32 - from as f32) * t).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage};

    fn sample(title: &str, theme: CoverTheme, background: Option<DynamicImage>) -> RgbaImage {
        render_cover(&CoverOptions {
            title: title.into(),
            subtitle: Some("A field note for people who ship.".into()),
            tag: Some("Rust".into()),
            theme,
            brand: "Folio".into(),
            background,
        })
        .unwrap()
    }

    #[test]
    fn cover_is_a_1200_by_630_png_with_visible_type() {
        let png = render_cover_png(&CoverOptions {
            title: "Shipping a Rust API".into(),
            subtitle: Some("No extra database required.".into()),
            tag: Some("Notes".into()),
            theme: CoverTheme::Ink,
            brand: "Folio".into(),
            background: None,
        })
        .unwrap();
        assert_eq!(&png[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        let image = image::load_from_memory(&png).unwrap().to_rgba8();
        assert_eq!(image.width(), 1200);
        assert_eq!(image.height(), 630);

        let palette = CoverTheme::Ink.palette();
        let mut text_pixels = 0;
        for y in 150..430 {
            for x in 76..900 {
                let pixel = image.get_pixel(x, y);
                let base = gradient_pixel(&palette, x, y);
                if pixel[0].abs_diff(base[0]) > 18
                    || pixel[1].abs_diff(base[1]) > 18
                    || pixel[2].abs_diff(base[2]) > 18
                {
                    text_pixels += 1;
                }
            }
        }
        assert!(
            text_pixels > 200,
            "expected drawn title pixels, found {text_pixels}"
        );
    }

    #[test]
    fn different_titles_change_the_card() {
        let left = sample("Alpha", CoverTheme::Ocean, None);
        let right = sample("Beta and a much longer headline", CoverTheme::Ocean, None);
        assert_ne!(left.as_raw(), right.as_raw());
        assert_ne!(
            sample("Same", CoverTheme::Ink, None).get_pixel(10, 10),
            sample("Same", CoverTheme::Ember, None).get_pixel(10, 10)
        );
    }

    #[test]
    fn photo_background_is_darkened_on_the_left_for_type() {
        let photo = DynamicImage::ImageRgb8(RgbImage::from_pixel(80, 40, Rgb([210, 40, 40])));
        let image = sample("Readable title", CoverTheme::Forest, Some(photo));
        let left = image.get_pixel(30, 300);
        let right = image.get_pixel(1160, 300);
        assert!(
            left[0] < right[0],
            "scrim should darken the left edge: {left:?} vs {right:?}"
        );
        assert_eq!((image.width(), image.height()), (1200, 630));
    }
}
