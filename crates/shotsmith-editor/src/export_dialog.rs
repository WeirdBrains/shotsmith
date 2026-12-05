//! The export dialog. It calls the same planner and renderer as `shotsmith render`
//! (`shotsmith_core::export::plan` and `run`), so the files are identical to the command line's.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::JoinHandle;

use egui::RichText;
use shotsmith_core::Project;
use shotsmith_core::export::{self, ExportOptions};
use shotsmith_core::fastlane::Layout;
use shotsmith_core::sizes;

use crate::app::Editor;

struct Running {
    total: usize,
    done: Arc<AtomicUsize>,
    handle: JoinHandle<Result<export::Report, String>>,
    out: PathBuf,
}

/// A finished export: the number of files written, where, and the render notes.
pub type Finished = (usize, PathBuf, Vec<String>);

/// Export dialog state.
#[derive(Default)]
pub struct ExportDialog {
    /// Shown.
    pub open: bool,
    /// Selected size ids.
    pub sizes: BTreeSet<&'static str>,
    /// Selected locales.
    pub locales: BTreeSet<String>,
    /// Landscape.
    pub landscape: bool,
    /// Output directory.
    pub out: String,
    /// Write fastlane's folders (deliver and supply) instead of STORE/SIZE/LOCALE.
    pub fastlane: bool,
    /// Also store the size and landscape choice as the project's export defaults.
    pub save_defaults: bool,
    running: Option<Running>,
    /// Outcome of the last export.
    pub last: Option<Result<Finished, String>>,
    /// Run on the calling thread (tests).
    pub inline: bool,
}

impl ExportDialog {
    /// A closed dialog; `inline` runs exports on the calling thread.
    pub fn with_inline(inline: bool) -> Self {
        ExportDialog { inline, ..ExportDialog::default() }
    }

    /// Opens the dialog with the project's defaults.
    pub fn open_for(&mut self, p: &Project, dir: &Path) {
        if !self.open && self.running.is_none() {
            self.sizes = if p.export.sizes.is_empty() {
                sizes::defaults().map(|s| s.id).collect()
            } else {
                p.export.sizes.iter().filter_map(|s| sizes::find(s)).map(|s| s.id).collect()
            };
            self.locales = p.export_locales().into_iter().collect();
            self.landscape = p.export.landscape;
            if self.out.is_empty() {
                self.out = dir.join("out").display().to_string();
            }
            self.last = None;
        }
        self.open = true;
    }

    /// True while an export runs.
    pub fn running(&self) -> bool {
        self.running.is_some()
    }

    /// Starts the export. Errors (invalid project, nothing selected) are reported in `last`.
    pub fn start(&mut self, p: &Project, dir: &Path) {
        let issues = p.validate(Some(dir));
        if Project::has_errors(&issues) {
            self.last = Some(Err("The project has errors; open Problems in the status bar to see them.".into()));
            return;
        }
        let opts = ExportOptions {
            sizes: Some(self.sizes.iter().map(|s| s.to_string()).collect()),
            locales: Some(self.locales.iter().cloned().collect()),
            screens: None,
            landscape: Some(self.landscape),
            layout: if self.fastlane { Layout::Fastlane } else { Layout::Folders },
        };
        let jobs = match export::plan(p, &opts) {
            Ok(j) if j.is_empty() => {
                self.last = Some(Err("Nothing to export: no screen applies to the selected sizes.".into()));
                return;
            }
            Ok(j) => j,
            Err(e) => {
                self.last = Some(Err(e.to_string()));
                return;
            }
        };
        let out = PathBuf::from(self.out.trim());
        let done = Arc::new(AtomicUsize::new(0));
        let total = jobs.len();
        let (project, base, out2, counter) = (p.clone(), dir.to_path_buf(), out.clone(), Arc::clone(&done));
        let work = move || {
            let progress = move |_: &export::Job, _: &Path| {
                counter.fetch_add(1, Ordering::Relaxed);
            };
            let mut rep = export::run_report(&project, &base, &jobs, &out2, export::default_workers(), &progress).map_err(|e| e.to_string())?;
            // The store limits over the whole output folder: counts per device and locale, sizes, alpha.
            if let Ok(issues) = shotsmith_core::store::check_output(&out2) {
                rep.notes.extend(issues.iter().map(|i| i.message.clone()));
            }
            Ok(rep)
        };
        let handle = if self.inline {
            let r = work();
            std::thread::spawn(move || r)
        } else {
            std::thread::spawn(work)
        };
        self.last = None;
        self.running = Some(Running { total, done, handle, out });
    }

    /// Collects a finished export.
    pub fn poll(&mut self) {
        if self.running.as_ref().is_some_and(|r| r.handle.is_finished()) {
            let r = self.running.take().expect("running");
            let res = r.handle.join().unwrap_or_else(|_| Err("the export thread panicked".into()));
            self.last = Some(res.map(|rep| (rep.files.len(), r.out, rep.notes)));
        }
    }
}

/// Draws the export window.
pub fn window(ed: &mut Editor, ctx: &egui::Context) {
    ed.export.poll();
    if !ed.export.open {
        return;
    }
    let Some(doc) = ed.doc.as_mut() else { return };
    let mut open = true;
    let mut start = false;
    let mut browse = false;
    let locales = doc.project.export_locales();
    let x = &mut ed.export;
    egui::Window::new("Export")
        .open(&mut open)
        .pivot(egui::Align2::CENTER_TOP)
        .default_pos(ctx.content_rect().center_top() + egui::vec2(0.0, 72.0))
        .collapsible(false)
        .default_width(460.0)
        .show(ctx, |ui| {
            ui.label(RichText::new("Sizes").strong());
            egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                for z in sizes::CATALOG {
                    let mut on = x.sizes.contains(z.id);
                    let note = if z.opt_in { " (only screens that list it)" } else { "" };
                    if ui.checkbox(&mut on, format!("{} \u{b7} {} ({}\u{d7}{}){note}", z.store.dir(), z.label, z.width, z.height)).changed() {
                        if on {
                            x.sizes.insert(z.id);
                        } else {
                            x.sizes.remove(z.id);
                        }
                    }
                }
            });
            ui.label(RichText::new("Locales").strong());
            ui.horizontal_wrapped(|ui| {
                for l in &locales {
                    let mut on = x.locales.contains(l);
                    if ui.checkbox(&mut on, l).changed() {
                        if on {
                            x.locales.insert(l.clone());
                        } else {
                            x.locales.remove(l);
                        }
                    }
                }
            });
            ui.checkbox(&mut x.landscape, "Landscape (portrait sizes turned sideways)");
            ui.horizontal(|ui| {
                let l = ui.label("Output folder");
                ui.add(egui::TextEdit::singleline(&mut x.out).desired_width(260.0)).labelled_by(l.id);
                if ui.button("Choose\u{2026}").clicked() {
                    browse = true;
                }
            });
            ui.checkbox(&mut x.save_defaults, "Save these sizes as the project's defaults");
            ui.checkbox(&mut x.fastlane, "fastlane folders (deliver and supply)");
            let hint = if x.fastlane {
                "Files go to OUT/fastlane/screenshots/LOCALE and OUT/fastlane/metadata/android/LOCALE/images, as `shotsmith render --layout fastlane` writes them."
            } else {
                "Files go to OUT/STORE/SIZE/LOCALE/NN-SCREEN.png, exactly as `shotsmith render` writes them."
            };
            ui.label(RichText::new(hint).weak().small());
            ui.separator();
            if let Some(r) = &x.running {
                let done = r.done.load(Ordering::Relaxed);
                ui.add(egui::ProgressBar::new(done as f32 / r.total.max(1) as f32).text(format!("{done} of {}", r.total)));
                ctx.request_repaint_after(std::time::Duration::from_millis(100));
            } else {
                ui.horizontal(|ui| {
                    let ok = !x.sizes.is_empty() && !x.locales.is_empty() && !x.out.trim().is_empty();
                    if ui.add_enabled(ok, egui::Button::new("Export")).clicked() {
                        start = true;
                    }
                });
            }
            match &x.last {
                Some(Ok((n, out, notes))) => {
                    ui.label(format!("Wrote {n} images to {}", out.display()));
                    if !notes.is_empty() {
                        egui::ScrollArea::vertical().id_salt("export-notes").max_height(140.0).show(ui, |ui| {
                            for note in notes {
                                ui.label(RichText::new(note).color(ui.visuals().warn_fg_color).small());
                            }
                        });
                    }
                }
                Some(Err(e)) => {
                    ui.label(RichText::new(e).color(ui.visuals().error_fg_color));
                }
                None => {}
            }
        });
    if browse {
        let start_dir = Some(doc.dir().to_path_buf());
        if let Some(d) = ed.dialogs.pick_folder("Export to", start_dir.as_deref()) {
            ed.export.out = d.display().to_string();
        }
    }
    if start {
        let doc = ed.doc.as_mut().expect("doc");
        if ed.export.save_defaults {
            let ids: Vec<String> = sizes::CATALOG.iter().filter(|z| ed.export.sizes.contains(z.id)).map(|z| z.id.to_string()).collect();
            let defaults: Vec<String> = sizes::defaults().map(|d| d.id.to_string()).collect();
            doc.project.export.sizes = if ids == defaults { Vec::new() } else { ids };
            doc.project.export.landscape = ed.export.landscape;
        }
        let (p, dir) = (doc.project.clone(), doc.dir().to_path_buf());
        ed.export.start(&p, &dir);
    }
    if !open && !ed.export.running() {
        ed.export.open = false;
    }
}
