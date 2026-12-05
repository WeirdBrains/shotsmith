//! An open project for front ends: where it lives, whether it has unsaved changes, saving (including
//! "save as" into another directory), importing files into the project and autosave for crash recovery.

use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::project::{PROJECT_FILE, Project};
use crate::scaffold;

/// An open project file.
#[derive(Clone, Debug)]
pub struct Document {
    /// The project being edited.
    pub project: Project,
    file: PathBuf,
    saved: Project,
}

/// The project file for `path`: the path itself, or `shotsmith.json` inside it when it is a directory.
pub fn project_file(path: &Path) -> PathBuf {
    if path.is_dir() { path.join(PROJECT_FILE) } else { path.to_path_buf() }
}

fn rel_string(p: &Path) -> String {
    p.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")
}

fn same_contents(a: &Path, b: &Path) -> bool {
    match (std::fs::read(a), std::fs::read(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

impl Document {
    /// Opens a project file, or `shotsmith.json` in a directory.
    pub fn open(path: &Path) -> Result<Document> {
        let file = project_file(path);
        let (project, _) = Project::load(&file)?;
        let file = std::path::absolute(&file).map_err(|e| Error::io(&file, e))?;
        Ok(Document { saved: project.clone(), project, file })
    }

    /// Creates a project in `dir` (see [`scaffold::create_project`]) and opens it.
    pub fn create(dir: &Path, name: &str, with_samples: bool) -> Result<Document> {
        std::fs::create_dir_all(dir).map_err(|e| Error::io(dir, e))?;
        scaffold::create_project(dir, name, with_samples)?;
        Document::open(&dir.join(PROJECT_FILE))
    }

    /// The project file.
    pub fn file(&self) -> &Path {
        &self.file
    }

    /// The project directory, the base of every asset path.
    pub fn dir(&self) -> &Path {
        self.file.parent().unwrap_or(Path::new("."))
    }

    /// True if the project differs from what was last opened or saved.
    pub fn is_dirty(&self) -> bool {
        self.project != self.saved
    }

    /// Writes the project file and removes the autosave copy.
    pub fn save(&mut self) -> Result<()> {
        self.project.save(&self.file)?;
        self.saved = self.project.clone();
        self.discard_autosave();
        Ok(())
    }

    /// Saves to another file. When it is in another directory, the assets the project uses are copied
    /// there under the same relative paths. An existing different file at one of those paths is an error,
    /// and nothing is written in that case.
    pub fn save_as(&mut self, file: &Path) -> Result<()> {
        let file = std::path::absolute(file).map_err(|e| Error::io(file, e))?;
        let new_dir = file.parent().unwrap_or(Path::new(".")).to_path_buf();
        std::fs::create_dir_all(&new_dir).map_err(|e| Error::io(&new_dir, e))?;
        let old_dir = self.dir().to_path_buf();
        let moving = old_dir.canonicalize().ok() != new_dir.canonicalize().ok();
        if moving {
            let mut copies = Vec::new();
            for rel in self.project.asset_paths() {
                crate::project::check_asset_path(rel).map_err(Error::Asset)?;
                let (src, dst) = (old_dir.join(rel), new_dir.join(rel));
                if !src.is_file() {
                    return Err(Error::Asset(format!("asset {rel:?} not found in the project directory")));
                }
                if dst.exists() && !same_contents(&src, &dst) {
                    return Err(Error::Invalid(format!("{} already exists and is a different file", dst.display())));
                }
                copies.push((src, dst));
            }
            for (src, dst) in copies {
                if let Some(parent) = dst.parent() {
                    std::fs::create_dir_all(parent).map_err(|e| Error::io(parent, e))?;
                }
                std::fs::copy(&src, &dst).map_err(|e| Error::io(&dst, e))?;
            }
        }
        self.discard_autosave();
        self.file = file;
        self.save()
    }

    /// Brings a file into the project and returns its project-relative path. A file already inside the
    /// project directory is used where it is; anything else is copied into `subdir` (for example
    /// `assets`) under a sanitized, unused name. An identical file already there is reused.
    pub fn import(&self, src: &Path, subdir: &str) -> Result<String> {
        let real = src.canonicalize().map_err(|e| Error::io(src, e))?;
        if !real.is_file() {
            return Err(Error::Invalid(format!("{} is not a file", src.display())));
        }
        let root = self.dir().canonicalize().map_err(|e| Error::io(self.dir(), e))?;
        if let Ok(rel) = real.strip_prefix(&root) {
            return Ok(rel_string(rel));
        }
        let ext = real.extension().and_then(|e| e.to_str()).map(str::to_ascii_lowercase).unwrap_or_default();
        let stem = real.file_stem().and_then(|s| s.to_str()).unwrap_or("file");
        let stem = crate::edit::sanitize_id(stem);
        let target_dir = self.dir().join(subdir);
        std::fs::create_dir_all(&target_dir).map_err(|e| Error::io(&target_dir, e))?;
        let name_for = |n: u32| {
            let base = if n == 1 { stem.clone() } else { format!("{stem}-{n}") };
            if ext.is_empty() { base } else { format!("{base}.{ext}") }
        };
        for n in 1.. {
            let name = name_for(n);
            let dst = target_dir.join(&name);
            if dst.exists() {
                if same_contents(&real, &dst) {
                    return Ok(format!("{}/{name}", subdir.trim_end_matches('/')));
                }
                continue;
            }
            std::fs::copy(&real, &dst).map_err(|e| Error::io(&dst, e))?;
            return Ok(format!("{}/{name}", subdir.trim_end_matches('/')));
        }
        unreachable!("some file name is free")
    }

    /// Where the autosave copy of the project lives: a hidden file next to the project file.
    pub fn autosave_path(&self) -> PathBuf {
        autosave_path(&self.file)
    }

    /// Writes the autosave copy if there are unsaved changes. Returns true if it wrote one.
    pub fn autosave(&self) -> Result<bool> {
        if !self.is_dirty() {
            return Ok(false);
        }
        let p = self.autosave_path();
        std::fs::write(&p, self.project.to_json()).map_err(|e| Error::io(&p, e))?;
        Ok(true)
    }

    /// Removes the autosave copy, if any.
    pub fn discard_autosave(&self) {
        let _ = std::fs::remove_file(self.autosave_path());
    }

    /// The autosaved project, if an autosave exists, parses and differs from the saved file (unsaved work
    /// left behind by a crash). Apply it with [`Document::recover`].
    pub fn recoverable(&self) -> Option<Project> {
        let text = std::fs::read_to_string(self.autosave_path()).ok()?;
        let p = Project::from_json(&text).ok()?;
        (p != self.saved).then_some(p)
    }

    /// Throws away unsaved changes.
    pub fn revert(&mut self) {
        self.project = self.saved.clone();
    }

    /// Replaces the project with recovered work. The document stays dirty until saved.
    pub fn recover(&mut self, project: Project) {
        self.project = project;
    }
}

/// The autosave path for a project file: `.<name>.autosave` in the same directory.
pub fn autosave_path(file: &Path) -> PathBuf {
    let name = file.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| PROJECT_FILE.to_string());
    file.with_file_name(format!(".{name}.autosave"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_edit_save_tracks_dirty_state() {
        let dir = tempfile::tempdir().unwrap();
        let mut d = Document::create(dir.path(), "Demo", false).unwrap();
        assert!(!d.is_dirty());
        assert_eq!(d.dir(), std::path::absolute(dir.path()).unwrap());
        d.project.name = "Renamed".into();
        assert!(d.is_dirty());
        d.revert();
        assert_eq!(d.project.name, "Demo");
        d.project.name = "Renamed".into();
        d.save().unwrap();
        assert!(!d.is_dirty());
        let again = Document::open(dir.path()).unwrap();
        assert_eq!(again.project.name, "Renamed");
    }

    #[test]
    fn import_copies_outside_files_and_reuses_inside_ones() {
        let dir = tempfile::tempdir().unwrap();
        let proj = dir.path().join("proj");
        let d = Document::create(&proj, "Demo", false).unwrap();
        let outside = dir.path().join("My Shot.PNG");
        std::fs::write(&outside, b"one").unwrap();
        assert_eq!(d.import(&outside, "assets").unwrap(), "assets/my-shot.png");
        assert_eq!(d.import(&outside, "assets").unwrap(), "assets/my-shot.png", "identical file is reused");
        std::fs::write(&outside, b"two").unwrap();
        assert_eq!(d.import(&outside, "assets").unwrap(), "assets/my-shot-2.png", "different file gets a new name");
        std::fs::create_dir_all(proj.join("shots")).unwrap();
        std::fs::write(proj.join("shots/in.png"), b"x").unwrap();
        assert_eq!(d.import(&proj.join("shots/in.png"), "assets").unwrap(), "shots/in.png");
    }

    #[test]
    fn save_as_elsewhere_copies_the_assets() {
        let dir = tempfile::tempdir().unwrap();
        let mut d = Document::create(&dir.path().join("a"), "Demo", true).unwrap();
        d.save_as(&dir.path().join("b/shotsmith.json")).unwrap();
        assert!(dir.path().join("b/assets/phone-today.png").is_file());
        let (p, base) = Project::load(&dir.path().join("b/shotsmith.json")).unwrap();
        assert!(p.validate(Some(&base)).is_empty());
        assert!(d.file().ends_with("b/shotsmith.json"));

        // A different file in the way stops the save before anything is written.
        std::fs::create_dir_all(dir.path().join("c/assets")).unwrap();
        std::fs::write(dir.path().join("c/assets/phone-today.png"), b"other").unwrap();
        assert!(d.save_as(&dir.path().join("c/shotsmith.json")).is_err());
        assert!(!dir.path().join("c/shotsmith.json").exists());
    }

    #[test]
    fn autosave_offers_recovery_until_saved() {
        let dir = tempfile::tempdir().unwrap();
        let mut d = Document::create(dir.path(), "Demo", false).unwrap();
        assert!(!d.autosave().unwrap(), "nothing to autosave when clean");
        d.project.name = "Unsaved".into();
        assert!(d.autosave().unwrap());
        assert!(d.autosave_path().ends_with(".shotsmith.json.autosave"));

        let mut reopened = Document::open(dir.path()).unwrap();
        let rec = reopened.recoverable().expect("recoverable work");
        assert_eq!(rec.name, "Unsaved");
        reopened.recover(rec);
        assert!(reopened.is_dirty());
        reopened.save().unwrap();
        assert!(!reopened.autosave_path().exists());
        assert!(Document::open(dir.path()).unwrap().recoverable().is_none());
    }
}
