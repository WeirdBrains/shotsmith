//! The canvas: the core-rendered preview as a texture, with selection, handles, snap guides, zoom and
//! pan drawn over it. Dragging changes the project through `shotsmith_core::edit`; the next frame
//! asks for a new render, at half resolution while the pointer is down and full resolution after.

use egui::{Align2, Color32, CursorIcon, FontId, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, TextureHandle, TextureOptions, Vec2, pos2, vec2};
use shotsmith_core::edit::{self, Element, Guide, TextPose};
use shotsmith_core::layout::Outline;
use shotsmith_core::project::ShotStyle;

use crate::app::{Editor, quantize};
use crate::preview::Rendered;

/// Selection handles and guides on the canvas (Temper Blue).
pub const ACCENT: Color32 = crate::theme::palette::TEMPER_BLUE;
const GUIDE: Color32 = Color32::from_rgb(0xff, 0x3d, 0xb8);
const HANDLE_RADIUS: f32 = 6.0;
const HANDLE_GRAB: f32 = 11.0;
const ROTATE_ARM: f32 = 28.0;
const SNAP_POINTS: f32 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum DragKind {
    Move(Element),
    ScaleShot,
    RotateShot,
    ScaleText,
    Pan,
}

#[derive(Clone, Debug)]
struct Drag {
    kind: DragKind,
    start: Pos2,
    outline: Outline,
    rect: Rect,
    shot: ShotStyle,
    text: TextPose,
}

/// Canvas state.
#[derive(Default)]
pub struct CanvasView {
    texture: Option<TextureHandle>,
    /// Geometry of the shown preview, in preview pixels.
    pub outline: Option<Outline>,
    /// Render error for the shown screen.
    pub error: Option<String>,
    /// Key of the newest request.
    pub requested_key: u64,
    /// Zoom: export pixels per physical pixel, or `None` to fit the window.
    pub zoom: Option<f32>,
    pan: Vec2,
    drag: Option<Drag>,
    guides: Vec<Guide>,
    full_scale: f32,
    /// Screen rectangle of the canvas in the last frame.
    pub rect: Option<Rect>,
}

impl CanvasView {
    /// Forgets the shown preview (after opening another project).
    pub fn reset(&mut self) {
        *self = CanvasView { zoom: self.zoom, ..CanvasView::default() };
    }

    /// Back to fit-to-window.
    pub fn fit(&mut self) {
        self.zoom = None;
        self.pan = Vec2::ZERO;
    }

    /// True while something on the canvas is being dragged.
    pub fn dragging(&self) -> bool {
        self.drag.as_ref().is_some_and(|d| d.kind != DragKind::Pan)
    }

    /// The render scale for the next preview: the displayed size, halved while dragging.
    pub fn render_scale(&self) -> f32 {
        let full = if self.full_scale > 0.0 { self.full_scale } else { 0.25 };
        if self.dragging() { quantize(full / 2.0) } else { full }
    }

    /// Takes a finished preview render.
    pub fn receive(&mut self, ctx: &egui::Context, r: Rendered) {
        match r.result {
            Ok((img, outline)) => {
                match &mut self.texture {
                    Some(t) => t.set(img, TextureOptions::LINEAR),
                    None => self.texture = Some(ctx.load_texture("preview", img, TextureOptions::LINEAR)),
                }
                self.outline = Some(outline);
                self.error = None;
            }
            Err(e) => self.error = Some(e),
        }
    }

    /// Whether a preview texture is showing.
    pub fn has_image(&self) -> bool {
        self.texture.is_some()
    }
}

struct Mapper {
    rect: Rect,
    w: f32,
    h: f32,
}

impl Mapper {
    fn to_screen(&self, p: (f32, f32)) -> Pos2 {
        pos2(self.rect.min.x + p.0 * self.rect.width() / self.w, self.rect.min.y + p.1 * self.rect.height() / self.h)
    }
    fn to_canvas(&self, p: Pos2) -> (f32, f32) {
        ((p.x - self.rect.min.x) * self.w / self.rect.width(), (p.y - self.rect.min.y) * self.h / self.rect.height())
    }
    fn rect(&self, r: shotsmith_core::raster::Rect) -> Rect {
        Rect::from_min_max(self.to_screen((r.x, r.y)), self.to_screen((r.right(), r.bottom())))
    }
}

struct Handles {
    shot_corners: Option<[Pos2; 4]>,
    scale_shot: Option<Pos2>,
    rotate_shot: Option<(Pos2, Pos2)>,
    text_bounds: Option<Rect>,
    scale_text: Option<Pos2>,
}

fn closed(c: [Pos2; 4]) -> Vec<Pos2> {
    vec![c[0], c[1], c[2], c[3], c[0]]
}

fn text_union(outline: &Outline) -> Option<shotsmith_core::raster::Rect> {
    let mut it = outline.texts.iter().map(|(_, r)| *r);
    let first = it.next()?;
    Some(it.fold(first, |a, b| {
        let (x0, y0) = (a.x.min(b.x), a.y.min(b.y));
        let (x1, y1) = (a.right().max(b.right()), a.bottom().max(b.bottom()));
        shotsmith_core::raster::Rect { x: x0, y: y0, w: x1 - x0, h: y1 - y0 }
    }))
}

fn handles(outline: &Outline, m: &Mapper) -> Handles {
    let corners = outline.shot_corners().map(|c| c.map(|p| m.to_screen(p)));
    let (mut scale_shot, mut rotate_shot) = (None, None);
    if let (Some(c), Some((r, _))) = (corners, outline.shot) {
        let center = m.to_screen(r.center());
        let visible = |p: Pos2| m.rect.expand(2.0).contains(p);
        scale_shot = Some(if visible(c[1]) || !visible(c[2]) { c[1] } else { c[2] });
        let top = pos2((c[0].x + c[1].x) / 2.0, (c[0].y + c[1].y) / 2.0);
        let bottom = pos2((c[2].x + c[3].x) / 2.0, (c[2].y + c[3].y) / 2.0);
        let base = if visible(top) || !visible(bottom) { top } else { bottom };
        let dir = (base - center).normalized();
        rotate_shot = Some((base, base + dir * ROTATE_ARM));
    }
    let text_bounds = text_union(outline).map(|r| m.rect(r));
    Handles { shot_corners: corners, scale_shot, rotate_shot, text_bounds, scale_text: text_bounds.map(|r| r.right_bottom()) }
}

fn near(a: Option<Pos2>, p: Pos2) -> bool {
    a.is_some_and(|a| a.distance(p) <= HANDLE_GRAB)
}

/// Draws the canvas and handles its interaction.
pub fn canvas(ed: &mut Editor, ui: &mut egui::Ui) {
    let avail = ui.available_rect_before_wrap();
    let resp = ui.allocate_rect(avail, Sense::click_and_drag());
    let painter = ui.painter_at(avail);
    painter.rect_filled(avail, 0.0, ui.visuals().extreme_bg_color);
    let Some(p) = ed.project() else { return };
    if p.screens.is_empty() {
        painter.text(
            avail.center(),
            Align2::CENTER_CENTER,
            "No screens yet. Drop screenshots here or use \u{201c}Add screens\u{201d}.",
            FontId::proportional(16.0),
            ui.visuals().weak_text_color(),
        );
        hover_drop_overlay(ui, &painter, avail);
        return;
    }
    let applies = p.screens.get(ed.screen).is_some_and(|s| s.applies_to(ed.size));

    // Geometry: fit or zoom, then pan.
    let ppp = ui.ctx().pixels_per_point();
    let (ew, eh) = ed.size.dims(ed.landscape);
    let (ew, eh) = (ew as f32, eh as f32);
    let fit = ((avail.width() - 48.0).max(50.0) / ew).min((avail.height() - 48.0).max(50.0) / eh);
    let pts_per_px = ed.canvas.zoom.map_or(fit, |z| z / ppp);
    let rect = Rect::from_center_size(avail.center() + ed.canvas.pan, vec2(ew * pts_per_px, eh * pts_per_px));
    ed.canvas.rect = Some(rect);
    ed.canvas.full_scale = quantize((rect.width() * ppp / ew).min(1.0));

    // Preview image (scaled to the canvas rectangle whatever resolution it was rendered at).
    painter.rect_filled(rect.translate(vec2(0.0, 3.0)), 2.0, Color32::from_black_alpha(60));
    if let Some(t) = &ed.canvas.texture {
        painter.image(t.id(), rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    } else {
        painter.rect_filled(rect, 0.0, ui.visuals().faint_bg_color);
        painter.text(rect.center(), Align2::CENTER_CENTER, "Rendering\u{2026}", FontId::proportional(14.0), ui.visuals().weak_text_color());
    }
    if let Some(e) = &ed.canvas.error {
        painter.rect_filled(rect, 0.0, Color32::from_black_alpha(170));
        painter.text(rect.center(), Align2::CENTER_CENTER, wrap(e, 48), FontId::proportional(14.0), ui.visuals().error_fg_color);
    }
    if !applies {
        painter.text(
            rect.center_top() + vec2(0.0, -14.0),
            Align2::CENTER_CENTER,
            "This screen is not exported at this size",
            FontId::proportional(12.0),
            ui.visuals().warn_fg_color,
        );
    }

    let Some(outline) = ed.canvas.outline.clone() else { return };
    let m = Mapper { rect, w: outline.width as f32, h: outline.height as f32 };
    let hs = handles(&outline, &m);
    let pointer = resp.hover_pos().or(resp.interact_pointer_pos());

    // Zoom with Ctrl or Cmd and the wheel (or a pinch); scroll pans.
    if resp.hovered() {
        let (zoom, scroll) = ui.input(|i| (i.zoom_delta(), i.smooth_scroll_delta()));
        if zoom != 1.0 {
            let z = (pts_per_px * ppp * zoom).clamp(0.05, 4.0);
            ed.canvas.zoom = Some(z);
        } else if scroll != Vec2::ZERO {
            ed.canvas.pan += scroll;
        }
    }

    // Start of a drag: a handle of the selection, else whatever is under the pointer.
    if resp.drag_started()
        && let Some(pos) = ui.input(|i| i.pointer.press_origin()).or(resp.interact_pointer_pos())
    {
        let secondary = ui.input(|i| i.pointer.middle_down() || i.pointer.secondary_down());
        let kind = if secondary {
            Some(DragKind::Pan)
        } else if ed.selection == Element::Shot && near(hs.rotate_shot.map(|r| r.1), pos) {
            Some(DragKind::RotateShot)
        } else if ed.selection == Element::Shot && near(hs.scale_shot, pos) {
            Some(DragKind::ScaleShot)
        } else if ed.selection.is_text() && near(hs.scale_text, pos) {
            Some(DragKind::ScaleText)
        } else {
            let (x, y) = m.to_canvas(pos);
            let hit = outline.hit(x, y);
            ed.selection = hit;
            (hit != Element::Background).then_some(DragKind::Move(hit))
        };
        if let (Some(kind), Some(p)) = (kind, ed.project()) {
            let shot = p.screens[ed.screen].shot_style(&p.template);
            let text = edit::text_pose(p, ed.screen);
            ed.canvas.drag = Some(Drag { kind, start: pos, outline: outline.clone(), rect, shot, text });
        }
    }

    if let (Some(d), Some(pos)) = (ed.canvas.drag.clone(), resp.interact_pointer_pos())
        && resp.dragged()
    {
        apply_drag(ed, &d, pos);
    }
    if resp.drag_stopped() {
        ed.canvas.drag = None;
        ed.canvas.guides.clear();
    }
    if resp.clicked()
        && let Some(pos) = resp.interact_pointer_pos()
    {
        let (x, y) = m.to_canvas(pos);
        ed.selection = outline.hit(x, y);
    }

    // Cursor feedback.
    if let Some(pos) = pointer {
        let icon = match ed.canvas.drag.as_ref().map(|d| d.kind) {
            Some(DragKind::Pan) => Some(CursorIcon::Grabbing),
            Some(DragKind::RotateShot) => Some(CursorIcon::Grabbing),
            Some(DragKind::ScaleShot | DragKind::ScaleText) => Some(CursorIcon::ResizeNeSw),
            Some(DragKind::Move(_)) => Some(CursorIcon::Move),
            None if ed.selection == Element::Shot && near(hs.rotate_shot.map(|r| r.1), pos) => Some(CursorIcon::Grab),
            None if ed.selection == Element::Shot && near(hs.scale_shot, pos) => Some(CursorIcon::ResizeNeSw),
            None if ed.selection.is_text() && near(hs.scale_text, pos) => Some(CursorIcon::ResizeNwSe),
            None if resp.hovered() => {
                let (x, y) = m.to_canvas(pos);
                (outline.hit(x, y) != Element::Background).then_some(CursorIcon::PointingHand)
            }
            None => None,
        };
        if let Some(icon) = icon {
            ui.ctx().set_cursor_icon(icon);
        }
    }

    // Overlays: hover outline, selection with handles, guides.
    let hovered = pointer.filter(|_| ed.canvas.drag.is_none() && resp.hovered()).map(|pos| {
        let (x, y) = m.to_canvas(pos);
        outline.hit(x, y)
    });
    let thin = Stroke::new(1.0, ACCENT.gamma_multiply(0.6));
    let bold = Stroke::new(1.5, ACCENT);
    for (e, stroke) in [(hovered, thin), (Some(ed.selection), bold)] {
        match e {
            Some(Element::Shot) => {
                if let Some(c) = hs.shot_corners {
                    painter.add(Shape::closed_line(c.to_vec(), stroke));
                }
                // The group's other screenshots move with it: outline them thinly.
                for c in outline.other_corners() {
                    painter.add(Shape::dashed_line(&closed(c.map(|p| m.to_screen(p))), thin, 6.0, 4.0));
                }
            }
            Some(el @ (Element::Headline | Element::Subtitle)) => {
                if let Some(r) = outline.bounds(el) {
                    painter.rect_stroke(m.rect(r), 0.0, stroke, StrokeKind::Outside);
                }
            }
            Some(Element::Background) if e == Some(ed.selection) => {
                painter.rect_stroke(rect, 0.0, stroke, StrokeKind::Outside);
            }
            _ => {}
        }
    }
    let handle = |p: Pos2| {
        painter.circle_filled(p, HANDLE_RADIUS, Color32::WHITE);
        painter.circle_stroke(p, HANDLE_RADIUS, Stroke::new(1.5, ACCENT));
    };
    if ed.selection == Element::Shot {
        if let Some((base, knob)) = hs.rotate_shot {
            painter.line_segment([base, knob], bold);
            handle(knob);
        }
        if let Some(p) = hs.scale_shot {
            handle(p);
        }
    }
    if ed.selection.is_text() {
        if let Some(r) = hs.text_bounds {
            painter.rect_stroke(r, 0.0, Stroke::new(1.0, ACCENT.gamma_multiply(0.4)), StrokeKind::Outside);
        }
        if let Some(p) = hs.scale_text {
            handle(p);
        }
    }
    for g in &ed.canvas.guides {
        match *g {
            Guide::Vertical(x) => {
                let sx = m.to_screen((x, 0.0)).x;
                painter.line_segment([pos2(sx, rect.top()), pos2(sx, rect.bottom())], Stroke::new(1.0, GUIDE));
            }
            Guide::Horizontal(y) => {
                let sy = m.to_screen((0.0, y)).y;
                painter.line_segment([pos2(rect.left(), sy), pos2(rect.right(), sy)], Stroke::new(1.0, GUIDE));
            }
        }
    }
    hover_drop_overlay(ui, &painter, avail);
}

fn hover_drop_overlay(ui: &egui::Ui, painter: &egui::Painter, avail: Rect) {
    if ui.input(|i| !i.raw.hovered_files.is_empty()) {
        painter.rect_filled(avail, 0.0, ACCENT.gamma_multiply(0.15));
        painter.text(
            avail.center(),
            Align2::CENTER_CENTER,
            "Drop screenshots to add screens",
            FontId::proportional(20.0),
            ui.visuals().strong_text_color(),
        );
    }
}

fn wrap(s: &str, width: usize) -> String {
    let mut out = String::new();
    let mut line = 0;
    for word in s.split_whitespace() {
        if line + word.len() > width && line > 0 {
            out.push('\n');
            line = 0;
        } else if line > 0 {
            out.push(' ');
            line += 1;
        }
        out.push_str(word);
        line += word.len();
    }
    out
}

fn apply_drag(ed: &mut Editor, d: &Drag, pos: Pos2) {
    let scope = ed.scope;
    let i = ed.screen;
    // Canvas pixels of the outline the drag started on, per screen point.
    let px_per_pt = d.outline.width as f32 / d.rect.width();
    let delta = (pos - d.start) * px_per_pt;
    let to_canvas = |p: Pos2| ((p.x - d.rect.min.x) * px_per_pt, (p.y - d.rect.min.y) * px_per_pt);
    let threshold = SNAP_POINTS * px_per_pt;
    let mut guides = Vec::new();
    let Some(doc) = ed.doc.as_mut() else { return };
    let p = &mut doc.project;
    match d.kind {
        DragKind::Pan => {
            ed.canvas.pan += pos - d.start;
            if let Some(dr) = &mut ed.canvas.drag {
                dr.start = pos;
            }
        }
        DragKind::Move(Element::Shot) => {
            let Some((r, _)) = d.outline.shot else { return };
            let (cx, cy) = r.center();
            let ((fx, fy), g) = edit::snap_to_center(&d.outline, cx + delta.x, cy + delta.y, threshold);
            guides = g;
            let mut st = d.shot.clone();
            st.offset_x = round1(d.shot.offset_x + d.outline.to_units(delta.x + fx));
            st.offset_y = round1(d.shot.offset_y + d.outline.to_units(delta.y + fy));
            edit::set_shot_style(p, i, scope, &st);
        }
        DragKind::Move(_) => {
            let Some(r) = text_union(&d.outline) else { return };
            let (cx, _) = r.center();
            let ((fx, _), g) = edit::snap_to_center(&d.outline, cx + delta.x, f32::NAN, threshold);
            guides = g;
            let mut t = d.text;
            t.offset_x = round1(d.text.offset_x + d.outline.to_units(delta.x + fx));
            t.offset_y = round1(d.text.offset_y + d.outline.to_units(delta.y));
            edit::set_text_pose(p, i, scope, t);
        }
        DragKind::ScaleShot => {
            let Some((r, _)) = d.outline.shot else { return };
            let f = edit::drag_scale(r.center(), to_canvas(d.start), to_canvas(pos));
            let mut s = (d.shot.scale * f).clamp(0.05, 5.0);
            if (s - 1.0).abs() < 0.02 {
                s = 1.0;
            }
            let mut st = d.shot.clone();
            st.scale = (s * 1000.0).round() / 1000.0;
            edit::set_shot_style(p, i, scope, &st);
        }
        DragKind::RotateShot => {
            let Some((r, _)) = d.outline.shot else { return };
            let a = edit::drag_angle(r.center(), to_canvas(d.start), to_canvas(pos));
            let mut st = d.shot.clone();
            st.rotation = round1(edit::snap_angle(d.shot.rotation + a, 15.0, 2.0));
            edit::set_shot_style(p, i, scope, &st);
        }
        DragKind::ScaleText => {
            let Some(r) = text_union(&d.outline) else { return };
            let anchor = (r.x, r.y);
            let f = edit::drag_scale(anchor, to_canvas(d.start), to_canvas(pos));
            let mut t = d.text;
            let mut s = (d.text.scale * f).clamp(0.1, 5.0);
            if (s - 1.0).abs() < 0.02 {
                s = 1.0;
            }
            t.scale = (s * 1000.0).round() / 1000.0;
            edit::set_text_pose(p, i, scope, t);
        }
    }
    ed.canvas.guides = guides;
}

fn round1(v: f32) -> f32 {
    (v * 10.0).round() / 10.0
}
