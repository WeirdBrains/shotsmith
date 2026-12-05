//! Text shaping and drawing with cosmic-text. Only the bundled font and the project's fonts are ever loaded.

use cosmic_text::{Align, Attrs, Buffer, Family, FontSystem, Metrics, Shaping, SwashCache, Weight, fontdb};
use tiny_skia::Pixmap;

use crate::color::Color;
use crate::error::{Error, Result};
use crate::project::TextAlign;

/// The bundled font files (Inter, SIL Open Font License 1.1).
const BUNDLED: [&[u8]; 4] = [
    include_bytes!("../fonts/Inter-Regular.ttf"),
    include_bytes!("../fonts/Inter-SemiBold.ttf"),
    include_bytes!("../fonts/Inter-Bold.ttf"),
    include_bytes!("../fonts/Inter-ExtraBold.ttf"),
];

/// Family used when a text style names none.
pub const DEFAULT_FAMILY: &str = "Inter";

/// What to draw and how, in pixels.
#[derive(Clone, Debug)]
pub struct TextSpec {
    /// The text. Newlines start new lines.
    pub text: String,
    /// Font family, or `None` for the bundled Inter.
    pub family: Option<String>,
    /// Weight, 100 to 900.
    pub weight: u16,
    /// Font size in pixels.
    pub size: f32,
    /// Line height in pixels.
    pub line_height: f32,
    /// Alignment within `max_width`.
    pub align: TextAlign,
    /// Color; alpha is honored.
    pub color: Color,
}

/// Shaped text ready to measure and draw.
pub struct TextLayout {
    buffer: Buffer,
    color: Color,
    /// Width of the widest line in pixels.
    pub ink_width: f32,
    /// Total height in pixels (zero for empty text).
    pub height: f32,
    /// Number of lines after wrapping.
    pub lines: usize,
}

impl std::fmt::Debug for TextLayout {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextLayout").field("ink_width", &self.ink_width).field("height", &self.height).field("lines", &self.lines).finish()
    }
}

/// Font database plus glyph cache. Create one per render thread.
pub struct TextEngine {
    fs: FontSystem,
    cache: SwashCache,
}

impl TextEngine {
    /// An engine with the bundled font plus `extra_fonts` (raw TTF or OTF data).
    pub fn new(extra_fonts: Vec<Vec<u8>>) -> Self {
        let mut db = fontdb::Database::new();
        for data in BUNDLED.iter().map(|b| b.to_vec()).chain(extra_fonts) {
            db.load_font_data(data);
        }
        db.set_sans_serif_family(DEFAULT_FAMILY);
        db.set_serif_family(DEFAULT_FAMILY);
        db.set_monospace_family(DEFAULT_FAMILY);
        db.set_cursive_family(DEFAULT_FAMILY);
        db.set_fantasy_family(DEFAULT_FAMILY);
        // A fixed locale: output must not depend on the machine's environment.
        TextEngine { fs: FontSystem::new_with_locale_and_db("en-US".to_string(), db), cache: SwashCache::new() }
    }

    /// Family names that are loaded, sorted.
    pub fn families(&self) -> Vec<String> {
        let mut v: Vec<String> = self.fs.db().faces().flat_map(|f| f.families.iter().map(|(n, _)| n.clone())).collect();
        v.sort();
        v.dedup();
        v
    }

    fn check_family(&self, family: &str) -> Result<()> {
        if self.families().iter().any(|n| n.eq_ignore_ascii_case(family)) {
            Ok(())
        } else {
            Err(Error::Render(format!("font family {family:?} is not available; loaded families: {}", self.families().join(", "))))
        }
    }

    /// Shapes `spec` wrapped to `max_width` pixels.
    pub fn layout(&mut self, spec: &TextSpec, max_width: f32) -> Result<TextLayout> {
        let family = spec.family.as_deref().unwrap_or(DEFAULT_FAMILY);
        self.check_family(family)?;
        let size = spec.size.max(1.0);
        let metrics = Metrics::new(size, spec.line_height.max(1.0));
        let mut buffer = Buffer::new(&mut self.fs, metrics);
        buffer.set_size(Some(max_width.max(1.0)), None);
        let attrs = Attrs::new().family(Family::Name(family)).weight(Weight(spec.weight));
        let align = match spec.align {
            TextAlign::Left => Align::Left,
            TextAlign::Center => Align::Center,
            TextAlign::Right => Align::Right,
        };
        buffer.set_text(&spec.text, &attrs, Shaping::Advanced, Some(align));
        buffer.shape_until_scroll(&mut self.fs, false);
        let mut ink_width = 0f32;
        let mut height = 0f32;
        let mut lines = 0;
        for run in buffer.layout_runs().filter(|_| !spec.text.is_empty()) {
            ink_width = ink_width.max(run.line_w);
            height = height.max(run.line_top + run.line_height);
            lines += 1;
        }
        Ok(TextLayout { buffer, color: spec.color, ink_width, height, lines })
    }

    /// Draws a layout with its top-left at `(x, y)`.
    pub fn draw(&mut self, layout: &mut TextLayout, x: i32, y: i32, target: &mut Pixmap) {
        let base = layout.color;
        let color = cosmic_text::Color::rgba(base.r, base.g, base.b, 255);
        let (w, h) = (target.width() as i32, target.height() as i32);
        let data = target.pixels_mut();
        layout.buffer.draw(&mut self.fs, &mut self.cache, color, |gx, gy, gw, gh, c| {
            let coverage = u32::from(c.a());
            let alpha = div255(coverage * u32::from(base.a));
            if alpha == 0 {
                return;
            }
            let (px, py) = (x + gx, y + gy);
            for yy in py.max(0)..(py + gh as i32).min(h) {
                for xx in px.max(0)..(px + gw as i32).min(w) {
                    let px_ref = &mut data[(yy * w + xx) as usize];
                    let inv = 255 - alpha;
                    let r = div255(u32::from(c.r()) * alpha) + div255(u32::from(px_ref.red()) * inv);
                    let g = div255(u32::from(c.g()) * alpha) + div255(u32::from(px_ref.green()) * inv);
                    let b = div255(u32::from(c.b()) * alpha) + div255(u32::from(px_ref.blue()) * inv);
                    let a = alpha + div255(u32::from(px_ref.alpha()) * inv);
                    *px_ref = tiny_skia::PremultipliedColorU8::from_rgba(r.min(255) as u8, g.min(255) as u8, b.min(255) as u8, a.min(255) as u8)
                        .unwrap_or(*px_ref);
                }
            }
        });
    }
}

fn div255(x: u32) -> u32 {
    (x + 127) / 255
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec(text: &str, size: f32) -> TextSpec {
        TextSpec { text: text.into(), family: None, weight: 700, size, line_height: size * 1.2, align: TextAlign::Left, color: Color::WHITE }
    }

    #[test]
    fn bundled_font_is_loaded_and_only_it() {
        let e = TextEngine::new(vec![]);
        assert_eq!(e.families(), ["Inter"]);
    }

    #[test]
    fn long_text_wraps_and_short_text_does_not() {
        let mut e = TextEngine::new(vec![]);
        let short = e.layout(&spec("Hello", 60.0), 800.0).unwrap();
        assert_eq!(short.lines, 1);
        let long = e.layout(&spec("A much longer headline that cannot fit on one line", 60.0), 400.0).unwrap();
        assert!(long.lines >= 3, "{}", long.lines);
        assert!(long.ink_width <= 400.5);
        assert!(long.height > short.height * 2.0);
    }

    #[test]
    fn empty_text_has_no_height() {
        let mut e = TextEngine::new(vec![]);
        let l = e.layout(&spec("", 60.0), 400.0).unwrap();
        assert_eq!(l.height, 0.0);
    }

    #[test]
    fn unknown_family_is_an_error_naming_the_loaded_ones() {
        let mut e = TextEngine::new(vec![]);
        let mut s = spec("Hi", 40.0);
        s.family = Some("Comic Nope".into());
        let err = e.layout(&s, 300.0).unwrap_err().to_string();
        assert!(err.contains("Comic Nope") && err.contains("Inter"), "{err}");
    }

    #[test]
    fn draws_ink_where_the_text_is() {
        let mut e = TextEngine::new(vec![]);
        let mut l = e.layout(&spec("Hi", 80.0), 300.0).unwrap();
        let mut pm = Pixmap::new(300, 120).unwrap();
        pm.fill(tiny_skia::Color::BLACK);
        e.draw(&mut l, 10, 10, &mut pm);
        let lit = pm.pixels().iter().filter(|p| p.red() > 128).count();
        assert!(lit > 200, "{lit}");
        // Nothing outside the text box.
        assert_eq!(pm.pixel(299, 119).unwrap().red(), 0);
    }

    #[test]
    fn text_alpha_is_honored() {
        let mut e = TextEngine::new(vec![]);
        let mut s = spec("HHHH", 100.0);
        s.color = Color::rgba(255, 255, 255, 128);
        let mut l = e.layout(&s, 600.0).unwrap();
        let mut pm = Pixmap::new(600, 160).unwrap();
        pm.fill(tiny_skia::Color::BLACK);
        e.draw(&mut l, 0, 0, &mut pm);
        let max = pm.pixels().iter().map(|p| p.red()).max().unwrap();
        assert!((120..=135).contains(&max), "{max}");
    }
}
