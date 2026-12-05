//! Loading project assets from the project directory, sandboxed to it.

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

use image::RgbaImage;

use crate::error::{Error, Result};
use crate::project::check_asset_path;

/// Largest image side accepted, in pixels.
pub const MAX_IMAGE_SIDE: u32 = 16_384;

/// What a file looked like when it was read: its modification time and length. A different stamp means
/// the file changed on disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FileStamp {
    modified: Option<SystemTime>,
    len: u64,
}

impl FileStamp {
    /// The stamp of the file at `path`, or `None` if it cannot be read.
    pub fn of(path: &Path) -> Option<FileStamp> {
        let m = std::fs::metadata(path).ok()?;
        Some(FileStamp { modified: m.modified().ok(), len: m.len() })
    }
}

/// A hash of the stamps of `paths` (project-relative, under `base`). It changes when any of the files is
/// created, deleted, rewritten or resized, so front ends can poll it cheaply to notice edits made in other
/// programs.
pub fn stamp(base: &Path, paths: &[&str]) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for p in paths {
        p.hash(&mut h);
        FileStamp::of(&base.join(p)).hash(&mut h);
    }
    h.finish()
}

/// Decoded images by project-relative path, with the stamp of the file they came from.
type ImageCache = HashMap<String, (Arc<RgbaImage>, Option<FileStamp>)>;

/// The files of a project, read relative to its directory. Decoded images are cached and shared, so many
/// render jobs can use one screenshot without decoding it again. A cached image is decoded again when its
/// file changes on disk.
#[derive(Debug)]
pub struct Assets {
    base: PathBuf,
    images: Mutex<ImageCache>,
}

impl Assets {
    /// Assets rooted at the project directory `base`.
    pub fn new(base: impl Into<PathBuf>) -> Self {
        Assets { base: base.into(), images: Mutex::new(HashMap::new()) }
    }

    /// The project directory.
    pub fn base(&self) -> &Path {
        &self.base
    }

    /// Resolves a project-relative path to a file inside the project directory, following symlinks and
    /// refusing any that leave it.
    pub fn resolve(&self, rel: &str) -> Result<PathBuf> {
        check_asset_path(rel).map_err(Error::Asset)?;
        let path = self.base.join(rel);
        let real = path.canonicalize().map_err(|e| Error::Asset(format!("asset {rel:?}: {e}")))?;
        let root = self.base.canonicalize().map_err(|e| Error::io(&self.base, e))?;
        if !real.starts_with(&root) {
            return Err(Error::Asset(format!("asset {rel:?} resolves outside the project directory")));
        }
        Ok(real)
    }

    /// Raw bytes of an asset.
    pub fn bytes(&self, rel: &str) -> Result<Vec<u8>> {
        let p = self.resolve(rel)?;
        std::fs::read(&p).map_err(|e| Error::Asset(format!("asset {rel:?}: {e}")))
    }

    /// A decoded image (PNG or JPEG), cached until the file changes.
    pub fn image(&self, rel: &str) -> Result<Arc<RgbaImage>> {
        let path = self.resolve(rel)?;
        let now = FileStamp::of(&path);
        if let Some((img, stamp)) = self.images.lock().expect("asset cache").get(rel)
            && *stamp == now
        {
            return Ok(Arc::clone(img));
        }
        let mut reader = image::ImageReader::open(&path)
            .map_err(|e| Error::Asset(format!("asset {rel:?}: {e}")))?
            .with_guessed_format()
            .map_err(|e| Error::Asset(format!("asset {rel:?}: {e}")))?;
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(MAX_IMAGE_SIDE);
        limits.max_image_height = Some(MAX_IMAGE_SIDE);
        reader.limits(limits);
        let decoded = reader.decode().map_err(|e| Error::Asset(format!("asset {rel:?} is not a usable PNG or JPEG image: {e}")))?;
        let img = Arc::new(decoded.to_rgba8());
        if img.width() == 0 || img.height() == 0 {
            return Err(Error::Asset(format!("asset {rel:?} is empty")));
        }
        self.images.lock().expect("asset cache").insert(rel.to_string(), (Arc::clone(&img), now));
        Ok(img)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_png(path: &Path, w: u32, h: u32) {
        RgbaImage::from_pixel(w, h, image::Rgba([10, 20, 30, 255])).save(path).unwrap();
    }

    #[test]
    fn loads_and_caches_images() {
        let dir = tempfile::tempdir().unwrap();
        write_png(&dir.path().join("a.png"), 4, 6);
        let assets = Assets::new(dir.path());
        let a = assets.image("a.png").unwrap();
        assert_eq!((a.width(), a.height()), (4, 6));
        assert!(Arc::ptr_eq(&a, &assets.image("a.png").unwrap()));
    }

    #[test]
    fn reloads_an_image_when_its_file_changes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.png");
        write_png(&path, 4, 6);
        let assets = Assets::new(dir.path());
        let before = stamp(dir.path(), &["a.png"]);
        assert_eq!(assets.image("a.png").unwrap().width(), 4);
        write_png(&path, 9, 6);
        assert_ne!(stamp(dir.path(), &["a.png"]), before);
        assert_eq!(assets.image("a.png").unwrap().width(), 9);
        std::fs::remove_file(&path).unwrap();
        assert!(assets.image("a.png").is_err(), "a deleted file is not served from the cache");
    }

    #[test]
    fn refuses_paths_outside_the_project() {
        let dir = tempfile::tempdir().unwrap();
        let assets = Assets::new(dir.path().join("proj"));
        std::fs::create_dir_all(dir.path().join("proj")).unwrap();
        write_png(&dir.path().join("outside.png"), 2, 2);
        assert!(assets.image("../outside.png").is_err());
        assert!(assets.image("/etc/hostname").is_err());
    }

    #[cfg(unix)]
    #[test]
    fn refuses_symlinks_that_escape() {
        let dir = tempfile::tempdir().unwrap();
        let proj = dir.path().join("proj");
        std::fs::create_dir_all(&proj).unwrap();
        write_png(&dir.path().join("outside.png"), 2, 2);
        std::os::unix::fs::symlink(dir.path().join("outside.png"), proj.join("link.png")).unwrap();
        let e = Assets::new(&proj).image("link.png").unwrap_err();
        assert!(e.to_string().contains("outside the project"), "{e}");
    }

    #[test]
    fn reports_missing_and_corrupt_files() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("bad.png"), b"not a png").unwrap();
        let assets = Assets::new(dir.path());
        assert!(assets.image("missing.png").is_err());
        let e = assets.image("bad.png").unwrap_err();
        assert!(e.to_string().contains("not a usable"), "{e}");
    }
}
