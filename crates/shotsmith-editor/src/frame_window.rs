//! The window for placing the screen area of a frame image: the image with the screen rectangle drawn
//! over it, moved by dragging inside it and resized by its corner handles, plus exact number fields.

use egui::{Color32, Pos2, Rect, Sense, Stroke, StrokeKind, TextureHandle, TextureOptions, pos2, vec2};
use shotsmith_core::project::{FrameKind, FrameScreen};

use crate::app::Editor;
use crate::canvas::ACCENT;
use crate::widgets::{form, num};

const GRAB: f32 = 10.0;
const MAX_SIDE: f32 = 460.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Grip {
    Move,
    /// A corner: 0 top left, 1 top right, 2 bottom right, 3 bottom left.
    Corner(u8),
}

/// State of the frame screen window.
#[derive(Default)]
pub struct FrameWindow {
    /// Whether the window is showing.
    pub open: bool,
    texture: Option<(String, TextureHandle, [usize; 2])>,
    drag: Option<(Grip, Pos2, FrameScreen)>,
}

/// Moves or resizes `r` (frame image pixels) by `d` (frame image pixels) for a grip, keeping it inside
/// a `w` x `h` image and at least one pixel in size.
fn apply(grip: Grip, r: FrameScreen, d: (f32, f32), w: f32, h: f32) -> FrameScreen {
    let mut n = r;
    match grip {
        Grip::Move => {
            n.x = (r.x + d.0).clamp(0.0, (w - r.w).max(0.0));
            n.y = (r.y + d.1).clamp(0.0, (h - r.h).max(0.0));
        }
        Grip::Corner(c) => {
            let (mut x0, mut y0, mut x1, mut y1) = (r.x, r.y, r.x + r.w, r.y + r.h);
            if c == 0 || c == 3 {
                x0 = (x0 + d.0).clamp(0.0, x1 - 1.0);
            } else {
                x1 = (x1 + d.0).clamp(x0 + 1.0, w);
            }
            if c <= 1 {
                y0 = (y0 + d.1).clamp(0.0, y1 - 1.0);
            } else {
                y1 = (y1 + d.1).clamp(y0 + 1.0, h);
            }
            n = FrameScreen { x: x0, y: y0, w: x1 - x0, h: y1 - y0, radius: r.radius };
        }
    }
    FrameScreen { x: n.x.round(), y: n.y.round(), w: n.w.round().max(1.0), h: n.h.round().max(1.0), radius: n.radius }
}

/// Draws the window when it is open and the current screen has an image frame.
pub fn window(ed: &mut Editor, ctx: &egui::Context) {
    if !ed.frame_window.open {
        return;
    }
    let Some(style) = ed.current_shot_style() else { return };
    let (FrameKind::Image, Some(path)) = (style.frame.kind, style.frame.path.clone()) else {
        ed.frame_window.open = false;
        return;
    };
    if ed.frame_window.texture.as_ref().is_none_or(|(p, _, _)| *p != path) {
        let Some(img) = ed.load_image(&path) else {
            ed.frame_window.open = false;
            return;
        };
        let size = [img.width() as usize, img.height() as usize];
        let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
        let tex = ctx.load_texture("frame-image", color, TextureOptions::LINEAR);
        ed.frame_window.texture = Some((path.clone(), tex, size));
    }
    let Some((_, tex, [iw, ih])) = ed.frame_window.texture.clone() else { return };
    let (iw, ih) = (iw as f32, ih as f32);
    let mut screen = style.frame.screen.unwrap_or(FrameScreen { x: iw * 0.1, y: ih * 0.1, w: iw * 0.8, h: ih * 0.8, radius: 0.0 });
    let before = screen;
    let mut open = true;
    let mut done = false;
    egui::Window::new("Frame screen area")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .pivot(egui::Align2::CENTER_TOP)
        .default_pos(ctx.content_rect().center_top() + vec2(0.0, 72.0))
        .show(ctx, |ui| {
            ui.label(egui::RichText::new("Drag the box onto the frame's screen, or drag its corners.").weak());
            let k = (MAX_SIDE / iw.max(ih)).min(1.0);
            let (resp, painter) = ui.allocate_painter(vec2(iw * k, ih * k), Sense::click_and_drag());
            let area = resp.rect;
            // A checkerboard shows which parts of the image are transparent.
            let cell = 12.0;
            for gy in 0..((area.height() / cell).ceil() as i32) {
                for gx in 0..((area.width() / cell).ceil() as i32) {
                    let c = if (gx + gy) % 2 == 0 { Color32::from_gray(70) } else { Color32::from_gray(50) };
                    let r = Rect::from_min_size(area.min + vec2(gx as f32 * cell, gy as f32 * cell), vec2(cell, cell)).intersect(area);
                    painter.rect_filled(r, 0.0, c);
                }
            }
            painter.image(tex.id(), area, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            let to_screen = |x: f32, y: f32| pos2(area.min.x + x * k, area.min.y + y * k);
            let box_rect = Rect::from_min_max(to_screen(screen.x, screen.y), to_screen(screen.x + screen.w, screen.y + screen.h));
            let corners = [box_rect.left_top(), box_rect.right_top(), box_rect.right_bottom(), box_rect.left_bottom()];
            if resp.drag_started()
                && let Some(p) = ui.input(|i| i.pointer.press_origin())
            {
                let grip = corners
                    .iter()
                    .position(|c| c.distance(p) <= GRAB)
                    .map(|c| Grip::Corner(c as u8))
                    .or_else(|| box_rect.contains(p).then_some(Grip::Move));
                ed.frame_window.drag = grip.map(|g| (g, p, screen));
            }
            if let (Some((grip, start, orig)), Some(now)) = (ed.frame_window.drag, resp.interact_pointer_pos()) {
                let d = ((now.x - start.x) / k, (now.y - start.y) / k);
                screen = apply(grip, orig, d, iw, ih);
            }
            if resp.drag_stopped() {
                ed.frame_window.drag = None;
            }
            let box_rect = Rect::from_min_max(to_screen(screen.x, screen.y), to_screen(screen.x + screen.w, screen.y + screen.h));
            painter.rect_filled(box_rect, screen.radius * k, Color32::from_rgba_unmultiplied(0x4c, 0x9a, 0xff, 40));
            painter.rect_stroke(box_rect, screen.radius * k, Stroke::new(1.5, ACCENT), StrokeKind::Middle);
            for c in [box_rect.left_top(), box_rect.right_top(), box_rect.right_bottom(), box_rect.left_bottom()] {
                painter.circle(c, 5.0, Color32::WHITE, Stroke::new(1.5, ACCENT));
            }
            form(ui, "frame-screen", |ui| {
                num(ui, "Screen X", &mut screen.x, 0.0..=iw, 1.0);
                num(ui, "Screen Y", &mut screen.y, 0.0..=ih, 1.0);
                num(ui, "Screen width", &mut screen.w, 1.0..=iw, 1.0);
                num(ui, "Screen height", &mut screen.h, 1.0..=ih, 1.0);
                num(ui, "Screen radius", &mut screen.radius, 0.0..=iw.min(ih) / 2.0, 1.0);
            });
            ui.horizontal(|ui| {
                if ui.button("Find automatically").clicked()
                    && let Some(found) = ed.load_image(&path).and_then(|img| shotsmith_core::frame::detect_screen(&img))
                {
                    screen = found;
                }
                if ui.button("Done").clicked() {
                    done = true;
                }
            });
            ui.label(egui::RichText::new(format!("Frame image {iw} x {ih} px")).weak().small());
        });
    if screen != before {
        ed.edit_frame(|f, _| f.screen = Some(screen));
    }
    if !open || done {
        ed.frame_window.open = false;
        ed.frame_window.drag = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grips_move_and_resize_inside_the_image() {
        let r = FrameScreen { x: 10.0, y: 10.0, w: 50.0, h: 80.0, radius: 4.0 };
        assert_eq!(apply(Grip::Move, r, (500.0, -3.0), 100.0, 100.0), FrameScreen { x: 50.0, y: 7.0, ..r });
        let c = apply(Grip::Corner(2), r, (5.0, 5.0), 100.0, 100.0);
        assert_eq!((c.x, c.y, c.w, c.h), (10.0, 10.0, 55.0, 85.0));
        let c = apply(Grip::Corner(0), r, (100.0, 0.0), 100.0, 100.0);
        assert_eq!((c.x, c.w), (59.0, 1.0), "never smaller than a pixel");
    }
}
