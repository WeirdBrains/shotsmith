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
    /// Color of `==accent==` spans (drawn with `color`'s alpha). `None`: `color`.
    pub accent: Option<Color>,
    /// The renderer replaces `color` (keeping its alpha) with white or near-black to match what is under
    /// the text.
    pub auto_color: bool,
}

/// Inline marks of a run of rich text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    /// `**strong**`: two weight steps heavier.
    pub strong: bool,
    /// `==accent==`: the accent color.
    pub accent: bool,
    /// `^^big^^`: [`BIG`] times the size.
    pub big: bool,
}

/// Size factor of `^^big^^` text.
pub const BIG: f32 = 1.35;

/// Picks one mark's flag.
type MarkFlag = fn(&mut Marks) -> &mut bool;

const MARKERS: [(&str, MarkFlag); 3] = [("**", |m| &mut m.strong), ("==", |m| &mut m.accent), ("^^", |m| &mut m.big)];

/// Splits text into runs with their marks. `**strong**`, `==accent==` and `^^big^^` may be combined and
/// span lines; a backslash makes the next `*`, `=`, `^` or `\` literal; a marker that is never closed is
/// literal text.
pub fn parse_markup(text: &str) -> Vec<(String, Marks)> {
    let mut runs: Vec<(String, Marks)> = Vec::new();
    let mut marks = Marks::default();
    let mut cur = String::new();
    let mut i = 0;
    let push = |runs: &mut Vec<(String, Marks)>, cur: &mut String, marks: Marks| {
        if !cur.is_empty() {
            runs.push((std::mem::take(cur), marks));
        }
    };
    while i < text.len() {
        let rest = &text[i..];
        if let Some(next) = rest.strip_prefix('\\').and_then(|r| r.chars().next()).filter(|c| matches!(c, '*' | '=' | '^' | '\\')) {
            cur.push(next);
            i += 1 + next.len_utf8();
            continue;
        }
        if let Some((m, flag)) = MARKERS.iter().find(|(m, _)| rest.starts_with(m)) {
            let on = *flag(&mut marks);
            if on || rest[m.len()..].contains(m) {
                push(&mut runs, &mut cur, marks);
                *flag(&mut marks) = !on;
                i += m.len();
                continue;
            }
        }
        let c = rest.chars().next().expect("not at the end");
        cur.push(c);
        i += c.len_utf8();
    }
    push(&mut runs, &mut cur, marks);
    runs
}

/// The text without its markup.
pub fn plain_text(text: &str) -> String {
    parse_markup(text).into_iter().map(|(t, _)| t).collect()
}

/// Shaped text ready to measure and draw.
pub struct TextLayout {
    buffer: Buffer,
    color: Color,
    /// See [`TextSpec::auto_color`].
    pub auto_color: bool,
    /// Width of the widest line in pixels.
    pub ink_width: f32,
    /// Total height in pixels (zero for empty text).
    pub height: f32,
    /// Number of lines after wrapping.
    pub lines: usize,
    /// Characters no loaded font has a glyph for, in order, without duplicates.
    pub missing: Vec<char>,
}

impl TextLayout {
    /// The color of text without an accent.
    pub fn color(&self) -> Color {
        self.color
    }

    /// Changes the color of text without an accent; nothing is shaped again.
    pub fn set_color(&mut self, c: Color) {
        self.color = c;
    }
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
        let runs = parse_markup(&spec.text);
        let strong = Weight((spec.weight + 200).min(900));
        let accent = spec.accent.map(|c| cosmic_text::Color::rgba(c.r, c.g, c.b, 255));
        let big = Metrics::new(size * BIG, spec.line_height.max(1.0) * BIG);
        let spans = runs.iter().map(|(t, m)| {
            let mut a = attrs.clone();
            if m.strong {
                a = a.weight(strong);
            }
            if let (true, Some(c)) = (m.accent, accent) {
                a = a.color(c);
            }
            if m.big {
                a = a.metrics(big);
            }
            (t.as_str(), a)
        });
        buffer.set_rich_text(spans, &attrs, Shaping::Advanced, Some(align));
        buffer.shape_until_scroll(&mut self.fs, false);
        let mut ink_width = 0f32;
        let mut height = 0f32;
        let mut lines = 0;
        let mut missing: Vec<char> = Vec::new();
        for run in buffer.layout_runs().filter(|_| !spec.text.is_empty()) {
            ink_width = ink_width.max(run.line_w);
            height = height.max(run.line_top + run.line_height);
            lines += 1;
            for g in run.glyphs.iter().filter(|g| g.glyph_id == 0) {
                for c in run.text.get(g.start..g.end).unwrap_or("").chars().filter(|c| !c.is_whitespace() && !c.is_control()) {
                    if !missing.contains(&c) {
                        missing.push(c);
                    }
                }
            }
        }
        // Runs are in visual order; report characters in reading order.
        missing.sort_by_key(|c| spec.text.find(*c));
        Ok(TextLayout { buffer, color: spec.color, auto_color: spec.auto_color, ink_width, height, lines, missing })
    }

    /// Draws a layout with its top-left at `(x, y)`. Accent spans keep their color; the rest use the
    /// layout's color (see [`TextLayout::set_color`]).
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
        TextSpec {
            text: text.into(),
            family: None,
            weight: 700,
            size,
            line_height: size * 1.2,
            align: TextAlign::Left,
            color: Color::WHITE,
            accent: None,
            auto_color: false,
        }
    }

    #[test]
    fn markup_splits_runs_and_unclosed_or_escaped_markers_are_text() {
        let m = |strong, accent, big| Marks { strong, accent, big };
        assert_eq!(
            parse_markup("Plan **every** ==day==\n^^**now**^^"),
            vec![
                ("Plan ".to_string(), m(false, false, false)),
                ("every".to_string(), m(true, false, false)),
                (" ".to_string(), m(false, false, false)),
                ("day".to_string(), m(false, true, false)),
                ("\n".to_string(), m(false, false, false)),
                ("now".to_string(), m(true, false, true)),
            ]
        );
        assert_eq!(parse_markup("2 ** 3 == 8"), vec![("2 ** 3 == 8".to_string(), Marks::default())]);
        assert_eq!(plain_text("a \\**b\\** c"), "a **b** c");
        assert_eq!(plain_text("x == y and ==z=="), "x  y and z==", "the first == pairs with the next one");
        assert_eq!(plain_text("caf\u{e9} ==\u{e9}t\u{e9}=="), "caf\u{e9} \u{e9}t\u{e9}");
    }

    #[test]
    fn strong_and_big_spans_are_wider_and_accent_spans_keep_their_color() {
        let mut e = TextEngine::new(vec![]);
        let mut s = spec("Hello", 60.0);
        s.weight = 400;
        let plain = e.layout(&s, 2000.0).unwrap();
        s.text = "**Hello**".into();
        let strong = e.layout(&s, 2000.0).unwrap();
        s.text = "^^Hello^^".into();
        let big = e.layout(&s, 2000.0).unwrap();
        assert!(strong.ink_width > plain.ink_width, "{} {}", strong.ink_width, plain.ink_width);
        assert!(big.ink_width > plain.ink_width * 1.3 && big.height > plain.height * 1.3);
        s.text = "HH ==HH==".into();
        s.accent = Some(Color::rgb(255, 0, 0));
        let mut l = e.layout(&s, 2000.0).unwrap();
        l.set_color(Color::rgb(0, 0, 255));
        let mut pm = Pixmap::new(400, 100).unwrap();
        pm.fill(tiny_skia::Color::BLACK);
        e.draw(&mut l, 0, 0, &mut pm);
        let w = pm.width() as usize;
        let xs = |f: fn(&tiny_skia::PremultipliedColorU8) -> bool| -> Vec<usize> {
            pm.pixels().iter().enumerate().filter(|(_, p)| f(p)).map(|(i, _)| i % w).collect()
        };
        let blue = xs(|p| p.blue() > 200);
        let red = xs(|p| p.red() > 200);
        assert!(blue.len() > 50 && red.len() > 50, "{} {}", blue.len(), red.len());
        assert!(blue.iter().max() < red.iter().min(), "plain text in the layout color, then the accent");
    }

    #[test]
    fn characters_without_a_glyph_are_reported() {
        let mut e = TextEngine::new(vec![]);
        assert!(e.layout(&spec("Grüße, Ωμέγα, Привет", 40.0), 2000.0).unwrap().missing.is_empty());
        let l = e.layout(&spec("Hi مرحبا مرحبا 日本", 40.0), 2000.0).unwrap();
        assert_eq!(l.missing, vec!['م', 'ر', 'ح', 'ب', 'ا', '日', '本'], "{:?}", l.missing);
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
