//! Layout: turns a project, a screen, a size and a locale into a [`Scene`], pure geometry plus shaped text.
//! The editor hit-tests and draws handles on the same scene the renderer draws.

use std::sync::Arc;

use image::RgbaImage;

use crate::assets::Assets;
use crate::color::Color;
use crate::error::{Error, Result};
use crate::frame::{self, FramePlacement};
use crate::project::{
    Arrangement, Background, BadgeKind, Bleed, FrameKind, ImageFit, LayoutKind, MIN_FIT_SCALE, Project, Screen, Scrim, ScrimKind, ShotStyle, Stop,
    TextAlign, TextPosition, TextStyle,
};
use crate::raster::{Rect, Span};
use crate::sizes::SizeSpec;
use crate::text::{TextEngine, TextLayout, TextSpec};

/// Which piece of text a placement is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextRole {
    /// The headline.
    Headline,
    /// The subtitle.
    Subtitle,
}

impl TextRole {
    /// `headline` or `subtitle`.
    pub fn name(self) -> &'static str {
        match self {
            TextRole::Headline => "headline",
            TextRole::Subtitle => "subtitle",
        }
    }
}

/// The canvas background with its image loaded.
#[derive(Clone, Debug)]
pub enum SceneBackground {
    /// One color.
    Solid(Color),
    /// A linear gradient.
    Linear {
        /// Angle in degrees.
        angle: f32,
        /// Stops.
        stops: Vec<Stop>,
    },
    /// A radial gradient.
    Radial {
        /// Center as fractions of the canvas width and height.
        center: (f32, f32),
        /// Reach of the last stop as a fraction of the canvas diagonal.
        radius: f32,
        /// Stops.
        stops: Vec<Stop>,
    },
    /// An image.
    Image {
        /// Decoded image.
        image: Arc<RgbaImage>,
        /// Fit mode.
        fit: ImageFit,
        /// Black overlay strength.
        dim: f32,
        /// Letterbox color for `contain`.
        color: Color,
    },
}

/// A shadow in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowPx {
    /// Horizontal offset.
    pub dx: f32,
    /// Vertical offset.
    pub dy: f32,
    /// Gaussian sigma.
    pub sigma: f32,
    /// Color and strength.
    pub color: Color,
}

/// Where the screenshot goes.
#[derive(Clone, Debug)]
pub struct ShotPlacement {
    /// The whole device (the screenshot, or its frame when there is one) before rotation, in canvas
    /// pixels (whole pixels). Hit-testing and handles use this rectangle.
    pub rect: Rect,
    /// Where the screenshot itself is drawn, before rotation (whole pixels). Equal to `rect` without a frame.
    pub screen: Rect,
    /// Tilt in degrees about the center of `rect`.
    pub rotation: f32,
    /// Corner radius of the screenshot in pixels.
    pub radius: f32,
    /// Drop shadow.
    pub shadow: ShadowPx,
    /// The screenshot.
    pub image: Arc<RgbaImage>,
    /// The device frame, if any.
    pub frame: Option<FramePlacement>,
}

/// Where a piece of text goes.
pub struct TextPlacement {
    /// Which text this is.
    pub role: TextRole,
    /// The text box: its width is the wrap width and the alignment frame.
    pub rect: Rect,
    /// The part of `rect` the widest line covers (by the alignment).
    pub ink: Rect,
    /// The shaped text.
    pub layout: TextLayout,
}

/// A badge, in pixels.
pub struct BadgePlacement {
    /// The badge's box.
    pub rect: Rect,
    /// Corner radius.
    pub radius: f32,
    /// Fill color.
    pub color: Color,
    /// Where the text is drawn (its top left).
    pub text_at: (f32, f32),
    /// The shaped text.
    pub layout: TextLayout,
    /// Callouts: the line from the badge to the spot it points at, its width and the dot radius.
    pub pointer: Option<Pointer>,
}

/// A callout's line: from the badge center to the spot, the line width and the dot radius, in pixels.
pub type Pointer = ((f32, f32), (f32, f32), f32, f32);

/// A scrim behind the text, in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrimPlacement {
    /// The area covered.
    pub rect: Rect,
    /// Corner radius (box scrims).
    pub radius: f32,
    /// Color at full strength.
    pub color: Color,
    /// Fade scrims: the gradient runs from full strength at the first point to clear at the second.
    pub fade: Option<((f32, f32), (f32, f32))>,
}

/// Everything needed to draw one image.
pub struct Scene {
    /// Canvas width in pixels.
    pub width: u32,
    /// Canvas height in pixels.
    pub height: u32,
    /// Pixels per design unit in this scene (side layouts include `side_scale`).
    pub unit: f32,
    /// Background.
    pub background: SceneBackground,
    /// The screenshot, if any.
    pub shot: Option<ShotPlacement>,
    /// The screen's group screenshots, drawn before (behind) the main one.
    pub others: Vec<ShotPlacement>,
    /// Text, headline first.
    pub texts: Vec<TextPlacement>,
    /// In a panorama, the slice of the wide canvas this image shows (the background spans the whole width).
    pub span: Option<Span>,
    /// In a panorama, the other members' screenshots and text that reach into this image, already moved
    /// into its coordinates. Not part of the outline: they belong to other screens.
    pub neighbors: Vec<ShotPlacement>,
    /// See `neighbors`.
    pub neighbor_texts: Vec<TextPlacement>,
    /// The scrim behind this screen's text.
    pub scrim: Option<ScrimPlacement>,
    /// Badges and callouts, drawn last.
    pub badges: Vec<BadgePlacement>,
    /// Problems found while laying out and drawing (low contrast, text that does not fit), worded
    /// without the size so they can be grouped across sizes.
    pub notes: Vec<String>,
}

/// The geometry of a scene without the images and shaped text: cheap to copy and to send between threads.
/// The editor hit-tests and draws handles on it.
#[derive(Clone, Debug, PartialEq)]
pub struct Outline {
    /// Canvas width in pixels.
    pub width: u32,
    /// Canvas height in pixels.
    pub height: u32,
    /// Pixels per design unit.
    pub unit: f32,
    /// The screenshot rectangle (before rotation) and its tilt in degrees.
    pub shot: Option<(Rect, f32)>,
    /// The group screenshots' rectangles and tilts. They move with the main screenshot.
    pub others: Vec<(Rect, f32)>,
    /// Text boxes, headline first.
    pub texts: Vec<(TextRole, Rect)>,
    /// The scene's notes (see [`Scene::notes`]); complete once the scene has been drawn.
    pub notes: Vec<String>,
}

impl Scene {
    /// The scene's geometry.
    pub fn outline(&self) -> Outline {
        Outline {
            width: self.width,
            height: self.height,
            unit: self.unit,
            shot: self.shot.as_ref().map(|s| (s.rect, s.rotation)),
            others: self.others.iter().map(|s| (s.rect, s.rotation)).collect(),
            texts: self.texts.iter().map(|t| (t.role, t.rect)).collect(),
            notes: self.notes.clone(),
        }
    }
}

/// The inputs that stay fixed while many scenes are laid out.
pub struct Context<'a> {
    /// The project.
    pub project: &'a Project,
    /// Its assets.
    pub assets: &'a Assets,
}

/// Aspect ratio above which `auto` picks the side layout.
const WIDE_ASPECT: f32 = 1.2;

fn resolve_layout(kind: LayoutKind, width: u32, height: u32) -> LayoutKind {
    match kind {
        LayoutKind::Auto => {
            if width as f32 / height as f32 > WIDE_ASPECT {
                LayoutKind::Side
            } else {
                LayoutKind::Stack
            }
        }
        k => k,
    }
}

fn text_spec(text: &str, style: &TextStyle, align: TextAlign, u: f32) -> TextSpec {
    TextSpec {
        text: text.to_string(),
        family: style.family.clone(),
        weight: style.weight,
        size: style.size * u,
        line_height: style.size * u * style.line_height,
        align,
        color: style.color,
        accent: style.accent,
        auto_color: style.auto_color,
    }
}

/// The background with its image loaded.
pub fn scene_background(ctx: &Context<'_>, bg: &Background) -> Result<SceneBackground> {
    Ok(match bg {
        Background::Solid { color } => SceneBackground::Solid(*color),
        Background::Linear { angle, stops } => SceneBackground::Linear { angle: *angle, stops: stops.clone() },
        Background::Radial { center_x, center_y, radius, stops } => {
            SceneBackground::Radial { center: (*center_x, *center_y), radius: *radius, stops: stops.clone() }
        }
        Background::Image { path, fit, dim, color } => SceneBackground::Image { image: ctx.assets.image(path)?, fit: *fit, dim: *dim, color: *color },
    })
}

/// Places a screenshot of the given aspect (height over width) in `region`.
/// `anchor_end` pins it to the region's bottom instead of its top when it bleeds.
fn place_shot(region: Rect, padding: f32, aspect: f32, bleed: Bleed, anchor_end: bool) -> Rect {
    let avail_w = (region.w - 2.0 * padding).max(1.0);
    let avail_h = (region.h - 2.0 * padding).max(1.0);
    let (w, h) = match bleed {
        Bleed::Edge => (avail_w, avail_w * aspect),
        Bleed::None => {
            let w = avail_w.min(avail_h / aspect);
            (w, w * aspect)
        }
    };
    let x = region.x + (region.w - w) / 2.0;
    let y = if bleed == Bleed::Edge && h >= avail_h {
        if anchor_end { region.bottom() - padding - h } else { region.y + padding }
    } else {
        region.y + (region.h - h) / 2.0
    };
    Rect { x, y, w, h }
}

/// Lays out one image: `screen` at `size` (or at `width` x `height` for previews) in `locale`.
pub fn compute(ctx: &Context<'_>, text: &mut TextEngine, screen: &Screen, size: &SizeSpec, width: u32, height: u32, locale: &str) -> Result<Scene> {
    let project = ctx.project;
    let localized = screen.for_locale(locale);
    let screen: &Screen = &localized;
    let t = &project.template;
    let layout_kind = resolve_layout(t.layout, width, height);
    let (wf, hf) = (width as f32, height as f32);
    let mut u = wf / 1000.0;
    if layout_kind == LayoutKind::Side {
        u *= t.side_scale;
    }
    let shot_path = screen
        .screenshot
        .resolve(size)
        .ok_or_else(|| Error::Render(format!("screen {:?} has no screenshot for size {} (class {})", screen.id, size.id, size.class.name())))?;
    let image = ctx.assets.image(shot_path)?;
    let style = screen.shot_style(t);
    let tb = screen.text_block(t);
    let rtl = t.mirror_rtl && crate::scripts::is_rtl(locale);
    let position = match (rtl && layout_kind == LayoutKind::Side, tb.position) {
        (true, TextPosition::Start) => TextPosition::End,
        (true, TextPosition::End) => TextPosition::Start,
        (false, p) => p,
    };
    let background = scene_background(ctx, screen.background.as_ref().unwrap_or(&t.background))?;

    let mx = tb.margin_x * u;
    let (text_w, text_x) = match layout_kind {
        LayoutKind::Side => {
            let col = tb.side_width * wf;
            ((col - 2.0 * mx).max(1.0), if position == TextPosition::Start { mx } else { wf - col + mx })
        }
        _ => ((wf - 2.0 * mx).max(1.0), mx),
    };

    // Shape the text, shrinking it step by step while it breaks a limit and the block may shrink.
    let mut notes = Vec::new();
    let mut fit = 1.0f32;
    let (shaped, gap, text_h) = loop {
        let tu = u * tb.scale * fit;
        let mut shaped: Vec<(TextRole, TextAlign, Option<u32>, TextLayout)> = Vec::new();
        for (role, loc, st) in [(TextRole::Headline, &screen.headline, &t.headline), (TextRole::Subtitle, &screen.subtitle, &t.subtitle)] {
            if let Some(s) = loc.get(locale, &project.default_locale).filter(|s| !s.trim().is_empty()) {
                let align = match (rtl, st.align) {
                    (true, TextAlign::Left) => TextAlign::Right,
                    (true, TextAlign::Right) => TextAlign::Left,
                    (_, a) => a,
                };
                shaped.push((role, align, st.max_lines, text.layout(&text_spec(s, st, align, tu), text_w)?));
            }
        }
        let gap = if shaped.len() == 2 { tb.gap * tu } else { 0.0 };
        let text_h = if shaped.is_empty() { 0.0 } else { shaped.iter().map(|(_, _, _, l)| l.height).sum::<f32>() + gap };
        let long: Vec<(TextRole, u32)> = shaped.iter().filter_map(|(r, _, m, l)| m.filter(|m| l.lines > *m as usize).map(|m| (*r, m))).collect();
        let tall = tb.max_height.is_some_and(|m| text_h > m * u + 0.5);
        let fits = long.is_empty() && !tall;
        if fits || !tb.shrink || fit <= MIN_FIT_SCALE + 1e-3 {
            let still = if tb.shrink { " even at the smallest auto-shrink size" } else { "" };
            for (r, m) in long {
                notes.push(format!("{}: more lines than its max_lines ({m}){still}", r.name()));
            }
            if tall {
                notes.push(format!("text: taller than the text block's max_height{still}"));
            }
            break (shaped, gap, text_h);
        }
        fit = (fit - 0.04).max(MIN_FIT_SCALE);
    };
    for (role, _, _, l) in &shaped {
        if !l.missing.is_empty() {
            let (scripts, other) = crate::scripts::scripts_of(&l.missing);
            let mut names: Vec<&str> = scripts.iter().map(|s| s.name()).collect();
            if other > 0 {
                names.push("other");
            }
            let packs = crate::fonts::hint(&scripts);
            let advice = if packs.is_empty() { String::new() } else { format!(" (recommended fonts: {packs})") };
            notes.push(format!(
                "{}: no glyph in the loaded fonts for {} characters ({}); add a font that covers them{advice}",
                role.name(),
                l.missing.len(),
                names.join(", ")
            ));
        }
    }
    let has_text = !shaped.is_empty();

    // Text block position and the region left for the screenshot.
    let (text_y, region, anchor_end) = match layout_kind {
        LayoutKind::Side => {
            let col = tb.side_width * wf;
            let region = if position == TextPosition::Start {
                Rect { x: col, y: 0.0, w: wf - col, h: hf }
            } else {
                Rect { x: 0.0, y: 0.0, w: wf - col, h: hf }
            };
            ((hf - text_h) / 2.0, if has_text { region } else { Rect { x: 0.0, y: 0.0, w: wf, h: hf } }, false)
        }
        _ => {
            let my = tb.margin_y * u;
            match position {
                TextPosition::Start => {
                    let bottom = if has_text { my + text_h } else { 0.0 };
                    (my, Rect { x: 0.0, y: bottom, w: wf, h: hf - bottom }, false)
                }
                TextPosition::End => {
                    let top = if has_text { hf - my - text_h } else { hf };
                    (top, Rect { x: 0.0, y: 0.0, w: wf, h: top }, true)
                }
            }
        }
    };

    let mut texts = Vec::new();
    let mut y = text_y + tb.offset_y * u;
    for (role, align, _, layout) in shaped {
        let h = layout.height;
        let rect = Rect { x: text_x + tb.offset_x * u, y, w: text_w, h };
        let iw = layout.ink_width.min(text_w);
        let ix = match align {
            TextAlign::Left => rect.x,
            TextAlign::Center => rect.x + (text_w - iw) / 2.0,
            TextAlign::Right => rect.right() - iw,
        };
        texts.push(TextPlacement { role, rect, ink: Rect { x: ix, y, w: iw, h }, layout });
        y += h + gap;
    }
    for tp in &texts {
        let r = tp.ink;
        if r.x < -1.0 || r.y < -1.0 || r.right() > wf + 1.0 || r.bottom() > hf + 1.0 {
            notes.push(format!("{}: runs off the canvas", tp.role.name()));
        }
    }
    if has_text && layout_kind == LayoutKind::Stack && region.h < 0.35 * hf {
        notes.push("text: leaves little room for the screenshot (less than 35% of the height)".to_string());
    }
    let scrim = tb.scrim.filter(|_| !texts.is_empty()).map(|sc| scrim_placement(&sc, &texts, layout_kind, position, u, wf, hf));

    let main = piece(ctx, &style, image)?;
    let mut others = Vec::new();
    for g in &screen.group {
        // A group screenshot without an entry for this size is left out (validation warns).
        if let Some(path) = g.resolve(size) {
            others.push(piece(ctx, &style, ctx.assets.image(path)?)?);
        }
    }
    let boxes = group_boxes(style.arrangement, main.fit.aspect, &others.iter().map(|p| p.fit.aspect).collect::<Vec<_>>());
    let (bx0, by0, bx1, by1) = bounds(&boxes);
    let (bw, bh) = (bx1 - bx0, by1 - by0);
    let g = place_shot(region, style.padding * u, bh / bw, style.bleed, anchor_end);
    let k = g.w / bw;
    let at = |b: &GroupBox| (g.x + (b.cx - bx0) * k, g.y + (b.cy - by0) * k);
    let (mcx, mcy) = at(&boxes[0]);
    let (ox, oy) = (style.offset_x * u, style.offset_y * u);
    let mut placed = Vec::with_capacity(boxes.len());
    for (b, p) in boxes.iter().zip(std::iter::once(main).chain(others)) {
        let (pcx, pcy) = at(b);
        let (rx, ry) = rotate(((pcx - mcx) * style.scale, (pcy - mcy) * style.scale), style.rotation);
        let (cx, cy) = (mcx + ox + rx, mcy + oy + ry);
        let w = (b.w * k * style.scale).round().max(1.0);
        let h = (b.h * k * style.scale).round().max(1.0);
        let rect = Rect { x: (cx - w / 2.0).round(), y: (cy - h / 2.0).round(), w, h };
        placed.push(finish(p, &style, rect, style.rotation + b.rotation, u, style.scale * b.h / boxes[0].h));
    }
    let shot = placed.remove(0);
    let mut badges = Vec::new();
    for b in &screen.badges {
        let Some(s) = b.text.get(locale, &project.default_locale).filter(|s| !s.trim().is_empty()) else { continue };
        let size = b.size * u;
        let spec = TextSpec {
            text: s.to_string(),
            family: b.family.clone().or_else(|| t.headline.family.clone()),
            weight: b.weight,
            size,
            line_height: size * 1.2,
            align: TextAlign::Center,
            color: b.text_color,
            accent: None,
            auto_color: false,
        };
        let max_w = wf * 0.9;
        let layout = text.layout(&spec, max_w)?;
        let (pad_x, pad_y) = (size * 0.6, size * 0.32);
        let (w, h) = (layout.ink_width + 2.0 * pad_x, layout.height + 2.0 * pad_y);
        let (cx, cy) = (b.x * wf, b.y * hf);
        let rect = Rect { x: cx - w / 2.0, y: cy - h / 2.0, w, h };
        let radius = match b.kind {
            BadgeKind::Pill => h / 2.0,
            BadgeKind::Label => size * 0.3,
        };
        let pointer = b.pointer.map(|pt| {
            let sr = shot.screen;
            let (px, py) = (sr.x + pt.x * sr.w, sr.y + pt.y * sr.h);
            let (sx, sy) = shot.rect.center();
            let (rx, ry) = rotate((px - sx, py - sy), shot.rotation);
            ((cx, cy), (sx + rx, sy + ry), (size * 0.09).max(1.0), size * 0.26)
        });
        badges.push(BadgePlacement { rect, radius, color: b.color, text_at: (cx - max_w / 2.0, rect.y + pad_y), layout, pointer });
    }
    Ok(Scene {
        width,
        height,
        unit: u,
        background,
        shot: Some(shot),
        others: placed,
        texts,
        span: None,
        neighbors: Vec::new(),
        neighbor_texts: Vec::new(),
        scrim,
        badges,
        notes,
    })
}

/// Where a scrim goes for the placed text.
fn scrim_placement(sc: &Scrim, texts: &[TextPlacement], kind: LayoutKind, position: TextPosition, u: f32, wf: f32, hf: f32) -> ScrimPlacement {
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for t in texts {
        x0 = x0.min(t.ink.x);
        y0 = y0.min(t.ink.y);
        x1 = x1.max(t.ink.right());
        y1 = y1.max(t.ink.bottom());
    }
    let pad = sc.padding.max(0.0) * u;
    match sc.kind {
        ScrimKind::Box => ScrimPlacement {
            rect: Rect { x: x0 - pad, y: y0 - pad, w: x1 - x0 + 2.0 * pad, h: y1 - y0 + 2.0 * pad },
            radius: sc.radius.max(0.0) * u,
            color: sc.color,
            fade: None,
        },
        ScrimKind::Fade => {
            let (rect, from, to) = match (kind, position) {
                (LayoutKind::Side, TextPosition::Start) => (Rect { x: 0.0, y: 0.0, w: x1 + pad, h: hf }, (x1, 0.0), (x1 + pad, 0.0)),
                (LayoutKind::Side, TextPosition::End) => (Rect { x: x0 - pad, y: 0.0, w: wf - x0 + pad, h: hf }, (x0, 0.0), (x0 - pad, 0.0)),
                (_, TextPosition::Start) => (Rect { x: 0.0, y: 0.0, w: wf, h: y1 + pad }, (0.0, y1), (0.0, y1 + pad)),
                (_, TextPosition::End) => (Rect { x: 0.0, y: y0 - pad, w: wf, h: hf - y0 + pad }, (0.0, y0), (0.0, y0 - pad)),
            };
            ScrimPlacement { rect, radius: 0.0, color: sc.color, fade: Some((from, to)) }
        }
    }
}

/// One screenshot of a scene with its frame resolved.
struct Piece {
    image: Arc<RgbaImage>,
    kind: FrameKind,
    frame_image: Option<Arc<RgbaImage>>,
    fit: frame::Fit,
}

fn piece(ctx: &Context<'_>, style: &ShotStyle, image: Arc<RgbaImage>) -> Result<Piece> {
    let kind = frame::resolve(style.frame.kind, image.width(), image.height());
    let frame_image = match (&style.frame.path, kind) {
        (Some(path), FrameKind::Image) => Some(ctx.assets.image(path)?),
        (None, FrameKind::Image) => return Err(Error::Render("an image frame needs a path to the frame image".into())),
        _ => None,
    };
    if let (Some(img), Some(s)) = (&frame_image, style.frame.screen)
        && (s.x + s.w > img.width() as f32 + 0.5 || s.y + s.h > img.height() as f32 + 0.5)
    {
        return Err(Error::Render(format!(
            "the frame's screen rectangle ({}, {}, {} x {}) is outside the {} x {} frame image",
            s.x,
            s.y,
            s.w,
            s.h,
            img.width(),
            img.height()
        )));
    }
    if kind == FrameKind::Image && style.frame.screen.is_none() {
        return Err(Error::Render("an image frame needs a screen rectangle".into()));
    }
    let fit = frame::fit(kind, &style.frame, image.width(), image.height(), frame_image.as_deref());
    Ok(Piece { image, kind, frame_image, fit })
}

/// Places a piece at `rect` (the whole device, whole pixels). `size` scales the corner radius.
fn finish(p: Piece, style: &ShotStyle, rect: Rect, rotation: f32, u: f32, size: f32) -> ShotPlacement {
    let screen_rect = if p.kind == FrameKind::None || p.kind == FrameKind::Auto {
        rect
    } else {
        let (fx, fy, fw, fh) = p.fit.screen;
        let x0 = (rect.x + fx * rect.w).round();
        let y0 = (rect.y + fy * rect.h).round();
        let x1 = (rect.x + (fx + fw) * rect.w).round();
        let y1 = (rect.y + (fy + fh) * rect.h).round();
        Rect { x: x0, y: y0, w: (x1 - x0).max(1.0), h: (y1 - y0).max(1.0) }
    };
    let radius = match (p.kind, &p.frame_image, style.frame.screen) {
        (FrameKind::Image, Some(img), Some(s)) => s.radius * rect.w / img.width() as f32,
        _ => style.radius * u * size,
    }
    .min(screen_rect.w.min(screen_rect.h) / 2.0);
    ShotPlacement {
        rect,
        screen: screen_rect,
        rotation,
        radius,
        shadow: ShadowPx { dx: style.shadow.dx * u, dy: style.shadow.dy * u, sigma: style.shadow.blur * u / 2.0, color: style.shadow.color },
        image: p.image,
        frame: frame::placement(&style.frame, p.kind, p.frame_image),
    }
}

/// A screenshot's box in a group, in units of the main device's width, centered on the main device.
#[derive(Clone, Copy, Debug, PartialEq)]
struct GroupBox {
    cx: f32,
    cy: f32,
    w: f32,
    h: f32,
    rotation: f32,
}

/// Size of the side screenshots in `overlap` and `fan`, relative to the main one.
const SIDE_SCALE: f32 = 0.86;
/// Fan tilt of the side screenshots, in degrees.
const FAN_TILT: f32 = 8.0;
/// Gap between screenshots in a `row`, in main device widths.
const ROW_GAP: f32 = 0.06;

/// Boxes for the main screenshot (first, height `aspect`) and the others (their height over width).
/// With two others the first goes left and the second right; one other goes right.
fn group_boxes(arrangement: Arrangement, aspect: f32, others: &[f32]) -> Vec<GroupBox> {
    let main = GroupBox { cx: 0.0, cy: 0.0, w: 1.0, h: aspect, rotation: 0.0 };
    let mut boxes = vec![main];
    let side = |k: usize| if others.len() == 1 || k == 1 { 1.0 } else { -1.0 };
    match arrangement {
        Arrangement::Overlap | Arrangement::Fan => {
            let fan = arrangement == Arrangement::Fan;
            for (k, a) in others.iter().enumerate() {
                let h = SIDE_SCALE * aspect;
                let w = h / a;
                let dx = side(k) * (0.36 + (w - SIDE_SCALE) / 2.0) * if fan { 1.15 } else { 1.0 };
                let dy = aspect * if fan { 0.07 } else { 0.04 };
                boxes.push(GroupBox { cx: dx, cy: dy, w, h, rotation: if fan { side(k) * FAN_TILT } else { 0.0 } });
            }
        }
        Arrangement::Row => {
            // Left to right: [other 1, main, other 2] or [main, other].
            let widths: Vec<f32> = others.iter().map(|a| aspect / a).collect();
            let order: Vec<Option<usize>> =
                if others.len() == 2 { vec![Some(0), None, Some(1)] } else { std::iter::once(None).chain((0..others.len()).map(Some)).collect() };
            let width = |o: &Option<usize>| o.map_or(1.0, |k| widths[k]);
            let left: f32 = order.iter().take_while(|o| o.is_some()).map(|o| width(o) + ROW_GAP).sum();
            let mut x = -0.5 - left;
            for o in &order {
                let w = width(o);
                if o.is_some() {
                    boxes.push(GroupBox { cx: x + w / 2.0, cy: 0.0, w, h: aspect, rotation: 0.0 });
                }
                x += w + ROW_GAP;
            }
        }
    }
    boxes
}

/// The bounding box (x0, y0, x1, y1) of tilted group boxes.
fn bounds(boxes: &[GroupBox]) -> (f32, f32, f32, f32) {
    let mut b = (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
    for g in boxes {
        for (dx, dy) in [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)] {
            let (x, y) = if g.rotation == 0.0 { (dx * g.w, dy * g.h) } else { rotate((dx * g.w, dy * g.h), g.rotation) };
            b = (b.0.min(g.cx + x), b.1.min(g.cy + y), b.2.max(g.cx + x), b.3.max(g.cy + y));
        }
    }
    b
}

/// Rotates a vector by `deg` degrees (clockwise on screen, where y points down).
fn rotate(v: (f32, f32), deg: f32) -> (f32, f32) {
    if deg == 0.0 {
        return v;
    }
    let (s, c) = deg.to_radians().sin_cos();
    (v.0 * c - v.1 * s, v.0 * s + v.1 * c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn group_boxes_without_others_are_the_main_screenshot_alone() {
        let b = group_boxes(Arrangement::Fan, 2.0, &[]);
        assert_eq!(b, vec![GroupBox { cx: 0.0, cy: 0.0, w: 1.0, h: 2.0, rotation: 0.0 }]);
        assert_eq!(bounds(&b), (-0.5, -1.0, 0.5, 1.0));
    }

    #[test]
    fn group_boxes_overlap_fan_and_row() {
        let b = group_boxes(Arrangement::Overlap, 2.0, &[2.0, 2.0]);
        assert!(b[1].cx < 0.0 && b[2].cx > 0.0 && (b[1].cx + b[2].cx).abs() < 1e-6, "{b:?}");
        assert!((b[1].h - 1.72).abs() < 1e-6 && b[1].cy > 0.0);
        let one = group_boxes(Arrangement::Overlap, 2.0, &[2.0]);
        assert!(one[1].cx > 0.0, "a single other goes right");
        let fan = group_boxes(Arrangement::Fan, 2.0, &[2.0, 2.0]);
        assert_eq!((fan[1].rotation, fan[2].rotation), (-FAN_TILT, FAN_TILT));
        let (x0, _, x1, _) = bounds(&fan);
        assert!(x1 - x0 > bounds(&group_boxes(Arrangement::Overlap, 2.0, &[2.0, 2.0])).2 * 2.0, "tilted, pushed-out boxes widen the bounds");
        // A row: [other 1, main, other 2], one height, a gap between.
        let row = group_boxes(Arrangement::Row, 2.0, &[2.0, 1.0]);
        assert!((row[1].cx + 1.06).abs() < 1e-5 && row[1].w == 1.0 && row[1].h == 2.0, "{row:?}");
        assert!((row[2].w - 2.0).abs() < 1e-6 && (row[2].cx - 1.56).abs() < 1e-5, "{row:?}");
    }

    #[test]
    fn auto_picks_side_only_for_wide_canvases() {
        assert_eq!(resolve_layout(LayoutKind::Auto, 1024, 500), LayoutKind::Side);
        assert_eq!(resolve_layout(LayoutKind::Auto, 1320, 2868), LayoutKind::Stack);
        assert_eq!(resolve_layout(LayoutKind::Auto, 1000, 1000), LayoutKind::Stack);
        assert_eq!(resolve_layout(LayoutKind::Stack, 1024, 500), LayoutKind::Stack);
    }

    #[test]
    fn bleed_edge_fills_the_width_and_runs_off_the_bottom() {
        let region = Rect { x: 0.0, y: 400.0, w: 1000.0, h: 1500.0 };
        let r = place_shot(region, 90.0, 2.16, Bleed::Edge, false);
        assert_eq!((r.x, r.w), (90.0, 820.0));
        assert_eq!(r.y, 490.0);
        assert!(r.bottom() > 1900.0, "runs off the bottom of the region");
    }

    #[test]
    fn bleed_edge_anchored_to_the_end_runs_off_the_top() {
        let region = Rect { x: 0.0, y: 0.0, w: 1000.0, h: 1500.0 };
        let r = place_shot(region, 90.0, 2.16, Bleed::Edge, true);
        assert_eq!(r.bottom(), 1410.0);
        assert!(r.y < 0.0);
    }

    #[test]
    fn short_screenshots_are_centered_rather_than_bled() {
        let region = Rect { x: 0.0, y: 0.0, w: 1000.0, h: 1500.0 };
        let r = place_shot(region, 100.0, 0.5, Bleed::Edge, false);
        assert_eq!(r.h, 400.0);
        assert_eq!(r.y, 550.0);
    }

    #[test]
    fn bleed_none_fits_inside_with_padding() {
        let region = Rect { x: 0.0, y: 0.0, w: 1000.0, h: 1000.0 };
        let r = place_shot(region, 100.0, 2.0, Bleed::None, false);
        assert_eq!(r.h, 800.0);
        assert_eq!(r.w, 400.0);
        assert_eq!(r.x, 300.0);
        assert_eq!(r.y, 100.0);
    }
}
