//! The recommended fonts window: downloads font packs for scripts the bundled font does not cover, only
//! when asked (see `shotsmith_core::fonts`).

use std::sync::Arc;
use std::thread::JoinHandle;

use egui::RichText;
use shotsmith_core::fonts::{self, Curl, Fetcher, Installed, Pack};

use crate::app::Editor;

struct Running {
    label: &'static str,
    handle: JoinHandle<Result<Installed, String>>,
}

/// State of the fonts window.
pub struct FontsWindow {
    /// Whether the window is showing.
    pub open: bool,
    /// Where downloads come from. Tests replace it.
    pub fetcher: Arc<dyn Fetcher>,
    /// The packs on offer.
    pub packs: &'static [Pack],
    /// Run downloads on the calling thread (tests).
    pub inline: bool,
    running: Option<Running>,
    /// The outcome of the last download.
    pub last: Option<Result<String, String>>,
}

impl Default for FontsWindow {
    fn default() -> Self {
        FontsWindow { open: false, fetcher: Arc::new(Curl), packs: fonts::PACKS, inline: false, running: None, last: None }
    }
}

impl FontsWindow {
    /// A closed window that keeps `inline` and the fetcher of `old` (a project was opened).
    pub fn reopened(old: &FontsWindow) -> Self {
        FontsWindow { fetcher: Arc::clone(&old.fetcher), packs: old.packs, inline: old.inline, ..FontsWindow::default() }
    }

    /// True while a download runs.
    pub fn running(&self) -> bool {
        self.running.is_some()
    }
}

/// Draws the window when it is open and collects a finished download.
pub fn window(ed: &mut Editor, ctx: &egui::Context) {
    poll(ed);
    if !ed.fonts_window.open {
        return;
    }
    let mut open = true;
    let mut download: Option<&'static Pack> = None;
    let Some(doc) = ed.doc.as_ref() else { return };
    let needed = fonts::scripts_needed(&doc.project);
    let dir = doc.dir().to_path_buf();
    let busy = ed.fonts_window.running.as_ref().map(|r| r.label);
    egui::Window::new("Recommended fonts")
        .open(&mut open)
        .pivot(egui::Align2::CENTER_TOP)
        .default_pos(ctx.content_rect().center_top() + egui::vec2(0.0, 72.0))
        .default_width(520.0)
        .show(ctx, |ui| {
            ui.label("The bundled font covers Latin, Greek and Cyrillic. For other scripts, download a font into this project.");
            ui.label(
                RichText::new(
                    "Nothing is downloaded until you press Download. The fonts are Noto Sans under the SIL Open Font License 1.1; each file is checked against a pinned checksum, and the license, source and checksums are saved in assets/fonts/NOTICE.md.",
                )
                .weak()
                .small(),
            );
            ui.separator();
            egui::Grid::new("font-packs").striped(true).num_columns(3).show(ui, |ui| {
                for p in ed.fonts_window.packs {
                    let scripts: Vec<&str> = p.scripts.iter().map(|s| s.name()).collect();
                    ui.label(format!("{} ({})", p.family, scripts.join(", ")));
                    let have = p.installed(&dir);
                    let wanted = p.scripts.iter().any(|s| needed.contains(s));
                    if have {
                        ui.label("Installed");
                    } else if wanted {
                        ui.label(RichText::new("Your text needs it").color(ui.visuals().warn_fg_color));
                    } else {
                        ui.label("");
                    }
                    if !have && ui.add_enabled(busy.is_none(), egui::Button::new(format!("Download {:.1} MB", p.download_bytes() as f64 / 1e6))).clicked() {
                        download = Some(p);
                    }
                    ui.end_row();
                }
            });
            if let Some(label) = busy {
                ui.label(format!("Downloading {label}\u{2026}"));
                ctx.request_repaint_after(std::time::Duration::from_millis(200));
            }
            match &ed.fonts_window.last {
                Some(Ok(m)) => {
                    ui.label(m);
                }
                Some(Err(e)) => {
                    ui.label(RichText::new(e).color(ui.visuals().error_fg_color));
                }
                None => {}
            }
        });
    ed.fonts_window.open = open;
    if let Some(p) = download {
        start(ed, p);
    }
}

fn start(ed: &mut Editor, pack: &'static Pack) {
    let Some(doc) = ed.doc.as_ref() else { return };
    let (dir, mut project, fetcher) = (doc.dir().to_path_buf(), doc.project.clone(), Arc::clone(&ed.fonts_window.fetcher));
    let mut work = move || fonts::install(&dir, &mut project, pack, fetcher.as_ref()).map_err(|e| e.to_string());
    let handle = if ed.fonts_window.inline {
        let r = work();
        std::thread::spawn(move || r)
    } else {
        std::thread::spawn(work)
    };
    ed.fonts_window.last = None;
    ed.fonts_window.running = Some(Running { label: pack.label, handle });
}

fn poll(ed: &mut Editor) {
    if !ed.fonts_window.running.as_ref().is_some_and(|r| r.handle.is_finished()) {
        return;
    }
    let r = ed.fonts_window.running.take().expect("running");
    let res = r.handle.join().unwrap_or_else(|_| Err("the download thread panicked".into()));
    match res {
        Ok(done) => {
            if let Some(doc) = ed.doc.as_mut() {
                for f in &done.fonts {
                    if !doc.project.fonts.contains(f) {
                        doc.project.fonts.push(f.clone());
                    }
                }
            }
            ed.say(format!("Added {}", r.label));
            ed.fonts_window.last = Some(Ok(format!("Added {} to the project's fonts.", r.label)));
        }
        Err(e) => {
            ed.complain(format!("Could not add {}: {e}", r.label));
            ed.fonts_window.last = Some(Err(e));
        }
    }
}
