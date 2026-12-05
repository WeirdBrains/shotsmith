//! File dialogs behind a trait, so tests can answer them without a desktop.

use std::path::{Path, PathBuf};

/// The file dialogs the editor uses. Each returns `None` (or nothing) when cancelled.
pub trait Dialogs {
    /// A project file to open.
    fn open_project(&mut self) -> Option<PathBuf>;
    /// A file name to save the project as.
    fn save_project(&mut self, start: Option<&Path>) -> Option<PathBuf>;
    /// A directory (for a new project or the export output).
    fn pick_folder(&mut self, title: &str, start: Option<&Path>) -> Option<PathBuf>;
    /// One or more PNG or JPEG images.
    fn pick_images(&mut self, title: &str, start: Option<&Path>, many: bool) -> Vec<PathBuf>;
    /// A font file.
    fn pick_font(&mut self, start: Option<&Path>) -> Option<PathBuf>;
    /// A CSV or JSON file to write the project's text to.
    fn save_text(&mut self, start: Option<&Path>) -> Option<PathBuf>;
    /// A CSV or JSON file of text to import.
    fn open_text(&mut self, start: Option<&Path>) -> Option<PathBuf>;
}

/// Native dialogs (XDG desktop portal on Linux and BSD, the system dialogs on macOS and Windows).
pub struct NativeDialogs;

fn dialog(title: &str, start: Option<&Path>) -> rfd::FileDialog {
    let d = rfd::FileDialog::new().set_title(title);
    match start {
        Some(dir) => d.set_directory(dir),
        None => d,
    }
}

impl Dialogs for NativeDialogs {
    fn open_project(&mut self) -> Option<PathBuf> {
        dialog("Open project", None).add_filter("Shotsmith project", &["json"]).pick_file()
    }

    fn save_project(&mut self, start: Option<&Path>) -> Option<PathBuf> {
        dialog("Save project as", start).set_file_name(shotsmith_core::project::PROJECT_FILE).add_filter("Shotsmith project", &["json"]).save_file()
    }

    fn pick_folder(&mut self, title: &str, start: Option<&Path>) -> Option<PathBuf> {
        dialog(title, start).pick_folder()
    }

    fn pick_images(&mut self, title: &str, start: Option<&Path>, many: bool) -> Vec<PathBuf> {
        let d = dialog(title, start).add_filter("Images", &["png", "jpg", "jpeg"]);
        if many { d.pick_files().unwrap_or_default() } else { d.pick_file().into_iter().collect() }
    }

    fn pick_font(&mut self, start: Option<&Path>) -> Option<PathBuf> {
        dialog("Add font", start).add_filter("Fonts", &["ttf", "otf"]).pick_file()
    }

    fn save_text(&mut self, start: Option<&Path>) -> Option<PathBuf> {
        dialog("Export text", start)
            .set_file_name("text.csv")
            .add_filter("CSV", &["csv"])
            .add_filter("JSON", &["json"])
            .add_filter("Apple strings", &["strings"])
            .save_file()
    }

    fn open_text(&mut self, start: Option<&Path>) -> Option<PathBuf> {
        dialog("Import text", start).add_filter("Text files", &["csv", "json", "strings"]).pick_file()
    }
}

/// Canned answers, for tests: each call takes the next queued answer of its kind.
#[derive(Default)]
pub struct ScriptedDialogs {
    /// Answers for [`Dialogs::open_project`] and [`Dialogs::save_project`].
    pub files: Vec<PathBuf>,
    /// Answers for [`Dialogs::pick_folder`].
    pub folders: Vec<PathBuf>,
    /// Answers for [`Dialogs::pick_images`], one list per call.
    pub images: Vec<Vec<PathBuf>>,
    /// Answers for [`Dialogs::pick_font`].
    pub fonts: Vec<PathBuf>,
    /// Answers for [`Dialogs::save_text`] and [`Dialogs::open_text`].
    pub texts: Vec<PathBuf>,
}

fn take<T>(v: &mut Vec<T>) -> Option<T> {
    (!v.is_empty()).then(|| v.remove(0))
}

impl Dialogs for ScriptedDialogs {
    fn open_project(&mut self) -> Option<PathBuf> {
        take(&mut self.files)
    }

    fn save_project(&mut self, _: Option<&Path>) -> Option<PathBuf> {
        take(&mut self.files)
    }

    fn pick_folder(&mut self, _: &str, _: Option<&Path>) -> Option<PathBuf> {
        take(&mut self.folders)
    }

    fn pick_images(&mut self, _: &str, _: Option<&Path>, _: bool) -> Vec<PathBuf> {
        take(&mut self.images).unwrap_or_default()
    }

    fn pick_font(&mut self, _: Option<&Path>) -> Option<PathBuf> {
        take(&mut self.fonts)
    }

    fn save_text(&mut self, _: Option<&Path>) -> Option<PathBuf> {
        take(&mut self.texts)
    }

    fn open_text(&mut self, _: Option<&Path>) -> Option<PathBuf> {
        take(&mut self.texts)
    }
}
