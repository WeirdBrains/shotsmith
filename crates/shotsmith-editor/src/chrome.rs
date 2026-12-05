//! The window chrome. The window is undecorated, so the editor draws its own title bar with the menus,
//! the project name and the window controls: upper left traffic lights on macOS, upper right
//! elsewhere, and only a close button under a tiling window manager on Linux and the BSDs. The window
//! is moved by dragging the title bar and resized from its edges.

use egui::{Align, Align2, Color32, CursorIcon, FontId, Layout, Rect, ResizeDirection, RichText, Sense, Stroke, Ui, ViewportCommand, vec2};

use crate::app::{Action, Editor, Modal};

/// How to draw the window controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chrome {
    /// macOS style: traffic lights on the left.
    pub mac: bool,
    /// A tiling window manager arranges the window: show only close and do not offer resizing.
    pub tiling: bool,
}

const TILING: &[&str] =
    &["sway", "i3", "hyprland", "niri", "river", "bspwm", "awesome", "qtile", "dwm", "xmonad", "herbstluftwm", "wayfire", "leftwm"];

impl Chrome {
    /// Detects the platform and, on Linux and the BSDs, a tiling window manager from the environment.
    pub fn detect() -> Chrome {
        let mac = cfg!(target_os = "macos");
        let tiling = !mac && !cfg!(windows) && Chrome::tiling_from(|k| std::env::var(k).ok());
        Chrome { mac, tiling }
    }

    /// True if the environment (read through `var`) indicates a tiling window manager.
    pub fn tiling_from(var: impl Fn(&str) -> Option<String>) -> bool {
        if ["SWAYSOCK", "I3SOCK", "HYPRLAND_INSTANCE_SIGNATURE", "NIRI_SOCKET"].iter().any(|k| var(k).is_some_and(|v| !v.is_empty())) {
            return true;
        }
        ["XDG_CURRENT_DESKTOP", "XDG_SESSION_DESKTOP", "DESKTOP_SESSION"].iter().filter_map(|k| var(k)).any(|v| {
            let v = v.to_ascii_lowercase();
            v.split([':', ';']).any(|part| TILING.contains(&part.trim()))
        })
    }
}

/// Lets the user resize the undecorated window from its edges.
pub fn resize_edges(ctx: &egui::Context, chrome: &Chrome) {
    if chrome.tiling || ctx.input(|i| i.viewport().maximized.unwrap_or(false) || i.viewport().fullscreen.unwrap_or(false)) {
        return;
    }
    let Some(pos) = ctx.input(|i| i.pointer.hover_pos()) else { return };
    let r = ctx.content_rect();
    let m = 5.0;
    let (l, rt, t, b) = (pos.x - r.left() < m, r.right() - pos.x < m, pos.y - r.top() < m, r.bottom() - pos.y < m);
    let dir = match (l, rt, t, b) {
        (true, _, true, _) => Some((ResizeDirection::NorthWest, CursorIcon::ResizeNorthWest)),
        (_, true, true, _) => Some((ResizeDirection::NorthEast, CursorIcon::ResizeNorthEast)),
        (true, _, _, true) => Some((ResizeDirection::SouthWest, CursorIcon::ResizeSouthWest)),
        (_, true, _, true) => Some((ResizeDirection::SouthEast, CursorIcon::ResizeSouthEast)),
        (true, ..) => Some((ResizeDirection::West, CursorIcon::ResizeWest)),
        (_, true, ..) => Some((ResizeDirection::East, CursorIcon::ResizeEast)),
        (_, _, true, _) => Some((ResizeDirection::North, CursorIcon::ResizeNorth)),
        (_, _, _, true) => Some((ResizeDirection::South, CursorIcon::ResizeSouth)),
        _ => None,
    };
    if let Some((d, icon)) = dir {
        ctx.set_cursor_icon(icon);
        if ctx.input(|i| i.pointer.primary_pressed()) {
            ctx.send_viewport_cmd(ViewportCommand::BeginResize(d));
        }
    }
}

/// Draws the title bar.
pub fn title_bar(ed: &mut Editor, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    egui::Panel::top("titlebar").exact_size(34.0).show(ui, |ui| {
        let bar = ui.max_rect();
        // The whole bar moves the window; widgets drawn on top take their own clicks.
        let drag = ui.interact(bar, egui::Id::unique("titlebar-drag"), Sense::click_and_drag());
        if drag.drag_started() {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        if drag.double_clicked() && !ed.chrome.tiling {
            let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!max));
        }
        let title = match &ed.doc {
            Some(d) => format!("{}{} \u{2014} Shotsmith", if d.is_dirty() { "* " } else { "" }, d.project.name),
            None => "Shotsmith".to_string(),
        };
        ui.painter().text(bar.center(), Align2::CENTER_CENTER, title, FontId::proportional(13.0), ui.visuals().text_color());
        ui.horizontal_centered(|ui| {
            if ed.chrome.mac {
                traffic_lights(ui, &ctx, ed.chrome);
                ui.add_space(8.0);
            }
            let mark = ed.brand(&ctx).mark.id();
            ui.add_space(4.0);
            ui.add(egui::Image::new((mark, vec2(20.0, 20.0))).alt_text("Shotsmith"));
            menus(ed, ui);
            if !ed.chrome.mac {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| controls(ui, &ctx, ed.chrome));
            }
        });
    });
}

fn menus(ed: &mut Editor, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    let has_doc = ed.doc.is_some();
    ui.menu_button("File", |ui| {
        if ui.button("New project\u{2026}").clicked() {
            ed.request(Action::New, &ctx);
        }
        if ui.button("Open\u{2026}").clicked() {
            ed.request(Action::Open(None), &ctx);
        }
        ui.menu_button("Open recent", |ui| {
            if ed.recent.is_empty() {
                ui.label(RichText::new("Nothing yet").weak());
            }
            for r in ed.recent.clone() {
                if ui.button(r.display().to_string()).clicked() {
                    ed.request(Action::Open(Some(r)), &ctx);
                }
            }
        });
        ui.separator();
        if ui.add_enabled(has_doc, egui::Button::new("Save")).clicked() {
            ed.save();
        }
        if ui.add_enabled(has_doc, egui::Button::new("Save as\u{2026}")).clicked() {
            ed.save_as();
        }
        if ui.add_enabled(has_doc, egui::Button::new("Export\u{2026}")).clicked() {
            ed.open_export();
        }
        ui.separator();
        if ui.button("Quit").clicked() {
            ed.request(Action::Quit, &ctx);
        }
    });
    ui.menu_button("Edit", |ui| {
        if ui.add_enabled(ed.history.can_undo() || ed.doc.as_ref().is_some_and(|d| d.is_dirty()), egui::Button::new("Undo")).clicked() {
            ed.undo();
        }
        if ui.add_enabled(ed.history.can_redo(), egui::Button::new("Redo")).clicked() {
            ed.redo();
        }
    });
    ui.menu_button("View", |ui| {
        if ui.button("Fit to window").clicked() {
            ed.canvas.fit();
        }
        if ui.button("Actual pixels").clicked() {
            ed.canvas.zoom = Some(1.0);
        }
        ui.separator();
        ui.label(RichText::new("Theme").weak());
        for (t, name) in
            [(egui::ThemePreference::Dark, "Dark"), (egui::ThemePreference::Light, "Light"), (egui::ThemePreference::System, "Follow the system")]
        {
            if ui.radio(ed.theme == t, name).clicked() {
                ed.set_theme(&ctx, t);
            }
        }
    });
    ui.menu_button("Help", |ui| {
        if ui.button("About Shotsmith").clicked() {
            ed.modal = Some(Modal::About);
        }
    });
}

fn traffic_lights(ui: &mut Ui, ctx: &egui::Context, chrome: Chrome) {
    let colors = [Color32::from_rgb(0xff, 0x5f, 0x57), Color32::from_rgb(0xfe, 0xbc, 0x2e), Color32::from_rgb(0x28, 0xc8, 0x40)];
    let names = ["Close window", "Minimize", "Zoom"];
    for (k, (c, name)) in colors.iter().zip(names).enumerate() {
        let (rect, resp) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::click());
        let resp = resp.on_hover_text(name);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
        let fill = if k > 0 && chrome.tiling { Color32::GRAY } else { *c };
        ui.painter().circle_filled(rect.center(), 6.0, fill);
        if resp.clicked() {
            window_command(ctx, k);
        }
        ui.add_space(4.0);
    }
}

fn controls(ui: &mut Ui, ctx: &egui::Context, chrome: Chrome) {
    let kinds: &[usize] = if chrome.tiling { &[0] } else { &[0, 2, 1] };
    for &k in kinds {
        let name = ["Close window", "Minimize", "Maximize"][k];
        let (rect, resp) = ui.allocate_exact_size(vec2(34.0, 26.0), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
        let hot = resp.hovered();
        if hot {
            let bg = if k == 0 { Color32::from_rgb(0xc4, 0x2b, 0x1c) } else { ui.visuals().widgets.hovered.bg_fill };
            ui.painter().rect_filled(rect, 4.0, bg);
        }
        let stroke = Stroke::new(1.2, if hot && k == 0 { Color32::WHITE } else { ui.visuals().text_color() });
        let c = rect.center();
        let s = 5.0;
        match k {
            0 => {
                ui.painter().line_segment([c + vec2(-s, -s), c + vec2(s, s)], stroke);
                ui.painter().line_segment([c + vec2(-s, s), c + vec2(s, -s)], stroke);
            }
            1 => {
                ui.painter().line_segment([c + vec2(-s, 0.0), c + vec2(s, 0.0)], stroke);
            }
            _ => {
                ui.painter().rect_stroke(Rect::from_center_size(c, vec2(2.0 * s, 2.0 * s)), 1.0, stroke, egui::StrokeKind::Inside);
            }
        }
        if resp.clicked() {
            window_command(ctx, k);
        }
    }
}

fn window_command(ctx: &egui::Context, k: usize) {
    match k {
        0 => ctx.send_viewport_cmd(ViewportCommand::Close),
        1 => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
        _ => {
            let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!max));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiling_window_managers_are_recognized() {
        let env = |pairs: &'static [(&'static str, &'static str)]| move |k: &str| pairs.iter().find(|(n, _)| *n == k).map(|(_, v)| v.to_string());
        assert!(Chrome::tiling_from(env(&[("SWAYSOCK", "/run/sway.sock")])));
        assert!(Chrome::tiling_from(env(&[("XDG_CURRENT_DESKTOP", "Hyprland")])));
        assert!(Chrome::tiling_from(env(&[("XDG_CURRENT_DESKTOP", "niri:GNOME")])));
        assert!(!Chrome::tiling_from(env(&[("XDG_CURRENT_DESKTOP", "GNOME")])));
        assert!(!Chrome::tiling_from(env(&[("XDG_CURRENT_DESKTOP", "KDE"), ("SWAYSOCK", "")])));
        assert!(!Chrome::tiling_from(env(&[])));
    }
}
