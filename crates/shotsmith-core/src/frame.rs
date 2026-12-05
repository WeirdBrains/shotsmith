//! Device frames: generic phone, tablet, laptop and window frames drawn as vectors, and user-supplied
//! frame images with a screen rectangle. The vector frames are our own simple shapes (rounded bodies,
//! bezels, buttons and cutouts), not artwork of any real device.
//!
//! A frame changes the screenshot's footprint: layout places the whole device, and the screenshot fills
//! the frame's screen area. Vector frames adapt to the screenshot's shape; an image frame keeps its own
//! shape and the screenshot is cropped to fill its screen area.

use std::sync::Arc;

use image::RgbaImage;
use tiny_skia::{FillRule, Paint, Path, PathBuilder, Pixmap, PixmapPaint, Stroke, Transform};

use crate::color::Color;
use crate::project::{Cutout, Frame, FrameKind, FrameScreen};
use crate::raster::{self, Rect};

/// How a frame sits around a screenshot, as fractions of the outer box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fit {
    /// Outer height over outer width.
    pub aspect: f32,
    /// The screen area inside the outer box: x, y, width and height as fractions of the outer box.
    pub screen: (f32, f32, f32, f32),
}

/// The frame kind used for a screenshot of `w` x `h` pixels: `auto` picks a laptop for landscape
/// screenshots, a phone for tall ones (1.6:1 or taller) and a tablet otherwise.
pub fn resolve(kind: FrameKind, w: u32, h: u32) -> FrameKind {
    match kind {
        FrameKind::Auto => {
            let (w, h) = (w.max(1) as f32, h.max(1) as f32);
            if w > h * 1.05 {
                FrameKind::Laptop
            } else if h / w >= 1.6 {
                FrameKind::Phone
            } else {
                FrameKind::Tablet
            }
        }
        k => k,
    }
}

/// Left, top, right and bottom insets of a vector frame as multiples of the screen's shorter side.
fn insets(kind: FrameKind, bezel: f32) -> (f32, f32, f32, f32) {
    let b = bezel.clamp(0.2, 4.0);
    match kind {
        FrameKind::Phone => (0.045 * b, 0.045 * b, 0.045 * b, 0.045 * b),
        FrameKind::ClassicPhone => (0.065 * b, 0.30 * b, 0.065 * b, 0.30 * b),
        FrameKind::Tablet => (0.075 * b, 0.075 * b, 0.075 * b, 0.075 * b),
        FrameKind::Laptop => {
            let side = 0.04 * b + LAPTOP_OVERHANG;
            (side, 0.055 * b, side, 0.04 * b + LAPTOP_BASE)
        }
        FrameKind::Window => (0.004 * b, 0.05 * b, 0.004 * b, 0.004 * b),
        FrameKind::None | FrameKind::Auto | FrameKind::Image => (0.0, 0.0, 0.0, 0.0),
    }
}

/// How far the laptop base reaches past the lid on each side, in screen short sides.
const LAPTOP_OVERHANG: f32 = 0.085;
/// Height of the laptop base, in screen short sides.
const LAPTOP_BASE: f32 = 0.05;

/// The fit of a resolved frame around a `w` x `h` screenshot. `image` is the frame image for image frames.
pub fn fit(kind: FrameKind, frame: &Frame, w: u32, h: u32, image: Option<&RgbaImage>) -> Fit {
    let a = h.max(1) as f32 / w.max(1) as f32;
    match kind {
        FrameKind::Image => match (image, frame.screen) {
            (Some(img), Some(s)) => {
                let (fw, fh) = (img.width() as f32, img.height() as f32);
                Fit { aspect: fh / fw, screen: (s.x / fw, s.y / fh, s.w / fw, s.h / fh) }
            }
            _ => Fit { aspect: a, screen: (0.0, 0.0, 1.0, 1.0) },
        },
        FrameKind::None | FrameKind::Auto => Fit { aspect: a, screen: (0.0, 0.0, 1.0, 1.0) },
        k => {
            let m = a.min(1.0);
            let (l, t, r, b) = insets(k, frame.bezel);
            let (ow, oh) = (1.0 + (l + r) * m, a + (t + b) * m);
            Fit { aspect: oh / ow, screen: (l * m / ow, t * m / oh, 1.0 / ow, a / oh) }
        }
    }
}

/// A frame placed on the canvas, ready to draw. Geometry comes from the shot placement it belongs to.
#[derive(Clone, Debug)]
pub struct FramePlacement {
    /// The resolved kind (never `auto` or `none`).
    pub kind: FrameKind,
    /// Body color.
    pub color: Color,
    /// Bezel color.
    pub bezel_color: Color,
    /// Bezel thickness multiplier.
    pub bezel: f32,
    /// Phone camera cutout.
    pub cutout: Cutout,
    /// Phone side buttons.
    pub buttons: bool,
    /// The frame image, for image frames.
    pub image: Option<Arc<RgbaImage>>,
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    let l = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round().clamp(0.0, 255.0) as u8;
    Color::rgba(l(a.r, b.r), l(a.g, b.g), l(a.b, b.b), a.a)
}

fn paint(c: Color) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(c.r, c.g, c.b, c.a);
    p.anti_alias = true;
    p
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect { x, y, w, h }
}

/// A rectangle with its own radius per corner (top left, top right, bottom right, bottom left).
pub fn corners_path(r: Rect, radii: [f32; 4]) -> Option<Path> {
    const K: f32 = 0.552_284_8;
    let max = r.w.min(r.h) / 2.0;
    let [tl, tr, br, bl] = radii.map(|v| v.clamp(0.0, max));
    let (x, y, w, h) = (r.x, r.y, r.w, r.h);
    let mut pb = PathBuilder::new();
    pb.move_to(x + tl, y);
    pb.line_to(x + w - tr, y);
    if tr > 0.0 {
        pb.cubic_to(x + w - tr + tr * K, y, x + w, y + tr - tr * K, x + w, y + tr);
    }
    pb.line_to(x + w, y + h - br);
    if br > 0.0 {
        pb.cubic_to(x + w, y + h - br + br * K, x + w - br + br * K, y + h, x + w - br, y + h);
    }
    pb.line_to(x + bl, y + h);
    if bl > 0.0 {
        pb.cubic_to(x + bl - bl * K, y + h, x, y + h - bl + bl * K, x, y + h - bl);
    }
    pb.line_to(x, y + tl);
    if tl > 0.0 {
        pb.cubic_to(x, y + tl - tl * K, x + tl - tl * K, y, x + tl, y);
    }
    pb.close();
    pb.finish()
}

fn circle(cx: f32, cy: f32, r: f32) -> Option<Path> {
    PathBuilder::from_circle(cx, cy, r.max(0.1))
}

/// Shapes of a placed vector frame, in canvas pixels before rotation.
struct Shapes {
    /// Short side of the screen in pixels.
    m: f32,
    outer: Rect,
    outer_radius: f32,
}

fn shapes(kind: FrameKind, outer: Rect, screen: Rect, screen_radius: f32, bezel: f32) -> Shapes {
    let m = screen.w.min(screen.h).max(1.0);
    let thick = (screen.x - outer.x).max(0.0);
    let outer_radius = match kind {
        FrameKind::Phone | FrameKind::Tablet => screen_radius + thick.min(screen.y - outer.y),
        FrameKind::ClassicPhone => (0.17 * m).max(screen_radius + thick),
        FrameKind::Window => 0.012 * m * bezel.clamp(0.5, 2.0),
        _ => 0.0,
    };
    Shapes { m, outer, outer_radius }
}

/// The device outline used for its shadow, in canvas pixels before rotation.
pub fn silhouette(fp: &FramePlacement, outer: Rect, screen: Rect, screen_radius: f32) -> Vec<Path> {
    let s = shapes(fp.kind, outer, screen, screen_radius, fp.bezel);
    match fp.kind {
        FrameKind::Laptop => {
            let (lid, base) = laptop_parts(&s);
            [corners_path(lid, [0.03 * s.m; 4].map(|v| v.min(lid.h / 2.0))), corners_path(base, [0.004 * s.m, 0.004 * s.m, 0.03 * s.m, 0.03 * s.m])]
                .into_iter()
                .flatten()
                .collect()
        }
        FrameKind::Image => raster::rounded_rect_path(screen, screen_radius).into_iter().collect(),
        _ => raster::rounded_rect_path(s.outer, s.outer_radius).into_iter().collect(),
    }
}

fn laptop_parts(s: &Shapes) -> (Rect, Rect) {
    let over = LAPTOP_OVERHANG * s.m;
    let base_h = LAPTOP_BASE * s.m;
    let lid = rect(s.outer.x + over, s.outer.y, s.outer.w - 2.0 * over, s.outer.h - base_h);
    let base = rect(s.outer.x, lid.bottom(), s.outer.w, base_h);
    (lid, base)
}

/// Draws the parts of a vector frame that sit behind the screenshot: buttons, body and bezel.
pub fn draw_body(pm: &mut Pixmap, fp: &FramePlacement, outer: Rect, screen: Rect, screen_radius: f32, ts: Transform) {
    let s = shapes(fp.kind, outer, screen, screen_radius, fp.bezel);
    let m = s.m;
    let fill = |pm: &mut Pixmap, p: Option<Path>, c: Color| {
        if let Some(p) = p {
            pm.fill_path(&p, &paint(c), FillRule::Winding, ts, None);
        }
    };
    let edge = mix(fp.color, Color::BLACK, 0.35);
    match fp.kind {
        FrameKind::Phone | FrameKind::ClassicPhone | FrameKind::Tablet => {
            if fp.buttons && fp.kind != FrameKind::Tablet {
                let bw = 0.016 * m;
                let o = s.outer;
                let button = |x: f32, y: f32, h: f32| corners_path(rect(x, y, bw * 1.6, h), [bw * 0.5; 4]);
                let (left, right) = (o.x - bw * 0.6, o.right() - bw);
                fill(pm, button(left, o.y + 0.17 * o.h, 0.045 * o.h), edge);
                fill(pm, button(left, o.y + 0.25 * o.h, 0.075 * o.h), edge);
                fill(pm, button(left, o.y + 0.34 * o.h, 0.075 * o.h), edge);
                fill(pm, button(right, o.y + 0.26 * o.h, 0.11 * o.h), edge);
            }
            // Body, a thin lighter rim, then the bezel (the face around the screen).
            fill(pm, raster::rounded_rect_path(s.outer, s.outer_radius), fp.color);
            let band = (0.012 * m).min((screen.x - s.outer.x) * 0.45).max(0.0);
            let rim = Stroke { width: (0.003 * m).max(0.5), ..Stroke::default() };
            if let Some(p) = raster::rounded_rect_path(inset(s.outer, rim.width / 2.0), s.outer_radius - rim.width / 2.0) {
                pm.stroke_path(&p, &paint(mix(fp.color, Color::WHITE, 0.22)), &rim, ts, None);
            }
            fill(pm, raster::rounded_rect_path(inset(s.outer, band), (s.outer_radius - band).max(0.0)), fp.bezel_color);
        }
        FrameKind::Laptop => {
            let (lid, base) = laptop_parts(&s);
            let lid_r = (0.03 * m).min(lid.h / 2.0);
            fill(pm, corners_path(lid, [lid_r, lid_r, 0.0, 0.0]), fp.color);
            let band = 0.008 * m;
            fill(pm, corners_path(inset(lid, band), [lid_r - band, lid_r - band, 0.0, 0.0]), fp.bezel_color);
            // Base: a lighter deck with rounded front corners, a hinge shadow and a finger notch.
            fill(pm, corners_path(base, [0.004 * m, 0.004 * m, 0.03 * m, 0.03 * m]), mix(fp.color, Color::WHITE, 0.12));
            fill(pm, Some(rect_path(rect(lid.x, base.y, lid.w, base.h * 0.18))), edge);
            let nw = base.w * 0.14;
            fill(pm, corners_path(rect(base.x + (base.w - nw) / 2.0, base.y, nw, base.h * 0.38), [0.0, 0.0, base.h * 0.2, base.h * 0.2]), edge);
        }
        FrameKind::Window => {
            fill(pm, raster::rounded_rect_path(s.outer, s.outer_radius), fp.color);
            let rim = Stroke { width: (0.002 * m).max(0.5), ..Stroke::default() };
            if let Some(p) = raster::rounded_rect_path(inset(s.outer, rim.width / 2.0), s.outer_radius) {
                pm.stroke_path(&p, &paint(mix(fp.color, Color::WHITE, 0.18)), &rim, ts, None);
            }
        }
        FrameKind::None | FrameKind::Auto | FrameKind::Image => {}
    }
}

fn rect_path(r: Rect) -> Path {
    PathBuilder::from_rect(tiny_skia::Rect::from_xywh(r.x, r.y, r.w.max(0.01), r.h.max(0.01)).expect("finite rect"))
}

fn inset(r: Rect, d: f32) -> Rect {
    rect(r.x + d, r.y + d, (r.w - 2.0 * d).max(0.0), (r.h - 2.0 * d).max(0.0))
}

/// The screen corner radii for a frame: windows have square top corners under the title bar.
pub fn screen_corners(kind: FrameKind, screen_radius: f32) -> [f32; 4] {
    match kind {
        FrameKind::Window => [0.0, 0.0, screen_radius, screen_radius],
        FrameKind::Laptop => [0.0; 4],
        _ => [screen_radius; 4],
    }
}

/// Draws the parts of a vector frame that sit on top of the screenshot or beside it: camera cutouts,
/// speaker and home button, camera dots and window controls. Image frames draw their image here.
pub fn draw_overlay(pm: &mut Pixmap, fp: &FramePlacement, outer: Rect, screen: Rect, screen_radius: f32, ts: Transform) {
    let s = shapes(fp.kind, outer, screen, screen_radius, fp.bezel);
    let m = s.m;
    let fill = |pm: &mut Pixmap, p: Option<Path>, c: Color| {
        if let Some(p) = p {
            pm.fill_path(&p, &paint(c), FillRule::Winding, ts, None);
        }
    };
    let (cx, top) = (screen.x + screen.w / 2.0, screen.y);
    match fp.kind {
        FrameKind::Phone => match fp.cutout {
            Cutout::Pill => {
                let (w, h) = (0.30 * screen.w, 0.088 * screen.w);
                fill(pm, raster::rounded_rect_path(rect(cx - w / 2.0, top + 0.03 * screen.w, w, h), h / 2.0), fp.bezel_color);
            }
            Cutout::Hole => fill(pm, circle(cx, top + 0.05 * screen.w, 0.036 * screen.w), fp.bezel_color),
            Cutout::None => {}
        },
        FrameKind::ClassicPhone => {
            let face = mix(fp.bezel_color, Color::rgb(0x80, 0x80, 0x80), 0.35);
            let chin = screen.y - s.outer.y;
            let (sw, sh) = (0.16 * screen.w, 0.022 * screen.w);
            fill(pm, raster::rounded_rect_path(rect(cx - sw / 2.0, s.outer.y + chin * 0.5 - sh / 2.0, sw, sh), sh / 2.0), face);
            fill(pm, circle(cx - sw / 2.0 - 0.06 * screen.w, s.outer.y + chin * 0.5, 0.014 * screen.w), face);
            let by = screen.bottom() + (s.outer.bottom() - screen.bottom()) / 2.0;
            let r = (0.075 * m).min((s.outer.bottom() - screen.bottom()) * 0.36);
            let ring = Stroke { width: (0.006 * m).max(0.5), ..Stroke::default() };
            if let Some(p) = circle(cx, by, r) {
                pm.stroke_path(&p, &paint(face), &ring, ts, None);
            }
        }
        FrameKind::Tablet => {
            let gap = screen.y - s.outer.y;
            fill(pm, circle(cx, s.outer.y + gap * 0.55, (0.011 * m).min(gap * 0.2)), mix(fp.bezel_color, Color::rgb(0x50, 0x50, 0x58), 0.5));
        }
        FrameKind::Laptop => {
            let gap = screen.y - s.outer.y;
            fill(pm, circle(cx, s.outer.y + gap * 0.5, (0.008 * m).min(gap * 0.2)), mix(fp.bezel_color, Color::rgb(0x50, 0x50, 0x58), 0.5));
        }
        FrameKind::Window => {
            let bar = screen.y - s.outer.y;
            let r = bar * 0.17;
            let colors = [Color::rgb(0xff, 0x5f, 0x57), Color::rgb(0xfe, 0xbc, 0x2e), Color::rgb(0x28, 0xc8, 0x40)];
            for (k, c) in colors.into_iter().enumerate() {
                fill(pm, circle(s.outer.x + bar * 0.6 + k as f32 * r * 3.3, s.outer.y + bar / 2.0, r), c);
            }
        }
        FrameKind::Image => {
            if let Some(img) = &fp.image
                && let Some(src) = raster::pixmap_from_image(img)
            {
                let t = Transform::from_scale(outer.w / img.width() as f32, outer.h / img.height() as f32)
                    .post_translate(outer.x, outer.y)
                    .post_concat(ts);
                let paint = PixmapPaint { quality: tiny_skia::FilterQuality::Bicubic, ..PixmapPaint::default() };
                pm.draw_pixmap(0, 0, src.as_ref(), &paint, t, None);
            }
        }
        FrameKind::None | FrameKind::Auto => {}
    }
}

/// Finds the screen area of a frame image: the transparent region around the image center, as the
/// bounding box of the see-through pixels reachable from it. `None` if the center is not transparent.
pub fn detect_screen(img: &RgbaImage) -> Option<FrameScreen> {
    let (w, h) = (img.width() as usize, img.height() as usize);
    if w == 0 || h == 0 {
        return None;
    }
    let clear = |x: usize, y: usize| img.get_pixel(x as u32, y as u32).0[3] < 128;
    let (sx, sy) = (w / 2, h / 2);
    if !clear(sx, sy) {
        return None;
    }
    let mut seen = vec![false; w * h];
    let mut stack = vec![(sx, sy)];
    seen[sy * w + sx] = true;
    let (mut x0, mut y0, mut x1, mut y1) = (sx, sy, sx, sy);
    while let Some((x, y)) = stack.pop() {
        x0 = x0.min(x);
        y0 = y0.min(y);
        x1 = x1.max(x);
        y1 = y1.max(y);
        let mut visit = |nx: usize, ny: usize| {
            if !seen[ny * w + nx] && clear(nx, ny) {
                seen[ny * w + nx] = true;
                stack.push((nx, ny));
            }
        };
        if x > 0 {
            visit(x - 1, y);
        }
        if x + 1 < w {
            visit(x + 1, y);
        }
        if y > 0 {
            visit(x, y - 1);
        }
        if y + 1 < h {
            visit(x, y + 1);
        }
    }
    // A region touching every edge is the image's own transparent surroundings, not a screen.
    if x0 == 0 && y0 == 0 && x1 == w - 1 && y1 == h - 1 {
        return None;
    }
    let (rw, rh) = ((x1 - x0 + 1) as f32, (y1 - y0 + 1) as f32);
    // Corner radius: how far the first see-through pixel on the top row is from the region's left edge.
    let top_row_start = (x0..=x1).find(|&x| seen[y0 * w + x]).unwrap_or(x0);
    let radius = ((top_row_start - x0) as f32 * 1.6).min(rw.min(rh) / 2.0);
    Some(FrameScreen { x: x0 as f32, y: y0 as f32, w: rw, h: rh, radius: radius.round() })
}

/// The frame described by a template or override, with its kind resolved for a screenshot.
pub fn placement(frame: &Frame, kind: FrameKind, image: Option<Arc<RgbaImage>>) -> Option<FramePlacement> {
    match kind {
        FrameKind::None | FrameKind::Auto => None,
        k => Some(FramePlacement {
            kind: k,
            color: frame.color,
            bezel_color: frame.bezel_color,
            bezel: frame.bezel,
            cutout: frame.cutout,
            buttons: frame.buttons,
            image,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_picks_a_device_from_the_screenshot_shape() {
        assert_eq!(resolve(FrameKind::Auto, 1170, 2532), FrameKind::Phone);
        assert_eq!(resolve(FrameKind::Auto, 1668, 2388), FrameKind::Tablet);
        assert_eq!(resolve(FrameKind::Auto, 2880, 1800), FrameKind::Laptop);
        assert_eq!(resolve(FrameKind::Tablet, 1170, 2532), FrameKind::Tablet);
    }

    #[test]
    fn vector_frames_keep_the_screenshot_shape_inside() {
        let frame = Frame { kind: FrameKind::Phone, ..Frame::default() };
        let f = fit(FrameKind::Phone, &frame, 1000, 2000, None);
        let (_, _, sw, sh) = f.screen;
        // Screen aspect inside the outer box equals the screenshot's.
        assert!(((sh * f.aspect) / sw - 2.0).abs() < 1e-4, "{f:?}");
        assert!(f.aspect < 2.0, "a uniform bezel makes the device a little less tall than the screen");
        let thick = fit(FrameKind::Phone, &Frame { bezel: 2.0, ..frame.clone() }, 1000, 2000, None);
        assert!(thick.screen.2 < f.screen.2, "a thicker bezel shrinks the screen");
        let none = fit(FrameKind::None, &frame, 1000, 2000, None);
        assert_eq!(none, Fit { aspect: 2.0, screen: (0.0, 0.0, 1.0, 1.0) });
    }

    #[test]
    fn image_frames_use_their_own_shape_and_screen_rectangle() {
        let img = RgbaImage::new(200, 400);
        let frame =
            Frame { kind: FrameKind::Image, screen: Some(FrameScreen { x: 20.0, y: 40.0, w: 160.0, h: 320.0, radius: 0.0 }), ..Frame::default() };
        let f = fit(FrameKind::Image, &frame, 1000, 1000, Some(&img));
        assert_eq!(f, Fit { aspect: 2.0, screen: (0.1, 0.1, 0.8, 0.8) });
    }

    #[test]
    fn detects_the_transparent_screen_of_a_frame_image() {
        let mut img = RgbaImage::from_pixel(100, 200, image::Rgba([20, 20, 20, 255]));
        for y in 30..170 {
            for x in 10..90 {
                img.put_pixel(x, y, image::Rgba([0, 0, 0, 0]));
            }
        }
        let s = detect_screen(&img).unwrap();
        assert_eq!((s.x, s.y, s.w, s.h), (10.0, 30.0, 80.0, 140.0));
        assert_eq!(s.radius, 0.0);
        let solid = RgbaImage::from_pixel(10, 10, image::Rgba([0, 0, 0, 255]));
        assert!(detect_screen(&solid).is_none());
        let clear = RgbaImage::new(10, 10);
        assert!(detect_screen(&clear).is_none(), "an empty image has no screen");
    }

    #[test]
    fn corner_paths_cover_their_rectangle() {
        let p = corners_path(rect(10.0, 20.0, 100.0, 50.0), [0.0, 10.0, 25.0, 999.0]).unwrap();
        let b = p.bounds();
        assert_eq!((b.left(), b.top(), b.right(), b.bottom()), (10.0, 20.0, 110.0, 70.0));
    }
}
