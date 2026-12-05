//! The renderer: draws a [`Scene`] into an opaque RGB image.

use std::sync::Arc;

use image::{RgbImage, RgbaImage};
use tiny_skia::{FillRule, FilterQuality, Paint, Pattern, Pixmap, PixmapPaint, SpreadMode, Transform};

use crate::assets::Assets;
use crate::error::{Error, Result};
use crate::frame;
use crate::layout::{self, Context, Outline, Scene, SceneBackground, ShotPlacement};
use crate::project::{FrameKind, ImageFit, Project, Screen};
use crate::raster::{self, Rect, Span};
use crate::sizes::SizeSpec;
use crate::text::TextEngine;

/// Draws scenes. Holds the font engine, so keep one per thread and reuse it.
pub struct Renderer<'a> {
    project: &'a Project,
    assets: Arc<Assets>,
    text: TextEngine,
}

impl<'a> Renderer<'a> {
    /// A renderer for `project`, loading the project's fonts through `assets`.
    pub fn new(project: &'a Project, assets: Arc<Assets>) -> Result<Self> {
        let text = text_engine_for(project, &assets)?;
        Ok(Renderer { project, assets, text })
    }

    /// A renderer reusing a font engine made by [`text_engine_for`] for a project with the same `fonts`.
    /// Interactive front ends keep one engine across edits instead of reloading fonts every frame.
    pub fn with_text_engine(project: &'a Project, assets: Arc<Assets>, text: TextEngine) -> Self {
        Renderer { project, assets, text }
    }

    /// Gives the font engine back for reuse.
    pub fn into_text_engine(self) -> TextEngine {
        self.text
    }

    /// Renders a preview: the export pipeline on a canvas `scale` times the export size (see [`preview_dims`]).
    /// Returns the image and the scene geometry in preview pixels.
    pub fn preview(&mut self, screen: &Screen, size: &SizeSpec, locale: &str, landscape: bool, scale: f32) -> Result<(RgbImage, Outline)> {
        let (w, h) = preview_dims(size, landscape, scale);
        let mut scene = self.scene_sized(screen, size, w, h, locale)?;
        let outline = scene.outline();
        Ok((self.draw(&mut scene)?, outline))
    }

    /// The font engine, for callers that need to measure text.
    pub fn text_engine(&mut self) -> &mut TextEngine {
        &mut self.text
    }

    /// Lays out `screen` for `size` at its export dimensions.
    pub fn scene(&mut self, screen: &Screen, size: &SizeSpec, locale: &str, landscape: bool) -> Result<Scene> {
        let (w, h) = size.dims(landscape);
        self.scene_sized(screen, size, w, h, locale)
    }

    /// Lays out `screen` at an explicit pixel size (for previews and thumbnails).
    /// In a panorama the background spans every member and the other members' screenshots and text that
    /// reach into this image are added.
    pub fn scene_sized(&mut self, screen: &Screen, size: &SizeSpec, width: u32, height: u32, locale: &str) -> Result<Scene> {
        let ctx = Context { project: self.project, assets: &self.assets };
        let mut scene = layout::compute(&ctx, &mut self.text, screen, size, width, height, locale)?;
        let project = self.project;
        let me = project.screens.iter().position(|s| s.id == screen.id);
        let Some((me, range)) = me.and_then(|i| project.panorama_range(i).map(|r| (i, r))) else { return Ok(scene) };
        let lead = &project.screens[range.start];
        let lead = lead.for_locale(locale);
        scene.background = layout::scene_background(&ctx, lead.background.as_ref().unwrap_or(&project.template.background))?;
        scene.span = Some(Span { x0: (me - range.start) * width as usize, width: range.len() * width as usize });
        let canvas = Rect { x: 0.0, y: 0.0, w: width as f32, h: height as f32 };
        for m in range.filter(|&m| m != me) {
            let member = &project.screens[m];
            if !member.applies_to(size) {
                continue;
            }
            let other = layout::compute(&ctx, &mut self.text, member, size, width, height, locale)?;
            let dx = (m as f32 - me as f32) * width as f32;
            for mut s in other.others.into_iter().chain(other.shot) {
                s.rect.x += dx;
                s.screen.x += dx;
                if reaches(&s, &canvas) {
                    scene.neighbors.push(s);
                }
            }
            for mut t in other.texts {
                t.rect.x += dx;
                if t.rect.x < canvas.w && t.rect.right() > 0.0 {
                    scene.neighbor_texts.push(t);
                }
            }
        }
        Ok(scene)
    }

    /// Lays out and draws `screen` for `size`.
    pub fn render(&mut self, screen: &Screen, size: &SizeSpec, locale: &str, landscape: bool) -> Result<RgbImage> {
        let mut scene = self.scene(screen, size, locale, landscape)?;
        self.draw(&mut scene)
    }

    /// Draws a scene.
    pub fn draw(&mut self, scene: &mut Scene) -> Result<RgbImage> {
        let mut pm = Pixmap::new(scene.width, scene.height)
            .ok_or_else(|| Error::Render(format!("cannot allocate a {}x{} canvas", scene.width, scene.height)))?;
        draw_background(&mut pm, &scene.background, scene.span);
        for shot in scene.neighbors.iter().chain(&scene.others).chain(&scene.shot) {
            draw_shadow(&mut pm, shot)?;
            draw_shot(&mut pm, shot)?;
        }
        for t in scene.texts.iter_mut().chain(scene.neighbor_texts.iter_mut()) {
            self.text.draw(&mut t.layout, t.rect.x.round() as i32, t.rect.y.round() as i32, &mut pm);
        }
        Ok(flatten(&pm))
    }
}

/// The bundled font plus the project's fonts, loaded through `assets`.
pub fn text_engine_for(project: &Project, assets: &Assets) -> Result<TextEngine> {
    let mut fonts = Vec::new();
    for f in &project.fonts {
        fonts.push(assets.bytes(f)?);
    }
    Ok(TextEngine::new(fonts))
}

/// Canvas size of a preview at `scale` (clamped to 1/64 to 1) of the export size, at least 1 x 1 pixel.
pub fn preview_dims(size: &SizeSpec, landscape: bool, scale: f32) -> (u32, u32) {
    let (w, h) = size.dims(landscape);
    let s = if scale.is_finite() { scale.clamp(1.0 / 64.0, 1.0) } else { 1.0 };
    (((w as f32 * s).round() as u32).max(1), ((h as f32 * s).round() as u32).max(1))
}

/// True when a placement, tilted and with its shadow, can touch `canvas`.
fn reaches(s: &ShotPlacement, canvas: &Rect) -> bool {
    let (cx, cy) = s.rect.center();
    let reach = s.rect.w.hypot(s.rect.h) / 2.0 + s.shadow.dx.abs().max(s.shadow.dy.abs()) + 3.0 * s.shadow.sigma;
    cx + reach > canvas.x && cx - reach < canvas.right() && cy + reach > canvas.y && cy - reach < canvas.bottom()
}

fn draw_background(pm: &mut Pixmap, bg: &SceneBackground, span: Option<raster::Span>) {
    let span = span.unwrap_or(raster::Span { x0: 0, width: pm.width() as usize });
    match bg {
        SceneBackground::Solid(c) => raster::fill_solid(pm, *c),
        SceneBackground::Linear { angle, stops } => raster::fill_linear_gradient_span(pm, *angle, stops, span),
        SceneBackground::Radial { center, radius, stops } => raster::fill_radial_gradient_span(pm, center.0, center.1, *radius, stops, span),
        SceneBackground::Image { image, fit, dim, color } => {
            raster::fill_solid(pm, *color);
            let (cw, ch) = (span.width as f32, pm.height() as f32);
            let (iw, ih) = (image.width() as f32, image.height() as f32);
            let scale = match fit {
                ImageFit::Cover => (cw / iw).max(ch / ih),
                ImageFit::Contain => (cw / iw).min(ch / ih),
            };
            let (tw, th) = ((iw * scale).round().max(1.0) as u32, (ih * scale).round().max(1.0) as u32);
            let scaled: RgbaImage = raster::resize(image, tw, th);
            if let Some(src) = raster::pixmap_from_image(&scaled) {
                let x = ((cw - tw as f32) / 2.0).round() as i32 - span.x0 as i32;
                let y = ((ch - th as f32) / 2.0).round() as i32;
                pm.draw_pixmap(x, y, src.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
            }
            if *dim > 0.0 {
                raster::dim_pixmap(pm, *dim);
            }
        }
    }
}

fn rotation_transform(shot: &ShotPlacement) -> Transform {
    let (cx, cy) = shot.rect.center();
    Transform::from_rotate_at(shot.rotation, cx, cy)
}

fn draw_shadow(pm: &mut Pixmap, shot: &ShotPlacement) -> Result<()> {
    let sh = shot.shadow;
    if sh.color.a == 0 {
        return Ok(());
    }
    // The device's outline: the screenshot's rounded rectangle, a vector frame's body, or an image
    // frame's own pixels plus its screen.
    let paths = match &shot.frame {
        Some(fp) => frame::silhouette(fp, shot.rect, shot.screen, shot.radius),
        None => raster::rounded_rect_path(shot.rect, shot.radius).into_iter().collect(),
    };
    if paths.is_empty() {
        return Err(Error::Render("screenshot has no area".into()));
    }
    let ts = rotation_transform(shot).post_translate(sh.dx, sh.dy);
    let moved: Vec<tiny_skia::Path> = paths.into_iter().filter_map(|p| p.transform(ts)).collect();
    let image_frame = shot.frame.as_ref().and_then(|f| f.image.as_ref());
    let mut bounds = moved.iter().map(|p| p.bounds()).collect::<Vec<_>>();
    if image_frame.is_some()
        && let Some(outer) = raster::rounded_rect_path(shot.rect, 0.0).and_then(|p| p.transform(ts))
    {
        bounds.push(outer.bounds());
    }
    let Some(first) = bounds.first().copied() else { return Ok(()) };
    let (l, t, r, b) = bounds.iter().fold((first.left(), first.top(), first.right(), first.bottom()), |(l, t, r, b), x| {
        (l.min(x.left()), t.min(x.top()), r.max(x.right()), b.max(x.bottom()))
    });
    let pad = (sh.sigma * 3.0).ceil() + 2.0;
    // Limit the mask to the canvas plus a margin, so tall bleeding screenshots stay cheap but edges stay correct.
    let (cw, ch) = (pm.width() as f32, pm.height() as f32);
    let x0 = (l - pad).max(-pad).floor();
    let y0 = (t - pad).max(-pad).floor();
    let x1 = (r + pad).min(cw + pad).ceil();
    let y1 = (b + pad).min(ch + pad).ceil();
    if x1 <= x0 || y1 <= y0 {
        return Ok(());
    }
    let (mw, mh) = ((x1 - x0) as u32, (y1 - y0) as u32);
    let Some(mut mask) = Pixmap::new(mw, mh) else { return Ok(()) };
    let mut paint = Paint::default();
    paint.set_color_rgba8(0, 0, 0, 255);
    paint.anti_alias = true;
    for p in &moved {
        mask.fill_path(p, &paint, FillRule::Winding, Transform::from_translate(-x0, -y0), None);
    }
    if let Some(img) = image_frame
        && let Some(src) = raster::pixmap_from_image(img)
    {
        let t = Transform::from_scale(shot.rect.w / img.width() as f32, shot.rect.h / img.height() as f32)
            .post_translate(shot.rect.x, shot.rect.y)
            .post_concat(ts)
            .post_translate(-x0, -y0);
        mask.draw_pixmap(0, 0, src.as_ref(), &PixmapPaint { quality: FilterQuality::Bilinear, ..PixmapPaint::default() }, t, None);
    }
    let mut alpha: Vec<u8> = mask.pixels().iter().map(|p| p.alpha()).collect();
    raster::blur_alpha(&mut alpha, mw as usize, mh as usize, sh.sigma);
    let strength = u32::from(sh.color.a);
    for (dst, a) in mask.pixels_mut().iter_mut().zip(&alpha) {
        let a = (u32::from(*a) * strength + 127) / 255;
        let c = |v: u8| ((u32::from(v) * a + 127) / 255) as u8;
        *dst = tiny_skia::PremultipliedColorU8::from_rgba(c(sh.color.r), c(sh.color.g), c(sh.color.b), a as u8).expect("premultiplied");
    }
    pm.draw_pixmap(x0 as i32, y0 as i32, mask.as_ref(), &PixmapPaint::default(), Transform::identity(), None);
    Ok(())
}

/// The screenshot cropped to the shape of `w` x `h` (centered), when its shape differs noticeably.
fn crop_to_shape(img: &RgbaImage, w: f32, h: f32) -> Option<RgbaImage> {
    let (iw, ih) = (img.width() as f32, img.height() as f32);
    let want = h / w;
    let have = ih / iw;
    if (want / have - 1.0).abs() < 0.01 {
        return None;
    }
    let (cw, ch) = if have > want { (iw, (iw * want).round()) } else { ((ih / want).round(), ih) };
    let (cw, ch) = (cw.max(1.0) as u32, ch.max(1.0) as u32);
    let (x, y) = ((img.width() - cw.min(img.width())) / 2, (img.height() - ch.min(img.height())) / 2);
    Some(image::imageops::crop_imm(img, x, y, cw, ch).to_image())
}

fn draw_shot(pm: &mut Pixmap, shot: &ShotPlacement) -> Result<()> {
    let ts = rotation_transform(shot);
    if let Some(fp) = &shot.frame {
        frame::draw_body(pm, fp, shot.rect, shot.screen, shot.radius, ts);
    }
    let Rect { x, y, w, h } = shot.screen;
    // Only an image frame has its own screen shape; otherwise the screen already has the screenshot's.
    let cropped = shot.frame.as_ref().filter(|f| f.kind == FrameKind::Image).and_then(|_| crop_to_shape(&shot.image, w, h));
    let scaled = raster::resize(cropped.as_ref().unwrap_or(&shot.image), w as u32, h as u32);
    let src = raster::pixmap_from_image(&scaled).ok_or_else(|| Error::Render("cannot allocate the screenshot".into()))?;
    let path = match &shot.frame {
        Some(fp) => frame::corners_path(shot.screen, frame::screen_corners(fp.kind, shot.radius)),
        None => raster::rounded_rect_path(shot.screen, shot.radius),
    }
    .ok_or_else(|| Error::Render("screenshot has no area".into()))?;
    let quality = if shot.rotation == 0.0 { FilterQuality::Nearest } else { FilterQuality::Bicubic };
    let paint = Paint {
        anti_alias: true,
        shader: Pattern::new(src.as_ref(), SpreadMode::Pad, quality, 1.0, Transform::from_translate(x, y)),
        ..Paint::default()
    };
    pm.fill_path(&path, &paint, FillRule::Winding, ts, None);
    if let Some(fp) = &shot.frame {
        frame::draw_overlay(pm, fp, shot.rect, shot.screen, shot.radius, ts);
    }
    Ok(())
}

/// Drops the alpha channel. The background is opaque, so every pixel is already opaque.
fn flatten(pm: &Pixmap) -> RgbImage {
    let mut out = RgbImage::new(pm.width(), pm.height());
    for (dst, src) in out.pixels_mut().zip(pm.pixels()) {
        dst.0 = [src.red(), src.green(), src.blue()];
    }
    out
}

/// Encodes an image as PNG with fixed encoder settings, so equal pixels give equal bytes.
pub fn encode_png(img: &RgbImage) -> Result<Vec<u8>> {
    use image::ImageEncoder;
    use image::codecs::png::{CompressionType, FilterType, PngEncoder};
    let mut out = Vec::new();
    PngEncoder::new_with_quality(&mut out, CompressionType::Default, FilterType::Adaptive)
        .write_image(img.as_raw(), img.width(), img.height(), image::ExtendedColorType::Rgb8)
        .map_err(|e| Error::Render(format!("PNG encode failed: {e}")))?;
    Ok(out)
}
