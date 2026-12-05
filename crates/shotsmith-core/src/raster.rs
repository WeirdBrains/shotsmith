//! Raster helpers: rounded-rectangle paths, deterministic box blur, dithered gradients, image placement.

use image::RgbaImage;
use tiny_skia::{Path, PathBuilder, Pixmap, PremultipliedColorU8};

use crate::color::Color;
use crate::project::Stop;

/// A rectangle in pixel coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    /// Left.
    pub x: f32,
    /// Top.
    pub y: f32,
    /// Width.
    pub w: f32,
    /// Height.
    pub h: f32,
}

impl Rect {
    /// Center point.
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    /// Bottom edge.
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    /// Right edge.
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
}

/// A rectangle with circular corners of radius `r` (clamped to half the shorter side).
pub fn rounded_rect_path(rect: Rect, r: f32) -> Option<Path> {
    const K: f32 = 0.552_284_8;
    let r = r.clamp(0.0, rect.w.min(rect.h) / 2.0);
    let (x, y, w, h) = (rect.x, rect.y, rect.w, rect.h);
    let mut pb = PathBuilder::new();
    if r <= 0.0 {
        pb.push_rect(tiny_skia::Rect::from_xywh(x, y, w, h)?);
        return pb.finish();
    }
    let c = r * K;
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.cubic_to(x + w - r + c, y, x + w, y + r - c, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.cubic_to(x + w, y + h - r + c, x + w - r + c, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.cubic_to(x + r - c, y + h, x, y + h - r + c, x, y + h - r);
    pb.line_to(x, y + r);
    pb.cubic_to(x, y + r - c, x + r - c, y, x + r, y);
    pb.close();
    pb.finish()
}

/// Premultiplied pixmap from a straight-alpha image.
pub fn pixmap_from_image(img: &RgbaImage) -> Option<Pixmap> {
    let mut pm = Pixmap::new(img.width(), img.height())?;
    for (dst, src) in pm.pixels_mut().iter_mut().zip(img.pixels()) {
        let [r, g, b, a] = src.0;
        let a32 = u32::from(a);
        let pre = |c: u8| ((u32::from(c) * a32 + 127) / 255) as u8;
        *dst = PremultipliedColorU8::from_rgba(pre(r), pre(g), pre(b), a)?;
    }
    Some(pm)
}

/// Window sizes for three box blurs that approximate a Gaussian of `sigma`.
fn box_sizes(sigma: f32) -> [usize; 3] {
    let n = 3.0f32;
    let ideal = (12.0 * sigma * sigma / n + 1.0).sqrt();
    let mut wl = ideal.floor() as i32;
    if wl % 2 == 0 {
        wl -= 1;
    }
    let wl = wl.max(1);
    let wu = wl + 2;
    let m_ideal = (12.0 * sigma * sigma - n * (wl * wl) as f32 - 4.0 * n * wl as f32 - 3.0 * n) / (-4.0 * wl as f32 - 4.0);
    let m = m_ideal.round() as i32;
    let pick = |i: i32| if i < m { wl as usize } else { wu as usize };
    [pick(0), pick(1), pick(2)]
}

fn box_blur_line(src: &[u8], dst: &mut [u8], size: usize) {
    // Zero outside the line; integer running sum with rounding.
    let n = src.len();
    let r = size / 2;
    let size32 = size as u32;
    let mut sum: u32 = src.iter().take(r + 1).map(|&v| u32::from(v)).sum();
    for i in 0..n {
        dst[i] = ((sum + size32 / 2) / size32) as u8;
        let incoming = i + r + 1;
        if incoming < n {
            sum += u32::from(src[incoming]);
        }
        if i >= r {
            sum -= u32::from(src[i - r]);
        }
    }
}

/// Blurs a single-channel `w` x `h` mask in place with a Gaussian approximation (three box passes,
/// integer arithmetic, so the result is identical on every machine).
pub fn blur_alpha(buf: &mut [u8], w: usize, h: usize, sigma: f32) {
    if sigma <= 0.0 || w == 0 || h == 0 {
        return;
    }
    let mut tmp = vec![0u8; w.max(h)];
    let mut col = vec![0u8; h];
    for size in box_sizes(sigma) {
        for y in 0..h {
            let row = &mut buf[y * w..(y + 1) * w];
            box_blur_line(row, &mut tmp[..w], size);
            row.copy_from_slice(&tmp[..w]);
        }
        for x in 0..w {
            for y in 0..h {
                col[y] = buf[y * w + x];
            }
            box_blur_line(&col, &mut tmp[..h], size);
            for y in 0..h {
                buf[y * w + x] = tmp[y];
            }
        }
    }
}

const BAYER8: [u8; 64] = [
    0, 32, 8, 40, 2, 34, 10, 42, 48, 16, 56, 24, 50, 18, 58, 26, 12, 44, 4, 36, 14, 46, 6, 38, 60, 28, 52, 20, 62, 30, 54, 22, 3, 35, 11, 43, 1, 33,
    9, 41, 51, 19, 59, 27, 49, 17, 57, 25, 15, 47, 7, 39, 13, 45, 5, 37, 63, 31, 55, 23, 61, 29, 53, 21,
];

fn sample_stops(stops: &[Stop], t: f32) -> [f32; 3] {
    let first = stops[0];
    let last = stops[stops.len() - 1];
    let c = |s: &Stop| [f32::from(s.color.r), f32::from(s.color.g), f32::from(s.color.b)];
    if t <= first.at {
        return c(&first);
    }
    if t >= last.at {
        return c(&last);
    }
    for w in stops.windows(2) {
        if t >= w[0].at && t <= w[1].at {
            let span = (w[1].at - w[0].at).max(f32::EPSILON);
            let k = (t - w[0].at) / span;
            let (a, b) = (c(&w[0]), c(&w[1]));
            return [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k];
        }
    }
    c(&last)
}

/// Fills the whole pixmap with an opaque linear gradient (CSS-style angle), with an 8x8 ordered dither.
pub fn fill_linear_gradient(pm: &mut Pixmap, angle_deg: f32, stops: &[Stop]) {
    let w = pm.width() as usize;
    fill_linear_gradient_span(pm, angle_deg, stops, Span { x0: 0, width: w });
}

/// A slice of a wider canvas: this pixmap shows columns `x0..x0 + pixmap width` of a canvas `width`
/// pixels wide (panoramas spanning several screens).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// First column of the slice in the wide canvas.
    pub x0: usize,
    /// Width of the wide canvas.
    pub width: usize,
}

/// [`fill_linear_gradient`] over the wide canvas of `span`, drawing this pixmap's slice of it.
pub fn fill_linear_gradient_span(pm: &mut Pixmap, angle_deg: f32, stops: &[Stop], span: Span) {
    let (pw, h) = (pm.width() as usize, pm.height() as usize);
    let w = span.width;
    let a = angle_deg.to_radians();
    let (dx, dy) = (a.sin(), -a.cos());
    let len = (w as f32 * dx.abs() + h as f32 * dy.abs()).max(1.0);
    let (cx, cy) = (w as f32 / 2.0, h as f32 / 2.0);
    let (sx, sy) = (cx - dx * len / 2.0, cy - dy * len / 2.0);
    let px = pm.pixels_mut();
    for y in 0..h {
        for (col, x) in (span.x0..span.x0 + pw).enumerate() {
            let t = (((x as f32 + 0.5 - sx) * dx + (y as f32 + 0.5 - sy) * dy) / len).clamp(0.0, 1.0);
            let rgb = sample_stops(stops, t);
            let thr = (f32::from(BAYER8[(y & 7) * 8 + (x & 7)]) + 0.5) / 64.0;
            let q = |v: f32| (v + thr).floor().clamp(0.0, 255.0) as u8;
            px[y * pw + col] = PremultipliedColorU8::from_rgba(q(rgb[0]), q(rgb[1]), q(rgb[2]), 255).expect("opaque");
        }
    }
}

/// Fills the whole pixmap with an opaque radial gradient around (`cx`, `cy`) (fractions of the width and
/// height) reaching the last stop at `radius` times the canvas diagonal, with the same dither as the
/// linear gradient.
pub fn fill_radial_gradient(pm: &mut Pixmap, cx: f32, cy: f32, radius: f32, stops: &[Stop]) {
    let w = pm.width() as usize;
    fill_radial_gradient_span(pm, cx, cy, radius, stops, Span { x0: 0, width: w });
}

/// [`fill_radial_gradient`] over the wide canvas of `span`, drawing this pixmap's slice of it.
pub fn fill_radial_gradient_span(pm: &mut Pixmap, cx: f32, cy: f32, radius: f32, stops: &[Stop], span: Span) {
    let (pw, h) = (pm.width() as usize, pm.height() as usize);
    let w = span.width;
    let (ox, oy) = (cx * w as f32, cy * h as f32);
    let reach = (radius * (w as f32).hypot(h as f32)).max(1.0);
    let px = pm.pixels_mut();
    for y in 0..h {
        for (col, x) in (span.x0..span.x0 + pw).enumerate() {
            let t = ((x as f32 + 0.5 - ox).hypot(y as f32 + 0.5 - oy) / reach).clamp(0.0, 1.0);
            let rgb = sample_stops(stops, t);
            let thr = (f32::from(BAYER8[(y & 7) * 8 + (x & 7)]) + 0.5) / 64.0;
            let q = |v: f32| (v + thr).floor().clamp(0.0, 255.0) as u8;
            px[y * pw + col] = PremultipliedColorU8::from_rgba(q(rgb[0]), q(rgb[1]), q(rgb[2]), 255).expect("opaque");
        }
    }
}

/// Fills the pixmap with an opaque color.
pub fn fill_solid(pm: &mut Pixmap, color: Color) {
    pm.fill(tiny_skia::Color::from_rgba8(color.r, color.g, color.b, 255));
}

/// Darkens the pixmap with a black overlay of strength `dim` (0 to 1).
pub fn dim_pixmap(pm: &mut Pixmap, dim: f32) {
    let keep = ((1.0 - dim.clamp(0.0, 1.0)) * 255.0).round() as u32;
    for p in pm.pixels_mut() {
        let f = |c: u8| ((u32::from(c) * keep + 127) / 255) as u8;
        *p = PremultipliedColorU8::from_rgba(f(p.red()), f(p.green()), f(p.blue()), p.alpha()).expect("premultiplied stays valid when darkened");
    }
}

/// Resizes with a Lanczos filter.
pub fn resize(img: &RgbaImage, w: u32, h: u32) -> RgbaImage {
    if img.width() == w && img.height() == h {
        return img.clone();
    }
    image::imageops::resize(img, w.max(1), h.max(1), image::imageops::FilterType::Lanczos3)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blur_preserves_energy_and_spreads() {
        let (w, h) = (101, 101);
        let mut buf = vec![0u8; w * h];
        for y in 40..61 {
            for x in 40..61 {
                buf[y * w + x] = 255;
            }
        }
        let before: u32 = buf.iter().map(|&v| u32::from(v)).sum();
        blur_alpha(&mut buf, w, h, 6.0);
        let after: u32 = buf.iter().map(|&v| u32::from(v)).sum();
        let ratio = f64::from(after) / f64::from(before);
        assert!((0.97..=1.03).contains(&ratio), "{ratio}");
        assert!(buf[50 * w + 50] > 200, "center stays strong");
        assert!(buf[50 * w + 35] > 0 && buf[50 * w + 35] < 128, "edge spreads outward");
        assert_eq!(buf[0], 0, "far corner untouched");
        // Symmetric.
        assert_eq!(buf[50 * w + 30], buf[50 * w + 70]);
    }

    #[test]
    fn blur_is_deterministic() {
        let mut a = vec![0u8; 64 * 64];
        a[32 * 64 + 32] = 255;
        let mut b = a.clone();
        blur_alpha(&mut a, 64, 64, 3.3);
        blur_alpha(&mut b, 64, 64, 3.3);
        assert_eq!(a, b);
    }

    #[test]
    fn box_sizes_are_odd_and_grow_with_sigma() {
        for s in [1.0, 4.0, 20.0, 40.0] {
            let b = box_sizes(s);
            assert!(b.iter().all(|v| v % 2 == 1), "{b:?}");
        }
        assert!(box_sizes(40.0)[0] > box_sizes(4.0)[0]);
    }

    #[test]
    fn rounded_rect_path_covers_expected_bounds() {
        let p = rounded_rect_path(Rect { x: 10.0, y: 20.0, w: 100.0, h: 60.0 }, 500.0).unwrap();
        let b = p.bounds();
        assert_eq!((b.left(), b.top(), b.right(), b.bottom()), (10.0, 20.0, 110.0, 80.0));
        assert!(rounded_rect_path(Rect { x: 0.0, y: 0.0, w: 10.0, h: 10.0 }, 0.0).is_some());
    }

    #[test]
    fn gradient_runs_top_to_bottom_at_180_degrees() {
        let mut pm = Pixmap::new(16, 64).unwrap();
        let stops = [Stop { at: 0.0, color: Color::rgb(0, 0, 0) }, Stop { at: 1.0, color: Color::rgb(255, 255, 255) }];
        fill_linear_gradient(&mut pm, 180.0, &stops);
        assert!(pm.pixel(8, 0).unwrap().red() < 8);
        assert!(pm.pixel(8, 63).unwrap().red() > 247);
        assert!(pm.pixel(0, 32).unwrap().red().abs_diff(pm.pixel(15, 32).unwrap().red()) <= 1, "constant across a row");
        assert!(pm.pixels().iter().all(|p| p.alpha() == 255));
    }

    #[test]
    fn gradient_runs_left_to_right_at_90_degrees() {
        let mut pm = Pixmap::new(64, 16).unwrap();
        let stops = [Stop { at: 0.0, color: Color::rgb(255, 0, 0) }, Stop { at: 1.0, color: Color::rgb(0, 0, 255) }];
        fill_linear_gradient(&mut pm, 90.0, &stops);
        assert!(pm.pixel(0, 8).unwrap().red() > 240 && pm.pixel(0, 8).unwrap().blue() < 16);
        assert!(pm.pixel(63, 8).unwrap().blue() > 240 && pm.pixel(63, 8).unwrap().red() < 16);
    }

    #[test]
    fn radial_gradient_runs_from_the_center_outward() {
        let mut pm = Pixmap::new(100, 100).unwrap();
        let stops = [Stop { at: 0.0, color: Color::rgb(255, 255, 255) }, Stop { at: 1.0, color: Color::rgb(0, 0, 0) }];
        fill_radial_gradient(&mut pm, 0.5, 0.5, 0.5, &stops);
        assert!(pm.pixel(50, 50).unwrap().red() > 247);
        assert!(pm.pixel(0, 0).unwrap().red() < 20, "corners are near the last stop");
        assert!(pm.pixel(50, 10).unwrap().red().abs_diff(pm.pixel(10, 50).unwrap().red()) <= 1, "round");
        fill_radial_gradient(&mut pm, 0.0, 0.0, 0.5, &stops);
        assert!(pm.pixel(0, 0).unwrap().red() > 247 && pm.pixel(99, 99).unwrap().red() < 8, "the center can move");
    }

    #[test]
    fn dither_breaks_up_bands() {
        // A very shallow gradient must use both neighbouring 8-bit levels within one row region.
        let mut pm = Pixmap::new(256, 8).unwrap();
        let stops = [Stop { at: 0.0, color: Color::rgb(100, 100, 100) }, Stop { at: 1.0, color: Color::rgb(101, 101, 101) }];
        fill_linear_gradient(&mut pm, 90.0, &stops);
        let mid: Vec<u8> = (96..160).map(|x| pm.pixel(x, 3).unwrap().red()).collect();
        assert!(mid.contains(&100) && mid.contains(&101));
    }

    #[test]
    fn dim_darkens() {
        let mut pm = Pixmap::new(2, 2).unwrap();
        fill_solid(&mut pm, Color::rgb(200, 100, 50));
        dim_pixmap(&mut pm, 0.5);
        let p = pm.pixel(0, 0).unwrap();
        assert!((98..=102).contains(&p.red()) && p.alpha() == 255);
    }

    #[test]
    fn gradient_slices_of_a_span_match_the_wide_gradient() {
        let stops =
            [Stop { at: 0.0, color: Color::rgb(0, 0, 0) }, Stop { at: 0.6, color: Color::rgb(200, 40, 90) }, Stop { at: 1.0, color: Color::WHITE }];
        let (w, h) = (24u32, 6u32);
        for linear in [true, false] {
            let fill = |pm: &mut Pixmap, span: Span| {
                if linear { fill_linear_gradient_span(pm, 120.0, &stops, span) } else { fill_radial_gradient_span(pm, 0.3, 0.4, 0.7, &stops, span) }
            };
            let mut wide = Pixmap::new(w * 3, h).unwrap();
            fill(&mut wide, Span { x0: 0, width: (w * 3) as usize });
            for k in 0..3u32 {
                let mut part = Pixmap::new(w, h).unwrap();
                fill(&mut part, Span { x0: (k * w) as usize, width: (w * 3) as usize });
                for y in 0..h {
                    for x in 0..w {
                        assert_eq!(part.pixel(x, y), wide.pixel(k * w + x, y), "linear {linear} slice {k} at {x},{y}");
                    }
                }
            }
        }
    }
}
