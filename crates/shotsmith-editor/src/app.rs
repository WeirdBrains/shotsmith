//! The editor's state and frame loop. Everything that changes the project goes through
//! `shotsmith_core::edit` and friends; this file wires them to the UI.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use egui::{Key, KeyboardShortcut, Modifiers, TextureHandle, TextureOptions};
use shotsmith_core::document::Document;
use shotsmith_core::edit::{self, Element, Scope};
use shotsmith_core::history::History;
use shotsmith_core::project::{Issue, Project, Severity};
use shotsmith_core::sizes::{self, SizeSpec};

use crate::canvas::CanvasView;
use crate::chrome::Chrome;
use crate::dialogs::Dialogs;
use crate::export_dialog::ExportDialog;
use crate::pick::Pick;
use crate::preview::{self, Previewer, Request};

/// How often unsaved work is written to the autosave file.
pub const AUTOSAVE_EVERY: Duration = Duration::from_secs(30);
/// How often asset files are checked for changes made in other programs.
pub const FILE_CHECK_EVERY: Duration = Duration::from_secs(1);
/// Height of a thumbnail in points.
pub const THUMB_HEIGHT: f32 = 104.0;
const MAX_RECENT: usize = 8;

/// Something that would discard unsaved changes, so it asks first.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    /// Show the new-project dialog.
    New,
    /// Open a project (ask for one when `None`).
    Open(Option<PathBuf>),
    /// Close the window.
    Quit,
}

/// A modal dialog.
pub enum Modal {
    /// New project: name and whether to include the sample screens.
    NewProject {
        /// Project name.
        name: String,
        /// Include the example screens.
        samples: bool,
    },
    /// Unsaved changes: save, discard or cancel before the action.
    Confirm(Action),
    /// Autosaved work was found when opening.
    Recover(Box<Project>),
    /// Version and license.
    About,
}

/// A message in the status bar.
pub struct Status {
    /// The text.
    pub text: String,
    /// Shown in the error color.
    pub error: bool,
    /// When it was set.
    pub at: Instant,
}

/// A cached thumbnail.
pub struct Thumb {
    /// Inputs it was rendered from.
    pub key: u64,
    /// The texture, or the error.
    pub texture: Result<TextureHandle, String>,
}

/// Construction options.
pub struct Options {
    /// Render on the UI thread (tests) instead of worker threads.
    pub inline_render: bool,
    /// File dialogs.
    pub dialogs: Box<dyn Dialogs>,
    /// Window chrome style.
    pub chrome: Chrome,
    /// Recently opened projects.
    pub recent: Vec<PathBuf>,
}

/// The editor.
pub struct Editor {
    /// The open project, if any.
    pub doc: Option<Document>,
    /// Undo and redo.
    pub history: History,
    committed: Option<Project>,
    /// Index of the current screen.
    pub screen: usize,
    /// Size shown on the canvas.
    pub size: &'static SizeSpec,
    /// Landscape preview.
    pub landscape: bool,
    /// Locale shown on the canvas.
    pub locale: String,
    /// Selected layer.
    pub selection: Element,
    /// Where style edits go.
    pub scope: Scope,
    pub(crate) previewer: Previewer,
    inline_render: bool,
    /// Canvas state.
    pub canvas: CanvasView,
    /// Thumbnails by screen index.
    pub thumbs: HashMap<usize, Thumb>,
    thumbs_requested: Vec<u64>,
    /// The thumbnail being dragged to a new position.
    pub thumb_drag: Option<usize>,
    /// Export dialog.
    pub export: ExportDialog,
    /// Validation findings for the current project.
    pub issues: Vec<Issue>,
    issues_for: Option<Project>,
    /// Show the issues window.
    pub show_issues: bool,
    /// Font families available to text styles.
    pub families: Vec<String>,
    families_for: Option<Vec<String>>,
    /// Status bar message.
    pub status: Option<Status>,
    /// Open modal.
    pub modal: Option<Modal>,
    /// Recent project files, newest first.
    pub recent: Vec<PathBuf>,
    last_autosave: Instant,
    /// File dialogs.
    pub dialogs: Box<dyn Dialogs>,
    /// Window chrome.
    pub chrome: Chrome,
    allow_close: bool,
    /// Text of the "add locale" field.
    pub new_locale: String,
    /// Last preview render time in milliseconds.
    pub last_render_ms: f32,
    /// The window for placing a frame image's screen area.
    pub frame_window: crate::frame_window::FrameWindow,
    /// The translations window.
    pub text_window: crate::text_window::TextWindow,
    /// The recommended fonts window.
    pub fonts_window: crate::fonts_window::FontsWindow,
    /// The item Delete or Backspace removes (see [`crate::pick`]).
    pub picker: crate::pick::Picker,
    /// Stamp of the project's asset files (see [`shotsmith_core::assets::stamp`]); part of every render key,
    /// so a screenshot, frame or font edited in another program shows up without reopening the project.
    pub files: u64,
    files_checked: Option<Instant>,
    /// The chosen theme (dark unless the user picks another).
    pub theme: egui::ThemePreference,
    brand: Option<crate::theme::BrandImages>,
    themed: bool,
}

fn default_size() -> &'static SizeSpec {
    sizes::defaults().next().unwrap_or(&sizes::CATALOG[0])
}

impl Editor {
    /// A new editor with no project open.
    pub fn new(ctx: &egui::Context, opts: Options) -> Editor {
        let previewer = if opts.inline_render {
            Previewer::inline()
        } else {
            let c = ctx.clone();
            Previewer::threaded(Arc::new(move || c.request_repaint()))
        };
        Editor {
            doc: None,
            history: History::default(),
            committed: None,
            screen: 0,
            size: default_size(),
            landscape: false,
            locale: "en".into(),
            selection: Element::Shot,
            scope: Scope::AllScreens,
            previewer,
            inline_render: opts.inline_render,
            canvas: CanvasView::default(),
            thumbs: HashMap::new(),
            thumbs_requested: Vec::new(),
            thumb_drag: None,
            export: ExportDialog::default(),
            issues: Vec::new(),
            issues_for: None,
            show_issues: false,
            families: vec![shotsmith_core::text::DEFAULT_FAMILY.to_string()],
            families_for: None,
            status: None,
            modal: None,
            recent: opts.recent,
            last_autosave: Instant::now(),
            dialogs: opts.dialogs,
            chrome: opts.chrome,
            allow_close: false,
            new_locale: String::new(),
            last_render_ms: 0.0,
            frame_window: Default::default(),
            text_window: Default::default(),
            fonts_window: Default::default(),
            picker: Default::default(),
            files: 0,
            files_checked: None,
            theme: egui::ThemePreference::Dark,
            brand: None,
            themed: false,
        }
    }

    /// Switches the theme (stored with the window settings).
    pub fn set_theme(&mut self, ctx: &egui::Context, theme: egui::ThemePreference) {
        self.theme = theme;
        ctx.set_theme(theme);
    }

    /// The brand images, decoded on first use.
    pub fn brand(&mut self, ctx: &egui::Context) -> &crate::theme::BrandImages {
        self.brand.get_or_insert_with(|| crate::theme::BrandImages::load(ctx))
    }

    /// The project, if one is open.
    pub fn project(&self) -> Option<&Project> {
        self.doc.as_ref().map(|d| &d.project)
    }

    /// Sets the status bar message.
    pub fn say(&mut self, text: impl Into<String>) {
        self.status = Some(Status { text: text.into(), error: false, at: Instant::now() });
    }

    /// Sets an error message in the status bar.
    pub fn complain(&mut self, text: impl Into<String>) {
        self.status = Some(Status { text: text.into(), error: true, at: Instant::now() });
    }

    // ----- documents -----

    /// Asks before discarding unsaved changes, then performs `action`.
    pub fn request(&mut self, action: Action, ctx: &egui::Context) {
        if self.doc.as_ref().is_some_and(Document::is_dirty) {
            self.modal = Some(Modal::Confirm(action));
        } else {
            self.perform(action, ctx);
        }
    }

    /// Performs `action` without asking.
    pub fn perform(&mut self, action: Action, ctx: &egui::Context) {
        match action {
            Action::New => {
                let name = self.project().map(|_| "Untitled".to_string()).unwrap_or_else(|| "My App".into());
                self.modal = Some(Modal::NewProject { name, samples: true });
            }
            Action::Open(path) => {
                let path = path.or_else(|| self.dialogs.open_project());
                if let Some(p) = path {
                    self.open(&p);
                }
            }
            Action::Quit => {
                self.allow_close = true;
                if let Some(d) = &self.doc {
                    d.discard_autosave();
                }
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }

    /// Opens a project file or directory.
    pub fn open(&mut self, path: &Path) {
        match Document::open(path) {
            Ok(doc) => {
                let recover = doc.recoverable();
                self.set_document(doc);
                if let Some(p) = recover {
                    self.modal = Some(Modal::Recover(Box::new(p)));
                }
            }
            Err(e) => self.complain(format!("Could not open {}: {e}", path.display())),
        }
    }

    /// Creates a project in `dir` and opens it.
    pub fn create(&mut self, dir: &Path, name: &str, samples: bool) {
        match Document::create(dir, name, samples) {
            Ok(doc) => self.set_document(doc),
            Err(e) => self.complain(format!("Could not create the project: {e}")),
        }
    }

    fn set_document(&mut self, doc: Document) {
        let file = doc.file().to_path_buf();
        self.recent.retain(|p| p != &file);
        self.recent.insert(0, file.clone());
        self.recent.truncate(MAX_RECENT);
        let p = &doc.project;
        self.locale = p.default_locale.clone();
        self.size = p.export.sizes.iter().find_map(|s| sizes::find(s)).unwrap_or_else(default_size);
        self.landscape = p.export.landscape && !self.size.landscape_only;
        self.committed = Some(p.clone());
        self.doc = Some(doc);
        self.history.clear();
        self.screen = 0;
        self.selection = Element::Shot;
        self.picker = Default::default();
        self.thumbs.clear();
        self.thumbs_requested.clear();
        self.canvas.reset();
        self.issues_for = None;
        self.families_for = None;
        self.files_checked = None;
        self.frame_window = Default::default();
        self.text_window.open = false;
        self.fonts_window = crate::fonts_window::FontsWindow::reopened(&self.fonts_window);
        self.export = ExportDialog::with_inline(self.export.inline);
        self.say(format!("Opened {}", short_name(&file)));
    }

    /// Saves, asking for a file name if needed. Returns true on success.
    pub fn save(&mut self) -> bool {
        let Some(doc) = self.doc.as_mut() else { return false };
        match doc.save() {
            Ok(()) => {
                let f = short_name(doc.file());
                self.say(format!("Saved {f}"));
                true
            }
            Err(e) => {
                self.complain(format!("Could not save: {e}"));
                false
            }
        }
    }

    /// Saves to a new file chosen in a dialog. Returns true on success.
    pub fn save_as(&mut self) -> bool {
        let Some(start) = self.doc.as_ref().map(|d| d.dir().to_path_buf()) else { return false };
        let Some(file) = self.dialogs.save_project(Some(&start)) else { return false };
        let doc = self.doc.as_mut().expect("doc");
        match doc.save_as(&file) {
            Ok(()) => {
                let f = doc.file().to_path_buf();
                self.recent.retain(|p| p != &f);
                self.recent.insert(0, f.clone());
                self.thumbs.clear();
                self.thumbs_requested.clear();
                self.canvas.reset();
                self.say(format!("Saved as {}", short_name(&f)));
                true
            }
            Err(e) => {
                self.complain(format!("Could not save: {e}"));
                false
            }
        }
    }

    // ----- undo -----

    /// Records the finished edit, if any, as one undo step.
    pub fn commit(&mut self) {
        let Some(doc) = &self.doc else { return };
        if self.committed.as_ref() != Some(&doc.project)
            && let Some(before) = self.committed.replace(doc.project.clone())
        {
            self.history.record(before);
        }
    }

    /// Undoes the last edit.
    pub fn undo(&mut self) {
        self.commit();
        if let Some(doc) = self.doc.as_mut()
            && self.history.undo(&mut doc.project)
        {
            self.committed = Some(doc.project.clone());
            self.picker.removed();
            self.clamp();
        }
    }

    /// Redoes the last undone edit.
    pub fn redo(&mut self) {
        self.commit();
        if let Some(doc) = self.doc.as_mut()
            && self.history.redo(&mut doc.project)
        {
            self.committed = Some(doc.project.clone());
            self.picker.removed();
            self.clamp();
        }
    }

    fn clamp(&mut self) {
        let n = self.project().map_or(0, |p| p.screens.len());
        self.screen = self.screen.min(n.saturating_sub(1));
        if let Some(p) = self.project() {
            let locales = p.export_locales();
            if !locales.contains(&self.locale) {
                self.locale = p.default_locale.clone();
            }
        }
        if self.size.landscape_only {
            self.landscape = false;
        }
    }

    // ----- screens and files -----

    /// Removes the current screen (the strip's Remove button, or Delete or Backspace with the strip
    /// picked). The strip stays picked, so the next key press removes the screen that became current.
    pub fn remove_screen(&mut self) {
        let i = self.screen;
        if let Some(d) = self.doc.as_mut()
            && i < d.project.screens.len()
        {
            edit::remove_screen(&mut d.project, i);
        }
        self.picker.delete = false;
        self.clamp();
    }

    /// Copies files into the project and adds a screen for each image after the current one.
    pub fn add_screens(&mut self, files: &[PathBuf]) {
        let Some(doc) = self.doc.as_mut() else {
            self.complain("Open or create a project first");
            return;
        };
        let mut added = 0;
        let mut errors = Vec::new();
        for f in files {
            if !is_image(f) {
                errors.push(format!("{} is not a PNG or JPEG image", f.display()));
                continue;
            }
            match doc.import(f, "assets") {
                Ok(rel) => {
                    let after = (!doc.project.screens.is_empty()).then_some(self.screen);
                    self.screen = edit::add_screen(&mut doc.project, &rel, after);
                    added += 1;
                }
                Err(e) => errors.push(e.to_string()),
            }
        }
        if let Some(e) = errors.first() {
            self.complain(e.clone());
        } else if added > 0 {
            self.say(format!("Added {added} screen{}", if added == 1 { "" } else { "s" }));
        }
        self.commit();
    }

    /// Imports one image and returns its project-relative path.
    pub fn import_image(&mut self, f: &Path) -> Option<String> {
        self.import_image_to(f, "assets")
    }

    /// Imports an image into `subdir` of the project (see [`Editor::import_image`]).
    pub fn import_image_to(&mut self, f: &Path, subdir: &str) -> Option<String> {
        let doc = self.doc.as_ref()?;
        if !is_image(f) {
            self.complain(format!("{} is not a PNG or JPEG image", f.display()));
            return None;
        }
        match doc.import(f, subdir) {
            Ok(rel) => Some(rel),
            Err(e) => {
                self.complain(e.to_string());
                None
            }
        }
    }

    /// Decodes a project image (for example a frame image), reporting failures in the status bar.
    pub fn load_image(&mut self, rel: &str) -> Option<Arc<image::RgbaImage>> {
        let dir = self.doc.as_ref()?.dir().to_path_buf();
        match shotsmith_core::Assets::new(dir).image(rel) {
            Ok(img) => Some(img),
            Err(e) => {
                self.complain(e.to_string());
                None
            }
        }
    }

    /// The effective screenshot style of the current screen.
    pub fn current_shot_style(&self) -> Option<shotsmith_core::project::ShotStyle> {
        let p = self.project()?;
        p.screens.get(self.screen).map(|s| s.shot_style(&p.template))
    }

    /// Changes the current screen's frame (in the template or on the screen, per the scope). `change`
    /// also gets the frame image's size when the frame has an image.
    pub fn edit_frame(&mut self, change: impl Fn(&mut shotsmith_core::project::Frame, Option<(f32, f32)>)) {
        let Some(mut st) = self.current_shot_style() else { return };
        let mut probe = st.frame.clone();
        change(&mut probe, None);
        let size = probe.path.clone().and_then(|p| self.load_image(&p)).map(|img| (img.width() as f32, img.height() as f32));
        change(&mut st.frame, size);
        let (i, scope) = (self.screen, self.scope);
        if let Some(d) = self.doc.as_mut() {
            shotsmith_core::edit::set_shot_style(&mut d.project, i, scope, &st);
        }
    }

    /// Handles files dropped on the window: a project file opens; images become new screens.
    pub fn handle_dropped(&mut self, files: Vec<PathBuf>, ctx: &egui::Context) {
        if let Some(proj) = files.iter().find(|f| f.extension().is_some_and(|e| e == "json") || f.is_dir()) {
            self.request(Action::Open(Some(proj.clone())), ctx);
            return;
        }
        if !files.is_empty() {
            self.add_screens(&files);
        }
    }

    /// Opens the export dialog.
    pub fn open_export(&mut self) {
        if let Some(doc) = &self.doc {
            self.export.open_for(&doc.project, doc.dir());
        }
    }

    // ----- frame -----

    /// Draws one frame.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if !self.themed {
            crate::theme::install(&ctx, self.theme);
            self.themed = true;
        }
        self.receive(&ctx);
        crate::chrome::resize_edges(&ctx, &self.chrome);
        self.shortcuts(&ctx);
        let dropped: Vec<PathBuf> = ctx.input(|i| i.raw.dropped_files.iter().map(|f| f.path().to_path_buf()).collect());
        if !dropped.is_empty() {
            self.handle_dropped(dropped, &ctx);
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close && self.doc.as_ref().is_some_and(Document::is_dirty) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.modal = Some(Modal::Confirm(Action::Quit));
        }

        crate::chrome::title_bar(self, ui);
        if self.doc.is_some() {
            crate::panels::toolbar(self, ui);
        }
        crate::panels::status_bar(self, ui);
        if self.doc.is_some() {
            crate::panels::thumbnails(self, ui);
            crate::panels::layers(self, ui);
            egui::Panel::right("inspector").resizable(true).default_size(330.0).min_size(260.0).show(ui, |ui| crate::inspector::inspector(self, ui));
            egui::CentralPanel::no_frame().show(ui, |ui| crate::canvas::canvas(self, ui));
        } else {
            egui::CentralPanel::default().show(ui, |ui| crate::panels::welcome(self, ui));
        }
        crate::panels::modals(self, &ctx);
        crate::export_dialog::window(self, &ctx);
        crate::frame_window::window(self, &ctx);
        crate::text_window::window(self, &ctx);
        crate::fonts_window::window(self, &ctx);
        crate::panels::issues_window(self, &ctx);
        self.picker.end(&ctx);

        self.clamp();
        let busy = ctx.input(|i| i.pointer.any_down()) || ctx.egui_wants_keyboard_input();
        if !busy {
            self.commit();
        }
        self.check_files();
        self.refresh_derived();
        self.schedule(&ctx);
        if let Some(d) = &self.doc
            && self.last_autosave.elapsed() >= AUTOSAVE_EVERY
        {
            self.last_autosave = Instant::now();
            if let Err(e) = d.autosave() {
                self.complain(format!("Autosave failed: {e}"));
            }
        }
        ctx.request_repaint_after(if self.doc.is_some() { FILE_CHECK_EVERY } else { AUTOSAVE_EVERY });
    }

    /// Notices asset files that changed on disk (polled, at most every [`FILE_CHECK_EVERY`]). A change
    /// re-renders the preview and thumbnails, reloads fonts and re-runs validation.
    pub fn check_files(&mut self) {
        let Some(doc) = &self.doc else { return };
        if self.files_checked.is_some_and(|t| t.elapsed() < FILE_CHECK_EVERY) {
            return;
        }
        self.files_checked = Some(Instant::now());
        let stamp = shotsmith_core::assets::stamp(doc.dir(), &doc.project.asset_paths());
        if stamp != self.files {
            self.files = stamp;
            self.families_for = None;
            self.issues_for = None;
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let sc = |m: Modifiers, k: Key| KeyboardShortcut::new(m, k);
        let cmd = Modifiers::COMMAND;
        let cmd_shift = Modifiers::COMMAND | Modifiers::SHIFT;
        let typing = ctx.egui_wants_keyboard_input();
        let pressed = |s: KeyboardShortcut| ctx.input_mut(|i| i.consume_shortcut(&s));
        if pressed(sc(cmd_shift, Key::S)) {
            self.save_as();
        } else if pressed(sc(cmd, Key::S)) {
            self.save();
        }
        if pressed(sc(cmd, Key::O)) {
            self.request(Action::Open(None), ctx);
        }
        if pressed(sc(cmd, Key::N)) {
            self.request(Action::New, ctx);
        }
        if pressed(sc(cmd, Key::E)) {
            self.open_export();
        }
        if !typing {
            if pressed(sc(cmd_shift, Key::Z)) || pressed(sc(cmd, Key::Y)) {
                self.redo();
            } else if pressed(sc(cmd, Key::Z)) {
                self.undo();
            }
            if pressed(sc(cmd, Key::Num0)) {
                self.canvas.fit();
            }
        }
        // Delete or Backspace removes the picked item; list rows act on `picker.delete` as they draw.
        self.picker.begin(ctx, self.modal.is_some());
        if self.picker.delete && self.picker.is(&Pick::Screen) {
            self.remove_screen();
        }
    }

    fn receive(&mut self, ctx: &egui::Context) {
        for r in self.previewer.poll() {
            if r.thumb {
                let texture = r.result.map(|(img, _)| ctx.load_texture(format!("thumb-{}", r.screen), img, TextureOptions::LINEAR));
                self.thumbs.insert(r.screen, Thumb { key: r.key, texture });
            } else if r.key == self.canvas.requested_key {
                self.last_render_ms = r.millis;
                self.canvas.receive(ctx, r);
            }
        }
    }

    fn refresh_derived(&mut self) {
        let Some(doc) = &self.doc else { return };
        if self.issues_for.as_ref() != Some(&doc.project) {
            self.issues = doc.project.validate(Some(doc.dir()));
            self.issues_for = Some(doc.project.clone());
        }
        if self.families_for.as_ref() != Some(&doc.project.fonts) {
            let assets = shotsmith_core::Assets::new(doc.dir());
            self.families = match shotsmith_core::render::text_engine_for(&doc.project, &assets) {
                Ok(engine) => engine.families(),
                Err(_) => vec![shotsmith_core::text::DEFAULT_FAMILY.to_string()],
            };
            self.families_for = Some(doc.project.fonts.clone());
        }
    }

    /// Asks for whatever preview and thumbnails are out of date.
    fn schedule(&mut self, ctx: &egui::Context) {
        let Some(doc) = &self.doc else { return };
        let p = &doc.project;
        if p.screens.is_empty() {
            return;
        }
        let dir = doc.dir().to_path_buf();
        let mut shared: Option<Arc<Project>> = None;
        let mut arc = || Arc::clone(shared.get_or_insert_with(|| Arc::new(p.clone())));
        let scale = self.canvas.render_scale();
        let key = preview::key(p, &dir, self.files, self.screen, self.size, &self.locale, self.landscape, scale);
        if key != self.canvas.requested_key {
            self.canvas.requested_key = key;
            let req = Request {
                project: arc(),
                dir: dir.clone(),
                screen: self.screen,
                size: self.size,
                locale: self.locale.clone(),
                landscape: self.landscape,
                scale,
                key,
                files: self.files,
                thumb: false,
            };
            self.previewer.preview(req);
            if self.inline_render {
                ctx.request_repaint();
            }
        }
        let (_, eh) = self.size.dims(self.landscape);
        let tscale = quantize(THUMB_HEIGHT * ctx.pixels_per_point() / eh as f32);
        let keys: Vec<u64> =
            (0..p.screens.len()).map(|i| preview::key(p, &dir, self.files, i, self.size, &self.locale, self.landscape, tscale)).collect();
        if keys != self.thumbs_requested {
            let reqs: Vec<Request> = keys
                .iter()
                .enumerate()
                .filter(|(i, k)| self.thumbs.get(i).map(|t| t.key) != Some(**k))
                .map(|(i, k)| Request {
                    project: arc(),
                    dir: dir.clone(),
                    screen: i,
                    size: self.size,
                    locale: self.locale.clone(),
                    landscape: self.landscape,
                    scale: tscale,
                    key: *k,
                    files: self.files,
                    thumb: true,
                })
                .collect();
            self.thumbs.retain(|i, _| *i < keys.len());
            self.thumbs_requested = keys;
            if !reqs.is_empty() {
                self.previewer.thumbnails(reqs);
                if self.inline_render {
                    ctx.request_repaint();
                }
            }
        }
    }

    /// Counts of validation errors and warnings.
    pub fn issue_counts(&self) -> (usize, usize) {
        let e = self.issues.iter().filter(|i| i.severity == Severity::Error).count();
        (e, self.issues.len() - e)
    }
}

/// Rounds a render scale to two significant digits so small window resizes reuse renders.
pub fn quantize(scale: f32) -> f32 {
    if !scale.is_finite() || scale <= 0.0 {
        return 1.0;
    }
    let mag = 10f32.powf(scale.log10().floor() - 1.0);
    ((scale / mag).round() * mag).clamp(1.0 / 64.0, 1.0)
}

/// A project file named by its directory and file name (`trailmix/shotsmith.json`), for messages.
pub fn short_name(file: &Path) -> String {
    let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    match file.parent().and_then(Path::file_name) {
        Some(dir) => format!("{}/{name}", dir.to_string_lossy()),
        None => name,
    }
}

/// True for PNG and JPEG file names.
pub fn is_image(p: &Path) -> bool {
    p.extension().and_then(|e| e.to_str()).is_some_and(|e| matches!(e.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg"))
}

impl eframe::App for Editor {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        let recent: Vec<String> = self.recent.iter().map(|p| p.display().to_string()).collect();
        eframe::set_value(storage, "recent", &recent);
        eframe::set_value(storage, "theme", &crate::theme::preference_name(self.theme));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        // Keep unsaved work unless the user chose to quit without saving.
        if let Some(d) = self.doc.as_ref().filter(|_| !self.allow_close) {
            let _ = d.autosave();
        }
    }
}
