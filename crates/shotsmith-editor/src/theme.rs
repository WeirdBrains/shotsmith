//! The editor's look: the Temper palette from `BRAND.md` as egui visuals (dark by default, light on
//! request) and the brand images (title bar mark, welcome screen lockup).

use egui::{Color32, CornerRadius, Stroke, TextureHandle, TextureOptions, Theme, ThemePreference, Visuals};

/// The brand palette (`BRAND.md`).
pub mod palette {
    use egui::Color32;

    /// Primary: buttons, links, selection, focus.
    pub const TEMPER_BLUE: Color32 = Color32::from_rgb(0x4c, 0x82, 0xf7);
    /// Accent: one highlight, the active item.
    pub const STRAW: Color32 = Color32::from_rgb(0xf2, 0xcf, 0x6b);
    /// Mark colour, warnings.
    pub const BRONZE: Color32 = Color32::from_rgb(0xd9, 0x86, 0x4a);
    /// Mark colour.
    pub const PEACOCK: Color32 = Color32::from_rgb(0x9a, 0x63, 0xe0);
    /// Dark background.
    pub const QUENCH: Color32 = Color32::from_rgb(0x10, 0x12, 0x17);
    /// Dark surfaces.
    pub const MILL_SCALE: Color32 = Color32::from_rgb(0x1b, 0x1e, 0x26);
    /// Text on dark.
    pub const POLISH: Color32 = Color32::from_rgb(0xe8, 0xec, 0xf3);
    /// Light background.
    pub const BRIGHT_STEEL: Color32 = Color32::from_rgb(0xee, 0xf1, 0xf6);
    /// Text on light.
    pub const BLUED_INK: Color32 = Color32::from_rgb(0x14, 0x18, 0x22);
    /// Temper Blue darkened for contrast on light backgrounds.
    pub const TEMPER_BLUE_ON_LIGHT: Color32 = Color32::from_rgb(0x24, 0x57, 0xc9);
    /// Straw darkened for contrast on light backgrounds.
    pub const STRAW_ON_LIGHT: Color32 = Color32::from_rgb(0xa8, 0x7a, 0x12);
}

use palette::*;

struct Tokens {
    background: Color32,
    surface: Color32,
    raised: Color32,
    hovered: Color32,
    pressed: Color32,
    border: Color32,
    text: Color32,
    text_soft: Color32,
    primary: Color32,
    selection: Color32,
    warning: Color32,
    error: Color32,
}

const DARK: Tokens = Tokens {
    background: QUENCH,
    surface: MILL_SCALE,
    raised: Color32::from_rgb(0x24, 0x28, 0x33),
    hovered: Color32::from_rgb(0x2e, 0x34, 0x42),
    pressed: Color32::from_rgb(0x33, 0x3f, 0x5c),
    border: Color32::from_rgb(0x2a, 0x2f, 0x3a),
    text: POLISH,
    text_soft: Color32::from_rgb(0xc3, 0xc9, 0xd4),
    primary: TEMPER_BLUE,
    selection: Color32::from_rgb(0x2a, 0x4a, 0x8f),
    warning: BRONZE,
    error: Color32::from_rgb(0xff, 0x5c, 0x70),
};

const LIGHT: Tokens = Tokens {
    background: BRIGHT_STEEL,
    surface: Color32::WHITE,
    raised: Color32::from_rgb(0xe3, 0xe8, 0xf0),
    hovered: Color32::from_rgb(0xd6, 0xdd, 0xe8),
    pressed: Color32::from_rgb(0xc4, 0xd2, 0xf0),
    border: Color32::from_rgb(0xc9, 0xd0, 0xdc),
    text: BLUED_INK,
    text_soft: Color32::from_rgb(0x2e, 0x35, 0x44),
    primary: TEMPER_BLUE_ON_LIGHT,
    selection: Color32::from_rgb(0xc9, 0xd8, 0xfb),
    warning: Color32::from_rgb(0xb0, 0x60, 0x1f),
    error: Color32::from_rgb(0xc8, 0x28, 0x3c),
};

fn visuals(base: Visuals, t: &Tokens) -> Visuals {
    let mut v = base;
    let r = CornerRadius::same(6);
    v.panel_fill = t.surface;
    v.window_fill = t.surface;
    v.window_stroke = Stroke::new(1.0, t.border);
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(8);
    v.extreme_bg_color = t.background;
    v.faint_bg_color = t.raised;
    v.hyperlink_color = t.primary;
    v.warn_fg_color = t.warning;
    v.error_fg_color = t.error;
    v.selection.bg_fill = t.selection;
    v.selection.stroke = Stroke::new(1.0, t.text);
    v.text_cursor.stroke = Stroke::new(2.0, t.primary);
    v.slider_trailing_fill = true;
    let w = &mut v.widgets;
    w.noninteractive.bg_fill = t.surface;
    w.noninteractive.weak_bg_fill = t.surface;
    w.noninteractive.bg_stroke = Stroke::new(1.0, t.border);
    w.noninteractive.fg_stroke = Stroke::new(1.0, t.text);
    w.noninteractive.corner_radius = r;
    w.inactive.bg_fill = t.raised;
    w.inactive.weak_bg_fill = t.raised;
    w.inactive.bg_stroke = Stroke::NONE;
    w.inactive.fg_stroke = Stroke::new(1.0, t.text_soft);
    w.inactive.corner_radius = r;
    w.hovered.bg_fill = t.hovered;
    w.hovered.weak_bg_fill = t.hovered;
    w.hovered.bg_stroke = Stroke::new(1.0, t.primary.gamma_multiply(0.7));
    w.hovered.fg_stroke = Stroke::new(1.5, t.text);
    w.hovered.corner_radius = r;
    w.active.bg_fill = t.pressed;
    w.active.weak_bg_fill = t.pressed;
    w.active.bg_stroke = Stroke::new(1.0, t.primary);
    w.active.fg_stroke = Stroke::new(2.0, t.text);
    w.active.corner_radius = r;
    w.open.bg_fill = t.raised;
    w.open.weak_bg_fill = t.raised;
    w.open.bg_stroke = Stroke::new(1.0, t.border);
    w.open.fg_stroke = Stroke::new(1.0, t.text);
    w.open.corner_radius = r;
    v
}

/// The dark theme (the default): Quench and Mill Scale surfaces, Polish text, Temper Blue primary.
pub fn dark() -> Visuals {
    visuals(Visuals::dark(), &DARK)
}

/// The light theme: Bright Steel and white surfaces, Blued Ink text.
pub fn light() -> Visuals {
    visuals(Visuals::light(), &LIGHT)
}

/// Installs both themes and selects `preference`.
pub fn install(ctx: &egui::Context, preference: ThemePreference) {
    ctx.set_visuals_of(Theme::Dark, dark());
    ctx.set_visuals_of(Theme::Light, light());
    ctx.set_theme(preference);
}

/// The accent colour for the current theme (Straw, darkened on light backgrounds).
pub fn accent(v: &Visuals) -> Color32 {
    if v.dark_mode { STRAW } else { STRAW_ON_LIGHT }
}

/// The primary colour for the current theme.
pub fn primary(v: &Visuals) -> Color32 {
    if v.dark_mode { TEMPER_BLUE } else { TEMPER_BLUE_ON_LIGHT }
}

/// The stored name of a theme preference.
pub fn preference_name(p: ThemePreference) -> &'static str {
    match p {
        ThemePreference::Dark => "dark",
        ThemePreference::Light => "light",
        ThemePreference::System => "system",
    }
}

/// Parses a stored theme preference; anything unknown is dark.
pub fn parse_preference(s: &str) -> ThemePreference {
    match s {
        "light" => ThemePreference::Light,
        "system" => ThemePreference::System,
        _ => ThemePreference::Dark,
    }
}

/// The brand images, decoded once.
pub struct BrandImages {
    /// The two-card mark for the title bar.
    pub mark: TextureHandle,
    /// The lockup (mark and wordmark) for dark backgrounds.
    pub lockup_dark: TextureHandle,
    /// The lockup for light backgrounds.
    pub lockup_light: TextureHandle,
}

impl BrandImages {
    /// Decodes the images bundled with the editor (drawn by `brand/tool/build.py`).
    pub fn load(ctx: &egui::Context) -> BrandImages {
        let tex = |name: &str, bytes: &[u8]| {
            let img = image::load_from_memory(bytes).map(|i| i.to_rgba8()).unwrap_or_else(|_| image::RgbaImage::new(1, 1));
            let size = [img.width() as usize, img.height() as usize];
            ctx.load_texture(name, egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw()), TextureOptions::LINEAR)
        };
        BrandImages {
            mark: tex("brand-mark", include_bytes!("../assets/shotsmith-mark-72.png")),
            lockup_dark: tex("brand-lockup-dark", include_bytes!("../assets/shotsmith-lockup-720.png")),
            lockup_light: tex("brand-lockup-light", include_bytes!("../assets/shotsmith-lockup-light-720.png")),
        }
    }

    /// The lockup for the current theme.
    pub fn lockup(&self, v: &Visuals) -> &TextureHandle {
        if v.dark_mode { &self.lockup_dark } else { &self.lockup_light }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_themes_use_the_brand_palette() {
        let d = dark();
        assert!(d.dark_mode);
        assert_eq!(d.panel_fill, MILL_SCALE);
        assert_eq!(d.extreme_bg_color, QUENCH);
        assert_eq!(d.text_color(), POLISH);
        assert_eq!(d.hyperlink_color, TEMPER_BLUE);
        let l = light();
        assert!(!l.dark_mode);
        assert_eq!(l.extreme_bg_color, BRIGHT_STEEL);
        assert_eq!(l.text_color(), BLUED_INK);
        assert_eq!(accent(&d), STRAW);
        assert_eq!(accent(&l), STRAW_ON_LIGHT);
    }

    #[test]
    fn theme_preferences_round_trip_and_default_to_dark() {
        for p in [ThemePreference::Dark, ThemePreference::Light, ThemePreference::System] {
            assert_eq!(parse_preference(preference_name(p)), p);
        }
        assert_eq!(parse_preference("purple"), ThemePreference::Dark);
    }

    #[test]
    fn the_brand_images_decode() {
        let ctx = egui::Context::default();
        let b = BrandImages::load(&ctx);
        assert_eq!(b.mark.resolution(), [72, 72]);
        assert_eq!(b.lockup_dark.resolution()[0], 720);
        assert_eq!(b.lockup_light.resolution(), b.lockup_dark.resolution());
    }
}
