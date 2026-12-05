//! Background rendering of the canvas preview and the thumbnails with the core renderer.
//!
//! Two worker threads ("lanes") each take the newest request and render it with
//! [`Renderer::preview`], the export pipeline at a smaller scale, so the preview is exactly what export
//! writes. Requests replace queued ones, so a burst of edits renders only the latest state. Tests use
//! the inline mode, which renders on the calling thread.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Instant;

use shotsmith_core::layout::Outline;
use shotsmith_core::render::{Renderer, text_engine_for};
use shotsmith_core::sizes::SizeSpec;
use shotsmith_core::text::TextEngine;
use shotsmith_core::{Assets, Project};

/// What to render.
#[derive(Clone)]
pub struct Request {
    /// The project as it is now.
    pub project: Arc<Project>,
    /// Its directory.
    pub dir: PathBuf,
    /// Screen index.
    pub screen: usize,
    /// Store size.
    pub size: &'static SizeSpec,
    /// Locale.
    pub locale: String,
    /// Landscape.
    pub landscape: bool,
    /// Fraction of the export size.
    pub scale: f32,
    /// Identifies the inputs (see [`key`]).
    pub key: u64,
    /// Stamp of the asset files; a new stamp reloads the fonts.
    pub files: u64,
    /// A thumbnail rather than the canvas preview.
    pub thumb: bool,
}

/// A finished render.
pub struct Rendered {
    /// The request's key.
    pub key: u64,
    /// A thumbnail rather than the canvas preview.
    pub thumb: bool,
    /// Screen index.
    pub screen: usize,
    /// The image and its geometry, or the error message.
    pub result: Result<(egui::ColorImage, Outline), String>,
    /// How long it took.
    pub millis: f32,
}

/// A hash of everything that changes the rendered image of one screen, including the stamp of the asset
/// files (`files`), so edits made to them in other programs re-render.
#[allow(clippy::too_many_arguments)]
pub fn key(project: &Project, dir: &Path, files: u64, screen: usize, size: &SizeSpec, locale: &str, landscape: bool, scale: f32) -> u64 {
    let mut h = DefaultHasher::new();
    dir.hash(&mut h);
    files.hash(&mut h);
    // A panorama member's image depends on every member.
    let members = project.panorama_range(screen).unwrap_or(screen..(screen + 1).min(project.screens.len()));
    for s in project.screens.get(members).unwrap_or_default() {
        serde_json::to_string(s).unwrap_or_default().hash(&mut h);
    }
    serde_json::to_string(&project.template).unwrap_or_default().hash(&mut h);
    project.fonts.hash(&mut h);
    project.default_locale.hash(&mut h);
    size.id.hash(&mut h);
    locale.hash(&mut h);
    landscape.hash(&mut h);
    scale.to_bits().hash(&mut h);
    h.finish()
}

/// Per-thread renderer state: the asset cache and the font engine, kept across requests.
#[derive(Default)]
pub struct RenderState {
    assets: Option<Arc<Assets>>,
    fonts: Option<(Vec<String>, u64)>,
    engine: Option<TextEngine>,
}

impl RenderState {
    /// Forgets cached images and fonts (for example after files changed on disk).
    pub fn reset(&mut self) {
        *self = RenderState::default();
    }

    /// Renders one request.
    pub fn render(&mut self, r: &Request) -> Rendered {
        let t0 = Instant::now();
        let result = self.render_inner(r);
        Rendered { key: r.key, thumb: r.thumb, screen: r.screen, result, millis: t0.elapsed().as_secs_f32() * 1000.0 }
    }

    fn render_inner(&mut self, r: &Request) -> Result<(egui::ColorImage, Outline), String> {
        if self.assets.as_ref().is_none_or(|a| a.base() != r.dir) {
            self.reset();
            self.assets = Some(Arc::new(Assets::new(&r.dir)));
        }
        let assets = Arc::clone(self.assets.as_ref().expect("assets"));
        let fonts = (r.project.fonts.clone(), r.files);
        if self.fonts.as_ref() != Some(&fonts) || self.engine.is_none() {
            self.engine = None;
            self.engine = Some(text_engine_for(&r.project, &assets).map_err(|e| e.to_string())?);
            self.fonts = Some(fonts);
        }
        let screen = r.project.screens.get(r.screen).ok_or("no such screen")?;
        let engine = self.engine.take().expect("engine");
        let mut renderer = Renderer::with_text_engine(&r.project, assets, engine);
        let out = renderer.preview(screen, r.size, &r.locale, r.landscape, r.scale);
        self.engine = Some(renderer.into_text_engine());
        let (img, outline) = out.map_err(|e| e.to_string())?;
        let color = egui::ColorImage::from_rgb([img.width() as usize, img.height() as usize], img.as_raw());
        Ok((color, outline))
    }
}

struct Mailbox {
    queue: Mutex<(Vec<Request>, bool)>,
    ready: Condvar,
}

/// One worker thread with a replaceable queue.
struct Lane {
    mailbox: Arc<Mailbox>,
    results: Receiver<Rendered>,
}

impl Lane {
    fn spawn(name: &str, repaint: Arc<dyn Fn() + Send + Sync>) -> Lane {
        let mailbox = Arc::new(Mailbox { queue: Mutex::new((Vec::new(), false)), ready: Condvar::new() });
        let (tx, results): (Sender<Rendered>, _) = channel();
        let mb = Arc::clone(&mailbox);
        std::thread::Builder::new()
            .name(name.to_string())
            .spawn(move || {
                let mut state = RenderState::default();
                loop {
                    let req = {
                        let mut q = mb.queue.lock().expect("queue");
                        while q.0.is_empty() && !q.1 {
                            q = mb.ready.wait(q).expect("queue");
                        }
                        if q.1 {
                            return;
                        }
                        q.0.remove(0)
                    };
                    if tx.send(state.render(&req)).is_err() {
                        return;
                    }
                    repaint();
                }
            })
            .expect("spawn render thread");
        Lane { mailbox, results }
    }

    fn replace(&self, reqs: Vec<Request>) {
        self.mailbox.queue.lock().expect("queue").0 = reqs;
        self.mailbox.ready.notify_one();
    }
}

impl Drop for Lane {
    fn drop(&mut self) {
        self.mailbox.queue.lock().expect("queue").1 = true;
        self.mailbox.ready.notify_one();
    }
}

/// Renders previews and thumbnails, in the background or inline.
pub struct Previewer {
    lanes: Option<(Lane, Lane)>,
    inline: RenderState,
    done: Vec<Rendered>,
}

impl Previewer {
    /// Background rendering; `repaint` is called when a result is ready.
    pub fn threaded(repaint: Arc<dyn Fn() + Send + Sync>) -> Previewer {
        let lanes = (Lane::spawn("shotsmith-preview", Arc::clone(&repaint)), Lane::spawn("shotsmith-thumbs", repaint));
        Previewer { lanes: Some(lanes), inline: RenderState::default(), done: Vec::new() }
    }

    /// Rendering on the calling thread, for tests.
    pub fn inline() -> Previewer {
        Previewer { lanes: None, inline: RenderState::default(), done: Vec::new() }
    }

    /// Asks for the canvas preview, replacing any queued one.
    pub fn preview(&mut self, r: Request) {
        match &self.lanes {
            Some((p, _)) => p.replace(vec![r]),
            None => {
                let out = self.inline.render(&r);
                self.done.push(out);
            }
        }
    }

    /// Asks for thumbnails, replacing any queued ones.
    pub fn thumbnails(&mut self, rs: Vec<Request>) {
        match &self.lanes {
            Some((_, t)) => t.replace(rs),
            None => {
                for r in rs {
                    let out = self.inline.render(&r);
                    self.done.push(out);
                }
            }
        }
    }

    /// Finished renders since the last call.
    pub fn poll(&mut self) -> Vec<Rendered> {
        let mut out = std::mem::take(&mut self.done);
        if let Some((p, t)) = &self.lanes {
            out.extend(p.results.try_iter());
            out.extend(t.results.try_iter());
        }
        out
    }
}
