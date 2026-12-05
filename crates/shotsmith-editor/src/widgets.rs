//! Small labelled form widgets for the inspector. Every widget is labelled for screen readers and tests.

use egui::{Response, Ui};
use shotsmith_core::Color;

/// A two-column form grid.
pub fn form(ui: &mut Ui, id: &str, add: impl FnOnce(&mut Ui)) {
    egui::Grid::new(id).num_columns(2).spacing([10.0, 6.0]).striped(false).show(ui, add);
}

fn row(ui: &mut Ui, label: &str, add: impl FnOnce(&mut Ui) -> Response) -> Response {
    let l = ui.label(label);
    let r = add(ui).labelled_by(l.id);
    ui.end_row();
    r
}

/// A number with a drag/typing field. Returns true if it changed.
pub fn num(ui: &mut Ui, label: &str, v: &mut f32, range: std::ops::RangeInclusive<f32>, speed: f32) -> bool {
    row(ui, label, |ui| ui.add(egui::DragValue::new(v).range(range).speed(speed).max_decimals(3))).changed()
}

/// An integer choice from a list of values.
pub fn choice<T: PartialEq + Copy>(ui: &mut Ui, label: &str, v: &mut T, options: &[(T, &str)]) -> bool {
    let current = options.iter().find(|(o, _)| o == v).map(|(_, n)| *n).unwrap_or("?");
    let mut changed = false;
    row(ui, label, |ui| {
        egui::ComboBox::from_id_salt(label)
            .selected_text(current)
            .show_ui(ui, |ui| {
                for (o, name) in options {
                    if ui.selectable_label(o == v, *name).clicked() && o != v {
                        *v = *o;
                        changed = true;
                    }
                }
            })
            .response
    });
    changed
}

/// A one-line text field. Returns true if it changed.
pub fn text(ui: &mut Ui, label: &str, v: &mut String) -> bool {
    row(ui, label, |ui| ui.add(egui::TextEdit::singleline(v).desired_width(f32::INFINITY))).changed()
}

/// A multi-line text field with a hint. Returns true if it changed.
pub fn text_multi(ui: &mut Ui, label: &str, v: &mut String, hint: &str) -> bool {
    row(ui, label, |ui| ui.add(egui::TextEdit::multiline(v).desired_rows(2).desired_width(f32::INFINITY).hint_text(hint.to_string()))).changed()
}

/// A checkbox. Returns true if it changed.
pub fn check(ui: &mut Ui, label: &str, v: &mut bool) -> bool {
    row(ui, label, |ui| ui.checkbox(v, "")).changed()
}

/// A color button with alpha and its hex value. Returns true if it changed.
pub fn color(ui: &mut Ui, label: &str, c: &mut Color) -> bool {
    let mut rgba = [c.r, c.g, c.b, c.a];
    let r = row(ui, label, |ui| {
        ui.horizontal(|ui| {
            let r = ui.color_edit_button_srgba_unmultiplied(&mut rgba);
            ui.monospace(Color::rgba(rgba[0], rgba[1], rgba[2], rgba[3]).to_string());
            r
        })
        .inner
    });
    if r.changed() {
        *c = Color::rgba(rgba[0], rgba[1], rgba[2], rgba[3]);
        true
    } else {
        false
    }
}

/// A note in the weak text color spanning the grid.
pub fn note(ui: &mut Ui, text: &str) {
    ui.label("");
    ui.label(egui::RichText::new(text).weak().small());
    ui.end_row();
}
