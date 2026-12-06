//! Toolbar, layers, thumbnail strip, status bar, welcome screen and modal dialogs.

use egui::{Align, Color32, Layout, RichText, Sense, Ui, vec2};
use shotsmith_core::edit::{self, Element, Scope};
use shotsmith_core::project::Severity;
use shotsmith_core::sizes::{self, Store};

use crate::app::{Action, Editor, Modal, THUMB_HEIGHT};
use crate::canvas::ACCENT;
use crate::pick::Pick;

fn size_label(z: &sizes::SizeSpec, landscape: bool) -> String {
    let store = match z.store {
        Store::AppStore => "App Store",
        Store::PlayStore => "Google Play",
    };
    let (w, h) = z.dims(landscape);
    format!("{store} \u{b7} {} ({w}\u{d7}{h})", z.label)
}

/// The toolbar: size, orientation, locale, edit scope, zoom, undo and export.
pub fn toolbar(ed: &mut Editor, ui: &mut Ui) {
    egui::Panel::top("toolbar").show(ui, |ui| {
        ui.horizontal(|ui| {
            let l = ui.label("Size");
            egui::ComboBox::from_id_salt("size")
                .selected_text(size_label(ed.size, ed.landscape))
                .width(300.0)
                .show_ui(ui, |ui| {
                    for z in sizes::CATALOG {
                        if ui.selectable_label(std::ptr::eq(z, ed.size), size_label(z, false)).clicked() {
                            ed.size = z;
                            if z.landscape_only {
                                ed.landscape = false;
                            }
                        }
                    }
                })
                .response
                .labelled_by(l.id);
            ui.add_enabled_ui(!ed.size.landscape_only, |ui| ui.checkbox(&mut ed.landscape, "Landscape"));
            ui.separator();
            let locales = ed.project().map(|p| p.export_locales()).unwrap_or_default();
            let l = ui.label("Locale");
            egui::ComboBox::from_id_salt("locale")
                .selected_text(ed.locale.clone())
                .show_ui(ui, |ui| {
                    for loc in &locales {
                        ui.selectable_value(&mut ed.locale, loc.clone(), loc);
                    }
                })
                .response
                .labelled_by(l.id);
            ui.separator();
            ui.label("Edit");
            ui.selectable_value(&mut ed.scope, Scope::AllScreens, "All screens")
                .on_hover_text("Style changes go to the template shared by every screen");
            ui.selectable_value(&mut ed.scope, Scope::ThisScreen, "This screen").on_hover_text("Style changes are stored on the current screen only");
            ui.separator();
            if ui.button("Fit").clicked() {
                ed.canvas.fit();
            }
            for (z, name) in [(0.5, "50%"), (1.0, "100%")] {
                if ui.selectable_label(ed.canvas.zoom == Some(z), name).clicked() {
                    ed.canvas.zoom = Some(z);
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let export =
                    egui::Button::new(egui::RichText::new("Export\u{2026}").color(egui::Color32::WHITE)).fill(crate::theme::primary(ui.visuals()));
                if ui.add(export).clicked() {
                    ed.open_export();
                }
                ui.add_enabled_ui(ed.history.can_redo(), |ui| {
                    if ui.button("Redo").clicked() {
                        ed.redo();
                    }
                });
                if ui.add_enabled(true, egui::Button::new("Undo")).clicked() {
                    ed.undo();
                }
            });
        });
    });
}

/// The layers of the current screen.
pub fn layers(ed: &mut Editor, ui: &mut Ui) {
    egui::Panel::left("layers").resizable(true).default_size(190.0).min_size(150.0).show(ui, |ui| {
        ui.add_space(4.0);
        ui.label(RichText::new("Layers").strong());
        let Some(p) = ed.project() else { return };
        let Some(s) = p.screens.get(ed.screen) else {
            ui.label(RichText::new("No screen").weak());
            return;
        };
        let excerpt = |e: Element| -> String {
            let loc = match e {
                Element::Headline => &s.headline,
                Element::Subtitle => &s.subtitle,
                _ => return String::new(),
            };
            match loc.get(&ed.locale, &p.default_locale) {
                Some(t) if !t.trim().is_empty() => {
                    let t: String = shotsmith_core::text::plain_text(t).chars().take(22).collect();
                    format!(" \u{2014} {t}")
                }
                _ => " (empty)".into(),
            }
        };
        let rows: Vec<(Element, String)> = Element::ALL.iter().map(|e| (*e, format!("{}{}", e.name(), excerpt(*e)))).collect();
        for (e, label) in rows {
            if ui.selectable_label(ed.selection == e, label).clicked() {
                ed.selection = e;
            }
        }
        ui.add_space(8.0);
        ui.label(RichText::new("Drag on the canvas to move. Handles resize and tilt.").weak().small());
    });
}

/// The thumbnail strip with add, remove, duplicate and reorder.
pub fn thumbnails(ed: &mut Editor, ui: &mut Ui) {
    egui::Panel::bottom("screens").resizable(false).exact_size(THUMB_HEIGHT + 58.0).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.set_width(118.0);
                ui.label(RichText::new("Screens").strong());
                if ui.button("Add screens\u{2026}").clicked() {
                    let start = ed.doc.as_ref().map(|d| d.dir().to_path_buf());
                    let files = ed.dialogs.pick_images("Add screenshots", start.as_deref(), true);
                    ed.add_screens(&files);
                }
                let n = ed.project().map_or(0, |p| p.screens.len());
                let i = ed.screen;
                ui.horizontal(|ui| {
                    if ui.add_enabled(i > 0, egui::Button::new("Move left").small()).clicked() {
                        move_screen(ed, i, i - 1);
                    }
                    if ui.add_enabled(i + 1 < n, egui::Button::new("Move right").small()).clicked() {
                        move_screen(ed, i, i + 1);
                    }
                });
                ui.horizontal(|ui| {
                    if ui.add_enabled(n > 0, egui::Button::new("Duplicate").small()).clicked()
                        && let Some(d) = ed.doc.as_mut()
                        && let Some(k) = edit::duplicate_screen(&mut d.project, i)
                    {
                        ed.screen = k;
                    }
                    if ui
                        .add_enabled(n > 0, egui::Button::new("Remove").small())
                        .on_hover_text("Removes the current screen; Delete or Backspace does too after a click in the strip")
                        .clicked()
                    {
                        ed.remove_screen();
                    }
                });
            });
            ui.separator();
            egui::ScrollArea::horizontal().show(ui, |ui| {
                ui.horizontal(|ui| strip(ed, ui));
            });
        });
        // A click anywhere in the strip picks the current screen for Delete or Backspace.
        ed.picker.claim(ui, ui.max_rect(), Pick::Screen);
    });
}

fn move_screen(ed: &mut Editor, from: usize, to: usize) {
    if let Some(d) = ed.doc.as_mut()
        && let Some(k) = edit::move_screen(&mut d.project, from, to)
    {
        ed.screen = k;
        ed.thumbs.clear();
    }
}

fn strip(ed: &mut Editor, ui: &mut Ui) {
    let Some(p) = ed.project() else { return };
    let ids: Vec<String> = p.screens.iter().map(|s| s.id.clone()).collect();
    let (ew, eh) = ed.size.dims(ed.landscape);
    let tw = THUMB_HEIGHT * ew as f32 / eh as f32;
    let mut select = None;
    let mut rects = Vec::new();
    let mut released = false;
    for (i, id) in ids.iter().enumerate() {
        let selected = i == ed.screen;
        ui.vertical(|ui| {
            ui.set_width(tw.max(78.0));
            // Click selects; dragging a thumbnail sideways moves the screen.
            let (rect, resp) = ui.allocate_exact_size(vec2(tw, THUMB_HEIGHT), Sense::click_and_drag());
            rects.push(rect);
            if selected && ed.picker.is(&Pick::Screen) {
                let fill = ui.visuals().selection.bg_fill.gamma_multiply(0.35);
                ui.painter().rect_filled(rect.expand(6.0), 4.0, fill);
            }
            match ed.thumbs.get(&i).map(|t| &t.texture) {
                Some(Ok(tex)) => {
                    ui.painter().image(tex.id(), rect, egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), Color32::WHITE);
                }
                Some(Err(_)) => {
                    ui.painter().rect_filled(rect, 2.0, ui.visuals().error_fg_color.gamma_multiply(0.3));
                    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, "!", egui::FontId::proportional(20.0), ui.visuals().error_fg_color);
                }
                None => {
                    ui.painter().rect_filled(rect, 2.0, ui.visuals().faint_bg_color);
                }
            }
            if selected {
                ui.painter().rect_stroke(
                    rect.expand(2.0),
                    3.0,
                    egui::Stroke::new(2.0, crate::theme::accent(ui.visuals())),
                    egui::StrokeKind::Outside,
                );
            }
            if resp.drag_started() {
                ed.thumb_drag = Some(i);
            }
            if resp.drag_stopped() {
                released = true;
            }
            let label = ui.add(egui::Button::selectable(selected, RichText::new(format!("{} \u{b7} {id}", i + 1)).small()).truncate());
            if resp.clicked() || label.clicked() {
                select = Some(i);
            }
        });
    }
    if let Some(i) = select {
        ed.screen = i;
    }
    // Where a dragged thumbnail would land: before the first thumbnail whose center is right of the pointer.
    if let (Some(from), Some(pos)) = (ed.thumb_drag, ui.input(|i| i.pointer.interact_pos())) {
        let slot = rects.iter().position(|r| pos.x < r.center().x).unwrap_or(rects.len());
        let x = rects.get(slot).map_or_else(|| rects.last().map_or(0.0, |r| r.right() + 4.0), |r| r.left() - 4.0);
        if let Some(r) = rects.first() {
            ui.painter().line_segment([egui::pos2(x, r.top()), egui::pos2(x, r.bottom())], egui::Stroke::new(3.0, ACCENT));
        }
        if released {
            ed.thumb_drag = None;
            let to = if slot > from { slot - 1 } else { slot };
            if to != from {
                move_screen(ed, from, to);
            }
        }
    } else if released {
        ed.thumb_drag = None;
    }
}

/// The status bar: last message, validation summary and preview timing.
pub fn status_bar(ed: &mut Editor, ui: &mut Ui) {
    egui::Panel::bottom("status").exact_size(24.0).show(ui, |ui| {
        ui.horizontal_centered(|ui| {
            if let Some(s) = &ed.status {
                let c = if s.error { ui.visuals().error_fg_color } else { ui.visuals().text_color() };
                ui.label(RichText::new(&s.text).color(c));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ed.doc.is_some() {
                    if let Some(o) = &ed.canvas.outline {
                        ui.label(RichText::new(format!("Preview {}\u{d7}{} in {:.0} ms", o.width, o.height, ed.last_render_ms)).weak());
                    }
                    let (e, w) = ed.issue_counts();
                    let w = w + ed.canvas.outline.as_ref().map_or(0, |o| o.notes.len());
                    let text = match (e, w) {
                        (0, 0) => "No problems".to_string(),
                        _ => format!("{e} error{}, {w} warning{}", if e == 1 { "" } else { "s" }, if w == 1 { "" } else { "s" }),
                    };
                    let color = if e > 0 {
                        ui.visuals().error_fg_color
                    } else if w > 0 {
                        ui.visuals().warn_fg_color
                    } else {
                        ui.visuals().weak_text_color()
                    };
                    if ui.add(egui::Button::new(RichText::new(text).color(color)).frame(false)).clicked() {
                        ed.show_issues = !ed.show_issues;
                    }
                    if ed.doc.as_ref().is_some_and(|d| d.is_dirty()) {
                        ui.label(RichText::new("Unsaved changes").weak());
                    }
                }
            });
        });
    });
}

/// The screen shown when no project is open.
pub fn welcome(ed: &mut Editor, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    ui.vertical_centered(|ui| {
        ui.add_space(ui.available_height() * 0.2);
        let lockup = ed.brand(&ctx).lockup(ui.visuals());
        let (id, size) = (lockup.id(), lockup.resolution_vec2());
        ui.add(egui::Image::new((id, size * (360.0 / size.x))).alt_text("Shotsmith"));
        ui.add_space(12.0);
        ui.label(RichText::new("Compose App Store and Google Play screenshots.").size(15.0));
        ui.add_space(16.0);
        let primary = crate::theme::primary(ui.visuals());
        let new = egui::Button::new(RichText::new("New project\u{2026}").color(egui::Color32::WHITE)).fill(primary);
        if ui.add(new).clicked() {
            ed.request(Action::New, &ctx);
        }
        if ui.button("Open project\u{2026}").clicked() {
            ed.request(Action::Open(None), &ctx);
        }
        if !ed.recent.is_empty() {
            ui.add_space(16.0);
            ui.label(RichText::new("Recent").strong());
            for r in ed.recent.clone() {
                if ui.link(r.display().to_string()).clicked() {
                    ed.request(Action::Open(Some(r)), &ctx);
                }
            }
        }
        ui.add_space(16.0);
        ui.label(RichText::new("You can also drop a project file or screenshots here.").weak());
    });
}

/// The validation findings.
pub fn issues_window(ed: &mut Editor, ctx: &egui::Context) {
    let mut open = ed.show_issues;
    egui::Window::new("Problems")
        .open(&mut open)
        .pivot(egui::Align2::CENTER_TOP)
        .default_pos(ctx.content_rect().center_top() + egui::vec2(0.0, 72.0))
        .default_width(480.0)
        .show(ctx, |ui| {
            let notes = ed.canvas.outline.as_ref().map(|o| o.notes.clone()).unwrap_or_default();
            if ed.issues.is_empty() && notes.is_empty() {
                ui.label("No problems.");
            }
            egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                for i in &ed.issues {
                    let c = if i.severity == Severity::Error { ui.visuals().error_fg_color } else { ui.visuals().warn_fg_color };
                    ui.label(RichText::new(i.to_string()).color(c));
                }
                if !notes.is_empty() {
                    ui.label(RichText::new("In this preview").strong());
                    for n in &notes {
                        ui.label(RichText::new(n).color(ui.visuals().warn_fg_color));
                    }
                }
            });
        });
    ed.show_issues = open;
}

/// Work to do after a modal closes, once the modal's borrows end.
type Then = Box<dyn FnOnce(&mut Editor)>;

/// The modal dialogs.
pub fn modals(ed: &mut Editor, ctx: &egui::Context) {
    let Some(modal) = ed.modal.take() else { return };
    let mut keep = true;
    let mut next: Option<Then> = None;
    match modal {
        Modal::NewProject { mut name, mut samples } => {
            egui::Modal::new(egui::Id::unique("new-project")).show(ctx, |ui| {
                ui.heading("New project");
                crate::widgets::form(ui, "new", |ui| {
                    crate::widgets::text(ui, "Project name", &mut name);
                    crate::widgets::check(ui, "Include example screens", &mut samples);
                });
                ui.label(RichText::new("Next, choose an empty folder for the project.").weak());
                ui.horizontal(|ui| {
                    if ui.button("Choose folder and create\u{2026}").clicked() {
                        let (n, s) = (name.clone(), samples);
                        next = Some(Box::new(move |ed: &mut Editor| {
                            if let Some(dir) = ed.dialogs.pick_folder("Folder for the new project", None) {
                                ed.create(&dir, &n, s);
                            }
                        }));
                        keep = false;
                    }
                    if ui.button("Cancel").clicked() {
                        keep = false;
                    }
                });
            });
            if keep {
                ed.modal = Some(Modal::NewProject { name, samples });
            }
        }
        Modal::Confirm(action) => {
            egui::Modal::new(egui::Id::unique("confirm")).show(ctx, |ui| {
                ui.heading("Save changes?");
                ui.label("The project has unsaved changes.");
                ui.horizontal(|ui| {
                    if ui.button("Save").clicked() {
                        let a = action.clone();
                        let c = ctx.clone();
                        next = Some(Box::new(move |ed: &mut Editor| {
                            if ed.save() {
                                ed.perform(a, &c);
                            }
                        }));
                        keep = false;
                    }
                    if ui.button("Don\u{2019}t save").clicked() {
                        let a = action.clone();
                        let c = ctx.clone();
                        next = Some(Box::new(move |ed: &mut Editor| {
                            if let Some(d) = &ed.doc {
                                d.discard_autosave();
                            }
                            if let Some(d) = ed.doc.as_mut() {
                                // Forget the edits so the next action does not ask again.
                                d.revert();
                            }
                            ed.perform(a, &c);
                        }));
                        keep = false;
                    }
                    if ui.button("Cancel").clicked() {
                        keep = false;
                    }
                });
            });
            if keep {
                ed.modal = Some(Modal::Confirm(action));
            }
        }
        Modal::Recover(project) => {
            egui::Modal::new(egui::Id::unique("recover")).show(ctx, |ui| {
                ui.heading("Restore unsaved changes?");
                ui.label("Shotsmith found changes to this project that were never saved, probably because it closed unexpectedly.");
                ui.horizontal(|ui| {
                    if ui.button("Restore").clicked() {
                        let p = (*project).clone();
                        next = Some(Box::new(move |ed: &mut Editor| {
                            if let Some(d) = ed.doc.as_mut() {
                                d.recover(p);
                            }
                            ed.say("Restored unsaved changes");
                        }));
                        keep = false;
                    }
                    if ui.button("Discard them").clicked() {
                        next = Some(Box::new(|ed: &mut Editor| {
                            if let Some(d) = &ed.doc {
                                d.discard_autosave();
                            }
                        }));
                        keep = false;
                    }
                });
            });
            if keep {
                ed.modal = Some(Modal::Recover(project));
            }
        }
        Modal::About => {
            let r = egui::Modal::new(egui::Id::unique("about")).show(ctx, |ui| {
                ui.heading("Shotsmith");
                ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
                ui.label("Compose App Store and Google Play screenshots.");
                ui.hyperlink_to("Weird Brains", "https://weirdbrains.com");
                ui.label("BSD-3-Clause. The bundled Inter font is under the SIL Open Font License.");
                if ui.button("Close").clicked() {
                    keep = false;
                }
            });
            if r.should_close() {
                keep = false;
            }
            if keep {
                ed.modal = Some(Modal::About);
            }
        }
    }
    if let Some(f) = next {
        f(ed);
    }
}
