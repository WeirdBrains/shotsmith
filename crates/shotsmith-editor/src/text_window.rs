//! The translations window: every string of the project in a grid, one column per locale, plus text
//! export and import for translators (see `shotsmith_core::strings`).

use egui::RichText;
use shotsmith_core::edit;
use shotsmith_core::strings::{self, ExportFilter, Format};

use crate::app::Editor;

/// State of the translations window.
#[derive(Default)]
pub struct TextWindow {
    /// Whether the window is showing.
    pub open: bool,
    /// Show only strings missing a translation.
    pub missing_only: bool,
}

/// Draws the window when it is open.
pub fn window(ed: &mut Editor, ctx: &egui::Context) {
    if !ed.text_window.open {
        return;
    }
    let mut open = true;
    let mut ask_export = false;
    let mut ask_import = false;
    let mut missing_only = ed.text_window.missing_only;
    let Some(doc) = ed.doc.as_mut() else { return };
    let p = &mut doc.project;
    egui::Window::new("Translations")
        .open(&mut open)
        .pivot(egui::Align2::CENTER_TOP)
        .default_pos(ctx.content_rect().center_top() + egui::vec2(0.0, 72.0))
        .default_width(760.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ask_export = ui.button("Export text\u{2026}").clicked();
                ask_import = ui.button("Import text\u{2026}").clicked();
                ui.checkbox(&mut missing_only, "Only missing");
            });
            let locales = p.export_locales();
            let mut columns = vec![p.default_locale.clone()];
            columns.extend(locales.iter().filter(|l| **l != p.default_locale).cloned());
            let missing = strings::missing(p);
            let summary: Vec<String> = columns.iter().map(|l| format!("{l}: {} missing", missing.get(l).map_or(0, Vec::len))).collect();
            ui.label(RichText::new(summary.join(", ")).weak().small());
            let keys: Vec<String> = strings::entries(p)
                .into_iter()
                .filter(|(_, l)| !l.is_empty())
                .map(|(k, _)| k)
                .filter(|k| !missing_only || missing.values().any(|v| v.contains(k)))
                .collect();
            egui::ScrollArea::both().max_height(420.0).show(ui, |ui| {
                egui::Grid::new("translations").striped(true).num_columns(columns.len() + 1).show(ui, |ui| {
                    ui.label(RichText::new("String").strong());
                    for l in &columns {
                        ui.label(RichText::new(l).strong());
                    }
                    ui.end_row();
                    for key in &keys {
                        ui.monospace(key);
                        for l in &columns {
                            let Some(loc) = strings::entry_mut(p, key) else { continue };
                            let has = loc.has(l);
                            let mut s = if has { loc.get(l, l).unwrap_or_default().to_string() } else { String::new() };
                            let hint = if has { String::new() } else { "missing".to_string() };
                            let r = ui.add_sized([180.0, 20.0], egui::TextEdit::singleline(&mut s).hint_text(hint).id_salt((key, l)));
                            let r = r.on_hover_text(format!("{key} ({l})"));
                            if r.changed() {
                                edit::set_localized(loc, l, &locales, &s);
                            }
                        }
                        ui.end_row();
                    }
                });
            });
        });
    ed.text_window.open = open;
    ed.text_window.missing_only = missing_only;
    if ask_export {
        export(ed);
    }
    if ask_import {
        import(ed);
    }
}

fn export(ed: &mut Editor) {
    let Some(doc) = ed.doc.as_ref() else { return };
    let Some(path) = ed.dialogs.save_text(Some(doc.dir())) else { return };
    let format = Format::from_path(&path).unwrap_or(Format::Csv);
    // A .strings file holds one locale: the one shown on the canvas.
    let locale = (format == Format::Strings).then(|| ed.locale.clone());
    let filter = ExportFilter { locale, missing: ed.text_window.missing_only };
    match strings::export(&doc.project, format, &filter).map_err(|e| e.to_string()).and_then(|t| std::fs::write(&path, t).map_err(|e| e.to_string()))
    {
        Ok(()) => ed.say(format!("Exported text to {}", path.display())),
        Err(e) => ed.complain(format!("Could not export text: {e}")),
    }
}

fn import(ed: &mut Editor) {
    let start = ed.doc.as_ref().map(|d| d.dir().to_path_buf());
    let Some(path) = ed.dialogs.open_text(start.as_deref()) else { return };
    let Some(format) = Format::from_path(&path) else {
        ed.complain(format!("{}: choose a .csv, .json or .strings file", path.display()));
        return;
    };
    let data = match std::fs::read(&path).map_err(|e| e.to_string()).and_then(|b| strings::decode(&b).map_err(|e| e.to_string())) {
        Ok(d) => d,
        Err(e) => return ed.complain(format!("Could not read {}: {e}", path.display())),
    };
    // A flat JSON or .strings file is in the locale shown on the canvas, unless it sits in a LOCALE.lproj folder.
    let locale = strings::locale_from_path(&path).filter(|_| format == Format::Strings).unwrap_or_else(|| ed.locale.clone());
    let Some(doc) = ed.doc.as_mut() else { return };
    match strings::import(&mut doc.project, &data, format, Some(&locale)) {
        Ok(r) => {
            let mut msg = format!("Imported {} strings", r.changed);
            if !r.added_locales.is_empty() {
                msg.push_str(&format!(", added {}", r.added_locales.join(", ")));
            }
            if !r.unknown_keys.is_empty() {
                msg.push_str(&format!(", ignored {} unknown keys", r.unknown_keys.len()));
            }
            ed.say(msg);
        }
        Err(e) => ed.complain(format!("Could not import {}: {e}", path.display())),
    }
}
