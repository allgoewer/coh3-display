//! The 13-pixel line of text, for names and map titles. Each character comes from the first
//! font that has it:
//!
//! 1. Latin-1 from the bold 7×13 mono font, which has always drawn it.
//! 2. The rest of Latin (`ł`, `ő`, `ș`, ...) and Cyrillic from the 7×13 fonts of U8g2. They
//!    are not bold; drawn twice a pixel apart to make them so, letters like `м` fill up.
//! 3. Everything in GB2312 from WenQuanYi 12: Chinese, but also Greek, Japanese kana and
//!    full-width forms.
//! 4. The kanji GB2312 lacks from the 12-pixel Japanese font of U8g2, and Hangul from Gulim 12.
//!
//! Anything else is drawn as `?`, as before.

use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::mono_font::iso_8859_1::FONT_7X13_BOLD;
use embedded_graphics::pixelcolor::BinaryColor;
use embedded_graphics::prelude::*;
use embedded_graphics::text::{Baseline, Text};
use u8g2_fonts::FontRenderer;
use u8g2_fonts::fonts::{
    u8g2_font_7x13_t_cyrillic, u8g2_font_7x13_te, u8g2_font_b12_t_japanese3, u8g2_font_gulim12_t_korean2,
    u8g2_font_wqy12_t_gb2312,
};
use u8g2_fonts::types::{FontColor, VerticalPosition};

/// Height of the line in pixels.
pub const HEIGHT: u32 = 13;
/// Width of a character of the mono font.
const MONO_WIDTH: i32 = 7;
/// Row of the baseline, counted from the top of the line. Every font sits on it.
const BASELINE: i32 = 10;

/// The U8g2 fonts, in the order they are asked for a character.
static FALLBACKS: [FontRenderer; 5] = [
    FontRenderer::new::<u8g2_font_7x13_te>(),
    FontRenderer::new::<u8g2_font_7x13_t_cyrillic>(),
    FontRenderer::new::<u8g2_font_wqy12_t_gb2312>(),
    FontRenderer::new::<u8g2_font_b12_t_japanese3>(),
    FontRenderer::new::<u8g2_font_gulim12_t_korean2>(),
];

/// Where a character is drawn from.
enum Source {
    Mono(char),
    Fallback { font: &'static FontRenderer, advance: i32 },
}

impl Source {
    fn of(c: char) -> Self {
        if (c as u32) <= 0xFF {
            return Source::Mono(c);
        }
        FALLBACKS
            .iter()
            .find_map(|font| {
                let dimensions = font.get_rendered_dimensions(c, Point::zero(), VerticalPosition::Baseline).ok()?;
                Some(Source::Fallback { font, advance: dimensions.advance.x })
            })
            .unwrap_or(Source::Mono('?'))
    }

    fn advance(&self) -> i32 {
        match self {
            Source::Mono(_) => MONO_WIDTH,
            Source::Fallback { advance, .. } => *advance,
        }
    }
}

/// How wide `content` is drawn, in pixels.
pub fn width(content: &str) -> i32 {
    content.chars().map(|c| Source::of(c).advance()).sum()
}

/// Draws `content` with the top of the line at `at`.
pub fn draw<D: DrawTarget<Color = BinaryColor>>(target: &mut D, content: &str, at: Point) {
    let style = MonoTextStyle::new(&FONT_7X13_BOLD, BinaryColor::On);
    let right = target.bounding_box().bottom_right().map_or(i32::MIN, |corner| corner.x);
    let mut x = at.x;
    for c in content.chars() {
        // Nothing right of the target is seen; scrolled text can be much wider than it.
        if x > right {
            break;
        }
        let source = Source::of(c);
        match &source {
            Source::Mono(c) => {
                let mut buffer = [0; 4];
                let glyph = c.encode_utf8(&mut buffer);
                let _ = Text::with_baseline(glyph, Point::new(x, at.y), style, Baseline::Top).draw(target);
            }
            Source::Fallback { font, .. } => {
                let baseline = Point::new(x, at.y + BASELINE);
                let color = FontColor::Transparent(BinaryColor::On);
                let _ = font.render(c, baseline, VerticalPosition::Baseline, color, target);
            }
        }
        x += source.advance();
    }
}
