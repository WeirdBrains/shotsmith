//! Layout: turns a project, a screen, a size and a locale into a [`Scene`], pure geometry plus shaped text.
//! The editor hit-tests and draws handles on the same scene the renderer draws.

use std::sync::Arc;

use image::RgbaImage;

use crate::assets::Assets;
use crate::color::Color;
use crate::error::{Error, Result};
use crate::frame::{self, FramePlacement};
use crate::project::{Background, Bleed, FrameKind, ImageFit, LayoutKind, Project, Screen, Stop, TextPosition, TextStyle};
use crate::raster::Rect;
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
    /// The shaped text.
    pub layout: TextLayout,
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
    /// Text, headline first.
    pub texts: Vec<TextPlacement>,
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
    /// Text boxes, headline first.
    pub texts: Vec<(TextRole, Rect)>,
}

impl Scene {
    /// The scene's geometry.
    pub fn outline(&self) -> Outline {
        Outline {
            width: self.width,
            height: self.height,
            unit: self.unit,
            shot: self.shot.as_ref().map(|s| (s.rect, s.rotation)),
            texts: self.texts.iter().map(|t| (t.role, t.rect)).collect(),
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

fn text_spec(text: &str, style: &TextStyle, u: f32) -> TextSpec {
    TextSpec {
        text: text.to_string(),
        family: style.family.clone(),
        weight: style.weight,
        size: style.size * u,
        line_height: style.size * u * style.line_height,
        align: style.align,
        color: style.color,
    }
}

fn scene_background(ctx: &Context<'_>, bg: &Background) -> Result<SceneBackground> {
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
    let tu = u * tb.scale;
    let background = scene_background(ctx, screen.background.as_ref().unwrap_or(&t.background))?;

    let mx = tb.margin_x * u;
    let (text_w, text_x) = match layout_kind {
        LayoutKind::Side => {
            let col = tb.side_width * wf;
            ((col - 2.0 * mx).max(1.0), if tb.position == TextPosition::Start { mx } else { wf - col + mx })
        }
        _ => ((wf - 2.0 * mx).max(1.0), mx),
    };

    let mut shaped: Vec<(TextRole, TextLayout)> = Vec::new();
    for (role, loc, st) in [(TextRole::Headline, &screen.headline, &t.headline), (TextRole::Subtitle, &screen.subtitle, &t.subtitle)] {
        if let Some(s) = loc.get(locale, &project.default_locale).filter(|s| !s.trim().is_empty()) {
            shaped.push((role, text.layout(&text_spec(s, st, tu), text_w)?));
        }
    }
    let gap = if shaped.len() == 2 { tb.gap * tu } else { 0.0 };
    let text_h: f32 = shaped.iter().map(|(_, l)| l.height).sum::<f32>() + gap;
    let has_text = !shaped.is_empty();
    let text_h = if has_text { text_h } else { 0.0 };

    // Text block position and the region left for the screenshot.
    let (text_y, region, anchor_end) = match layout_kind {
        LayoutKind::Side => {
            let col = tb.side_width * wf;
            let region = if tb.position == TextPosition::Start {
                Rect { x: col, y: 0.0, w: wf - col, h: hf }
            } else {
                Rect { x: 0.0, y: 0.0, w: wf - col, h: hf }
            };
            ((hf - text_h) / 2.0, if has_text { region } else { Rect { x: 0.0, y: 0.0, w: wf, h: hf } }, false)
        }
        _ => {
            let my = tb.margin_y * u;
            match tb.position {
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
    for (role, layout) in shaped {
        let h = layout.height;
        texts.push(TextPlacement { role, rect: Rect { x: text_x + tb.offset_x * u, y, w: text_w, h }, layout });
        y += h + gap;
    }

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
    let base = place_shot(region, style.padding * u, fit.aspect, style.bleed, anchor_end);
    let (cx, cy) = (base.x + base.w / 2.0 + style.offset_x * u, base.y + base.h / 2.0 + style.offset_y * u);
    let w = (base.w * style.scale).round().max(1.0);
    let h = (base.h * style.scale).round().max(1.0);
    let rect = Rect { x: (cx - w / 2.0).round(), y: (cy - h / 2.0).round(), w, h };
    let screen_rect = if kind == FrameKind::None || kind == FrameKind::Auto {
        rect
    } else {
        let (fx, fy, fw, fh) = fit.screen;
        let x0 = (rect.x + fx * rect.w).round();
        let y0 = (rect.y + fy * rect.h).round();
        let x1 = (rect.x + (fx + fw) * rect.w).round();
        let y1 = (rect.y + (fy + fh) * rect.h).round();
        Rect { x: x0, y: y0, w: (x1 - x0).max(1.0), h: (y1 - y0).max(1.0) }
    };
    let radius = match (kind, &frame_image, style.frame.screen) {
        (FrameKind::Image, Some(img), Some(s)) => s.radius * rect.w / img.width() as f32,
        _ => style.radius * u * style.scale,
    }
    .min(screen_rect.w.min(screen_rect.h) / 2.0);
    let shot = ShotPlacement {
        rect,
        screen: screen_rect,
        rotation: style.rotation,
        radius,
        shadow: ShadowPx { dx: style.shadow.dx * u, dy: style.shadow.dy * u, sigma: style.shadow.blur * u / 2.0, color: style.shadow.color },
        image,
        frame: frame::placement(&style.frame, kind, frame_image),
    };
    Ok(Scene { width, height, unit: u, background, shot: Some(shot), texts })
}

#[cfg(test)]
mod tests {
    use super::*;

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
