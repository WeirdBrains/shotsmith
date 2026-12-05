//! Sample app screenshots drawn by Shotsmith itself: a fictional fitness app called Trailmix.
//! They give new projects something to render and the tests and docs a stable input. No real app,
//! brand or device artwork is imitated.

use image::RgbImage;
use tiny_skia::{FillRule, LineCap, Paint, Path, PathBuilder, Pixmap, Stroke, Transform};

use crate::color::Color;
use crate::project::TextAlign;
use crate::text::{TextEngine, TextSpec};

/// Which sample screen to draw.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SampleKind {
    /// Daily summary with a progress ring.
    Today,
    /// A list of recent activities.
    Activity,
    /// A weekly bar chart and stat tiles.
    Insights,
    /// Profile and settings with toggles.
    Profile,
}

impl SampleKind {
    /// All kinds in the order the example project uses them.
    pub const ALL: [SampleKind; 4] = [SampleKind::Today, SampleKind::Activity, SampleKind::Insights, SampleKind::Profile];

    /// Short name used in file names.
    pub const fn name(self) -> &'static str {
        match self {
            SampleKind::Today => "today",
            SampleKind::Activity => "activity",
            SampleKind::Insights => "insights",
            SampleKind::Profile => "profile",
        }
    }
}

const BG: Color = Color::rgb(0xf4, 0xf5, 0xf9);
const CARD: Color = Color::WHITE;
const INK: Color = Color::rgb(0x16, 0x1b, 0x2e);
const MUTED: Color = Color::rgb(0x7a, 0x80, 0x94);
const ORANGE: Color = Color::rgb(0xff, 0x6b, 0x35);
const TEAL: Color = Color::rgb(0x14, 0xb8, 0xa6);
const PURPLE: Color = Color::rgb(0x7c, 0x4d, 0xff);
const RED: Color = Color::rgb(0xf4, 0x43, 0x5f);
const TRACK: Color = Color::rgb(0xe8, 0xea, 0xf1);

struct Canvas<'a> {
    pm: Pixmap,
    text: &'a mut TextEngine,
    s: f32,
}

fn paint(c: Color) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(c.r, c.g, c.b, c.a);
    p.anti_alias = true;
    p
}

fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<Path> {
    crate::raster::rounded_rect_path(crate::raster::Rect { x, y, w, h }, r)
}

impl Canvas<'_> {
    fn card(&mut self, x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
        let s = self.s;
        if let Some(p) = rrect(x * s, y * s, w * s, h * s, r * s) {
            self.pm.fill_path(&p, &paint(c), FillRule::Winding, Transform::identity(), None);
        }
    }

    fn circle(&mut self, cx: f32, cy: f32, r: f32, c: Color) {
        let s = self.s;
        if let Some(p) = PathBuilder::from_circle(cx * s, cy * s, r * s) {
            self.pm.fill_path(&p, &paint(c), FillRule::Winding, Transform::identity(), None);
        }
    }

    /// Arc stroke from `from` to `to` turns (0 is 12 o'clock, clockwise).
    #[allow(clippy::too_many_arguments)]
    fn arc(&mut self, cx: f32, cy: f32, r: f32, from: f32, to: f32, width: f32, c: Color) {
        let s = self.s;
        let mut pb = PathBuilder::new();
        let steps = (((to - from) * 160.0).ceil() as i32).max(2);
        for i in 0..=steps {
            let t = from + (to - from) * i as f32 / steps as f32;
            let a = t * std::f32::consts::TAU;
            let (x, y) = (cx * s + a.sin() * r * s, cy * s - a.cos() * r * s);
            if i == 0 {
                pb.move_to(x, y);
            } else {
                pb.line_to(x, y);
            }
        }
        if let Some(p) = pb.finish() {
            let stroke = Stroke { width: width * s, line_cap: LineCap::Round, ..Stroke::default() };
            self.pm.stroke_path(&p, &paint(c), &stroke, Transform::identity(), None);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn text(&mut self, t: &str, x: f32, y: f32, size: f32, weight: u16, c: Color, align: TextAlign, max_w: f32) {
        let s = self.s;
        let spec = TextSpec {
            text: t.into(),
            family: None,
            weight,
            size: size * s,
            line_height: size * s * 1.2,
            align,
            color: c,
            accent: None,
            auto_color: false,
        };
        if let Ok(mut l) = self.text.layout(&spec, max_w * s) {
            self.text.draw(&mut l, (x * s).round() as i32, (y * s).round() as i32, &mut self.pm);
        }
    }

    fn label(&mut self, t: &str, x: f32, y: f32, size: f32, weight: u16, c: Color) {
        self.text(t, x, y, size, weight, c, TextAlign::Left, 300.0);
    }

    fn status_bar(&mut self, w: f32) {
        self.label("10:24", 28.0, 16.0, 15.0, 700, INK);
        for i in 0..4 {
            self.card(w - 88.0 + i as f32 * 5.0, 26.0 - i as f32 * 2.5, 3.0, 4.0 + i as f32 * 2.5, 1.0, INK);
        }
        self.card(w - 58.0, 19.0, 26.0, 12.0, 3.5, INK);
        self.card(w - 56.5, 20.5, 19.0, 9.0, 2.0, BG);
        self.card(w - 56.5, 20.5, 14.0, 9.0, 2.0, TEAL);
    }

    fn header(&mut self, title: &str) {
        self.label(title, 24.0, 64.0, 32.0, 800, INK);
    }
}

/// Draws one sample screen at `width` x `height` pixels. Tablet-shaped canvases get a wider design.
pub fn generate(kind: SampleKind, width: u32, height: u32, text: &mut TextEngine) -> RgbImage {
    let design_w = if (width as f32 / height as f32) > 0.6 { 640.0 } else { 390.0 };
    let s = width as f32 / design_w;
    let mut pm = Pixmap::new(width, height).expect("sample canvas");
    pm.fill(tiny_skia::Color::from_rgba8(BG.r, BG.g, BG.b, 255));
    let mut c = Canvas { pm, text, s };
    let w = design_w;
    c.status_bar(w);
    let inner = w - 48.0;
    match kind {
        SampleKind::Today => {
            c.label("Good morning,", 24.0, 62.0, 16.0, 600, MUTED);
            c.label("Alex", 24.0, 84.0, 34.0, 800, INK);
            c.card(24.0, 140.0, inner, 250.0, 26.0, CARD);
            let (cx, cy) = (24.0 + 105.0, 140.0 + 125.0);
            c.arc(cx, cy, 78.0, 0.0, 1.0, 16.0, TRACK);
            c.arc(cx, cy, 78.0, 0.0, 0.72, 16.0, ORANGE);
            c.text("8,420", cx - 60.0, cy - 26.0, 34.0, 800, INK, TextAlign::Center, 120.0);
            c.text("of 11,000 steps", cx - 60.0, cy + 14.0, 12.0, 600, MUTED, TextAlign::Center, 120.0);
            for (i, (name, val, col)) in
                [("Distance", "6.2 km", TEAL), ("Calories", "540 kcal", RED), ("Active", "48 min", PURPLE)].into_iter().enumerate()
            {
                let y = 170.0 + i as f32 * 68.0;
                let x = w - 24.0 - inner * 0.34;
                c.circle(x, y + 10.0, 5.0, col);
                c.label(name, x + 14.0, y, 13.0, 600, MUTED);
                c.label(val, x + 14.0, y + 17.0, 19.0, 800, INK);
            }
            let half = (inner - 14.0) / 2.0;
            c.card(24.0, 410.0, half, 130.0, 22.0, CARD);
            c.card(24.0 + half + 14.0, 410.0, half, 130.0, 22.0, CARD);
            c.label("Sleep", 42.0, 428.0, 14.0, 600, MUTED);
            c.label("7h 32m", 42.0, 450.0, 26.0, 800, INK);
            for i in 0..7 {
                let hgt = [14.0, 22.0, 30.0, 18.0, 36.0, 26.0, 20.0][i];
                c.card(42.0 + i as f32 * 14.0, 520.0 - hgt, 9.0, hgt, 3.0, PURPLE);
            }
            let x2 = 24.0 + half + 14.0 + 18.0;
            c.label("Heart rate", x2, 428.0, 14.0, 600, MUTED);
            c.label("62 bpm", x2, 450.0, 26.0, 800, INK);
            c.circle(x2 + 12.0, 500.0, 11.0, RED);
            c.card(x2 + 34.0, 497.0, half - 70.0, 6.0, 3.0, TRACK);
            c.label("Today's goals", 24.0, 566.0, 20.0, 800, INK);
            for (i, (g, done)) in
                [("Walk 10,000 steps", false), ("Drink 2 litres of water", true), ("Stretch for 10 minutes", true)].into_iter().enumerate()
            {
                let y = 606.0 + i as f32 * 74.0;
                c.card(24.0, y, inner, 62.0, 18.0, CARD);
                c.circle(52.0, y + 31.0, 12.0, if done { TEAL } else { TRACK });
                c.label(g, 78.0, y + 20.0, 16.0, 600, INK);
            }
        }
        SampleKind::Activity => {
            c.header("Activity");
            c.card(24.0, 116.0, inner, 40.0, 20.0, TRACK);
            let seg = inner / 3.0;
            c.card(26.0 + seg, 118.0, seg - 4.0, 36.0, 18.0, CARD);
            for (i, t) in ["Day", "Week", "Month"].into_iter().enumerate() {
                c.text(t, 24.0 + seg * i as f32, 127.0, 14.0, 700, if i == 1 { INK } else { MUTED }, TextAlign::Center, seg);
            }
            let rows = [
                ("Morning run", "Riverside loop", "5.2 km", ORANGE, "R"),
                ("Yoga flow", "Living room", "35 min", PURPLE, "Y"),
                ("Cycling", "Hill route", "18.4 km", TEAL, "C"),
                ("Swim", "Community pool", "24 laps", RED, "S"),
                ("Evening walk", "Park", "3.1 km", ORANGE, "W"),
                ("Strength", "Home gym", "42 min", PURPLE, "T"),
                ("Hike", "Ridge trail", "9.8 km", TEAL, "H"),
            ];
            for (i, (name, sub, val, col, letter)) in rows.into_iter().enumerate() {
                let y = 176.0 + i as f32 * 82.0;
                c.card(24.0, y, inner, 70.0, 20.0, CARD);
                c.circle(60.0, y + 35.0, 22.0, col);
                c.text(letter, 38.0, y + 23.0, 22.0, 800, Color::WHITE, TextAlign::Center, 44.0);
                c.label(name, 94.0, y + 16.0, 17.0, 700, INK);
                c.label(sub, 94.0, y + 38.0, 13.0, 600, MUTED);
                c.text(val, w - 24.0 - 120.0, y + 25.0, 17.0, 800, INK, TextAlign::Right, 100.0);
            }
        }
        SampleKind::Insights => {
            c.header("Insights");
            c.card(24.0, 116.0, inner, 300.0, 26.0, CARD);
            c.label("This week", 44.0, 136.0, 15.0, 600, MUTED);
            c.label("52,310 steps", 44.0, 158.0, 28.0, 800, INK);
            let bars = [0.45, 0.62, 0.38, 0.8, 0.55, 0.95, 0.7];
            let days = ["M", "T", "W", "T", "F", "S", "S"];
            let slot = (inner - 40.0) / 7.0;
            for (i, v) in bars.into_iter().enumerate() {
                let hgt = 150.0 * v;
                let x = 44.0 + i as f32 * slot;
                c.card(x, 380.0 - hgt - 22.0, slot - 12.0, hgt, 8.0, if i == 5 { ORANGE } else { Color::rgb(0xd9, 0xdc, 0xe8) });
                c.text(days[i], x, 380.0 - 18.0, 13.0, 700, MUTED, TextAlign::Center, slot - 12.0);
            }
            let half = (inner - 14.0) / 2.0;
            for (i, (t, v, col)) in
                [("Best day", "Saturday", ORANGE), ("Average", "7,470", TEAL), ("Streak", "12 days", PURPLE), ("Goal met", "5 of 7", RED)]
                    .into_iter()
                    .enumerate()
            {
                let (x, y) = (24.0 + (i % 2) as f32 * (half + 14.0), 436.0 + (i / 2) as f32 * 120.0);
                c.card(x, y, half, 106.0, 22.0, CARD);
                c.circle(x + 26.0, y + 28.0, 6.0, col);
                c.label(t, x + 40.0, y + 20.0, 14.0, 600, MUTED);
                c.label(v, x + 20.0, y + 52.0, 24.0, 800, INK);
            }
        }
        SampleKind::Profile => {
            c.header("Profile");
            c.circle(24.0 + 38.0, 150.0, 38.0, PURPLE);
            c.text("AJ", 24.0, 134.0, 28.0, 800, Color::WHITE, TextAlign::Center, 76.0);
            c.label("Alex Jordan", 118.0, 128.0, 22.0, 800, INK);
            c.label("Member since 2025", 118.0, 156.0, 14.0, 600, MUTED);
            let groups: [(&str, [(&str, bool); 3]); 2] = [
                ("Reminders", [("Daily summary", true), ("Goal alerts", true), ("Weekly report", false)]),
                ("Privacy", [("Share activity", false), ("Show on leaderboard", true), ("Analytics", false)]),
            ];
            let mut y = 214.0;
            for (title, rows) in groups {
                c.label(title, 28.0, y, 14.0, 700, MUTED);
                y += 28.0;
                c.card(24.0, y, inner, 3.0 * 62.0, 22.0, CARD);
                for (i, (name, on)) in rows.into_iter().enumerate() {
                    let ry = y + i as f32 * 62.0;
                    c.label(name, 44.0, ry + 21.0, 16.0, 600, INK);
                    c.card(w - 24.0 - 70.0, ry + 17.0, 50.0, 28.0, 14.0, if on { TEAL } else { TRACK });
                    c.circle(w - 24.0 - 70.0 + if on { 36.0 } else { 14.0 }, ry + 31.0, 11.0, Color::WHITE);
                }
                y += 3.0 * 62.0 + 32.0;
            }
        }
    }
    let Canvas { pm, .. } = c;
    let mut out = RgbImage::new(width, height);
    for (dst, src) in out.pixels_mut().zip(pm.pixels()) {
        dst.0 = [src.red(), src.green(), src.blue()];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sample_draws_and_differs() {
        let mut e = TextEngine::new(vec![]);
        let imgs: Vec<RgbImage> = SampleKind::ALL.iter().map(|k| generate(*k, 390, 844, &mut e)).collect();
        for (i, a) in imgs.iter().enumerate() {
            assert_eq!((a.width(), a.height()), (390, 844));
            let colors: std::collections::HashSet<_> = a.pixels().map(|p| p.0).collect();
            assert!(colors.len() > 20, "sample {i} has content");
            for b in &imgs[i + 1..] {
                assert_ne!(a.as_raw(), b.as_raw());
            }
        }
    }

    #[test]
    fn samples_are_deterministic() {
        let mut e = TextEngine::new(vec![]);
        let a = generate(SampleKind::Today, 390, 844, &mut e);
        let b = generate(SampleKind::Today, 390, 844, &mut TextEngine::new(vec![]));
        assert_eq!(a.as_raw(), b.as_raw());
    }

    #[test]
    fn tablet_shaped_canvases_draw_too() {
        let mut e = TextEngine::new(vec![]);
        for k in SampleKind::ALL {
            let img = generate(k, 640, 920, &mut e);
            assert_eq!(img.width(), 640);
        }
    }
}
