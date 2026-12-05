//! Recommended fonts for scripts the bundled font does not cover (Arabic, Hebrew, Devanagari, Bengali,
//! Tamil, Thai, Japanese, Korean, Chinese). Nothing is downloaded unless asked for: a pack is fetched by
//! `shotsmith add-font` or the editor's Fonts window, checked against the SHA-256 sum pinned in
//! [`crate::fonts_catalog`], and saved into the project's `assets/fonts` with its license, a `NOTICE.md`
//! that records where each file came from, and an entry in the project's `fonts`.

use std::fmt::Write as _;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::error::{Error, Result};
use crate::project::Project;
use crate::scripts::Script;

pub use crate::fonts_catalog::PACKS;

/// Folder inside the project that downloaded fonts go to.
pub const FONT_DIR: &str = "assets/fonts";
/// The file that records the source and license of every downloaded font.
pub const NOTICE: &str = "NOTICE.md";

/// One font file to download.
#[derive(Clone, Copy, Debug)]
pub struct File {
    /// File name in `assets/fonts`.
    pub name: &'static str,
    /// Where it comes from (names a commit).
    pub url: &'static str,
    /// SHA-256 of the file, lowercase hex.
    pub sha256: &'static str,
    /// Size in bytes.
    pub bytes: u64,
}

/// A license text to download and keep next to the fonts.
#[derive(Clone, Copy, Debug)]
pub struct License {
    /// Name of the license.
    pub name: &'static str,
    /// File name in `assets/fonts`.
    pub file: &'static str,
    /// Where it comes from (names a commit).
    pub url: &'static str,
    /// SHA-256 of the file.
    pub sha256: &'static str,
    /// Size in bytes.
    pub bytes: u64,
}

/// A font family with the files to fetch, for one or more scripts.
#[derive(Clone, Copy, Debug)]
pub struct Pack {
    /// Id on the command line (`arabic`, `jp`).
    pub id: &'static str,
    /// Display name.
    pub label: &'static str,
    /// Family name as the font file declares it.
    pub family: &'static str,
    /// The scripts the pack covers.
    pub scripts: &'static [Script],
    /// The font files (regular and bold).
    pub files: &'static [File],
    /// Copyright line of the font.
    pub copyright: &'static str,
    /// The license.
    pub license: License,
    /// The project the fonts come from.
    pub source: &'static str,
}

impl Pack {
    /// Total download size in bytes, license included.
    pub fn download_bytes(&self) -> u64 {
        self.files.iter().map(|f| f.bytes).sum::<u64>() + self.license.bytes
    }

    /// The project-relative paths of the font files.
    pub fn paths(&self) -> Vec<String> {
        self.files.iter().map(|f| format!("{FONT_DIR}/{}", f.name)).collect()
    }

    /// True when every font file is already in the project's font folder.
    pub fn installed(&self, dir: &Path) -> bool {
        self.files.iter().all(|f| dir.join(FONT_DIR).join(f.name).is_file())
    }
}

/// The pack with this id.
pub fn find(id: &str) -> Option<&'static Pack> {
    PACKS.iter().find(|p| p.id.eq_ignore_ascii_case(id))
}

/// The packs that cover `script`: the first is the usual choice.
pub fn packs_for(script: Script) -> Vec<&'static Pack> {
    PACKS.iter().filter(|p| p.scripts.contains(&script)).collect()
}

/// The ids of the packs that cover any of `scripts`, comma-separated, for a note about missing glyphs
/// (Han characters are in the Japanese, Chinese and Korean-region packs alike: pick the region).
pub fn hint(scripts: &[Script]) -> String {
    let mut ids: Vec<&'static str> = Vec::new();
    for p in PACKS.iter().filter(|p| p.scripts.iter().any(|s| scripts.contains(s))) {
        ids.push(p.id);
    }
    ids.join(", ")
}

/// Gets the bytes at a URL. The editor and tests pass their own.
pub trait Fetcher: Send + Sync {
    /// The body of `url`, which will be saved as `name` in the project.
    fn get(&self, url: &str, name: &str) -> std::result::Result<Vec<u8>, String>;
}

/// Downloads with the system's `curl` (present on macOS, Windows 10 and later, and nearly every Linux).
pub struct Curl;

impl Fetcher for Curl {
    fn get(&self, url: &str, _name: &str) -> std::result::Result<Vec<u8>, String> {
        let out = std::process::Command::new("curl")
            .args(["--fail", "--silent", "--show-error", "--location", "--max-time", "600", url])
            .output()
            .map_err(|e| format!("could not run curl ({e}); install curl, or download the files yourself and use --mirror"))?;
        if out.status.success() { Ok(out.stdout) } else { Err(format!("{url}: {}", String::from_utf8_lossy(&out.stderr).trim())) }
    }
}

/// Reads the files from a folder, by the name they are saved under (the font file names, and the
/// license names `NotoSansArabic-OFL.txt`, `NotoSansCJK-OFL.txt`): for offline machines and mirrors.
pub struct Mirror(pub PathBuf);

impl Fetcher for Mirror {
    fn get(&self, _url: &str, name: &str) -> std::result::Result<Vec<u8>, String> {
        let path = self.0.join(name);
        std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
    }
}

/// Hex SHA-256 of `data`.
pub fn sha256_hex(data: &[u8]) -> String {
    let mut s = String::with_capacity(64);
    for b in Sha256::digest(data) {
        let _ = write!(s, "{b:02x}");
    }
    s
}

fn verify(what: &str, data: &[u8], sha256: &str) -> Result<()> {
    let got = sha256_hex(data);
    if got == sha256 {
        Ok(())
    } else {
        Err(Error::Invalid(format!("{what}: the download does not match the pinned checksum (expected {sha256}, got {got}); nothing was saved")))
    }
}

/// What an install did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installed {
    /// Project-relative paths of the font files now in the project.
    pub fonts: Vec<String>,
    /// True when the files were already there and matched, so nothing was downloaded.
    pub already: bool,
}

/// Downloads `pack` with `fetcher`, checks every file against its pinned checksum, then saves the fonts
/// and the license into `dir/assets/fonts`, adds the fonts to `project.fonts` and rewrites `NOTICE.md`.
/// Nothing is written unless every download matches. Files already in place with the right checksum are
/// not downloaded again.
pub fn install(dir: &Path, project: &mut Project, pack: &Pack, fetcher: &dyn Fetcher) -> Result<Installed> {
    let fdir = dir.join(FONT_DIR);
    let present = |name: &str, sha: &str| std::fs::read(fdir.join(name)).is_ok_and(|d| sha256_hex(&d) == sha);
    let already = pack.files.iter().all(|f| present(f.name, f.sha256)) && present(pack.license.file, pack.license.sha256);
    if !already {
        let mut fetched: Vec<(&str, Vec<u8>)> = Vec::new();
        for f in pack.files {
            let data = fetcher.get(f.url, f.name).map_err(Error::Invalid)?;
            verify(f.name, &data, f.sha256)?;
            fetched.push((f.name, data));
        }
        let lic = fetcher.get(pack.license.url, pack.license.file).map_err(Error::Invalid)?;
        verify(pack.license.file, &lic, pack.license.sha256)?;
        fetched.push((pack.license.file, lic));
        std::fs::create_dir_all(&fdir).map_err(|e| Error::io(&fdir, e))?;
        for (name, data) in fetched {
            let path = fdir.join(name);
            std::fs::write(&path, data).map_err(|e| Error::io(&path, e))?;
        }
    }
    let fonts = pack.paths();
    for f in &fonts {
        if !project.fonts.contains(f) {
            project.fonts.push(f.clone());
        }
    }
    write_notice(dir)?;
    Ok(Installed { fonts, already })
}

/// Rewrites `assets/fonts/NOTICE.md`: for every pack whose files are in the folder, where they came from,
/// their checksums and license. Removes the file when no pack is installed.
pub fn write_notice(dir: &Path) -> Result<()> {
    let path = dir.join(FONT_DIR).join(NOTICE);
    let have: Vec<&Pack> = PACKS.iter().filter(|p| p.installed(dir)).collect();
    if have.is_empty() {
        let _ = std::fs::remove_file(&path);
        return Ok(());
    }
    let mut s = String::from(
        "# Font notices\n\nThese fonts were downloaded by Shotsmith (`shotsmith add-font`, or the editor's Fonts window) at the request of\nthe project's owner. Each is free software under the license named below, which is saved next to the fonts.\n",
    );
    for p in have {
        let _ = write!(
            s,
            "\n## {}\n\n- {}\n- License: {} ([{}]({}))\n- Source: {}\n- Files:\n",
            p.label, p.copyright, p.license.name, p.license.file, p.license.file, p.source
        );
        for f in p.files {
            let _ = writeln!(s, "  - `{}` from <{}> (SHA-256 `{}`)", f.name, f.url, f.sha256);
        }
    }
    std::fs::write(&path, s).map_err(|e| Error::io(&path, e))
}

/// The scripts the project's text uses that the bundled font does not cover, in every locale.
pub fn scripts_needed(p: &Project) -> Vec<Script> {
    let mut chars: Vec<char> = Vec::new();
    for (_, loc) in crate::strings::entries(p) {
        for text in loc.texts() {
            chars.extend(text.chars());
        }
    }
    crate::scripts::scripts_of(&chars).0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// Serves canned bodies by URL.
    struct Canned(HashMap<&'static str, Vec<u8>>);
    impl Fetcher for Canned {
        fn get(&self, url: &str, _name: &str) -> std::result::Result<Vec<u8>, String> {
            self.0.get(url).cloned().ok_or_else(|| format!("{url}: not found"))
        }
    }

    fn test_pack() -> (Pack, Canned) {
        let font: &'static [u8] = b"font-bytes";
        let lic: &'static [u8] = b"license text";
        let files: &'static [File] = Box::leak(Box::new([File {
            name: "Test-Regular.ttf",
            url: "https://example.invalid/t.ttf",
            sha256: Box::leak(sha256_hex(font).into_boxed_str()),
            bytes: font.len() as u64,
        }]));
        let pack = Pack {
            id: "test",
            label: "Test",
            family: "Test",
            scripts: &[Script::Thai],
            files,
            copyright: "Copyright Test",
            license: License {
                name: "OFL",
                file: "Test-OFL.txt",
                url: "https://example.invalid/OFL.txt",
                sha256: Box::leak(sha256_hex(lic).into_boxed_str()),
                bytes: lic.len() as u64,
            },
            source: "https://example.invalid",
        };
        let canned = Canned(HashMap::from([("https://example.invalid/t.ttf", font.to_vec()), ("https://example.invalid/OFL.txt", lic.to_vec())]));
        (pack, canned)
    }

    #[test]
    fn the_catalog_is_complete_and_pinned() {
        let mut ids: Vec<&str> = PACKS.iter().map(|p| p.id).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), PACKS.len());
        for p in PACKS {
            assert_eq!(p.files.len(), 2, "{}", p.id);
            for f in p.files {
                assert_eq!(f.sha256.len(), 64, "{}", f.name);
                assert!(
                    f.url.starts_with("https://raw.githubusercontent.com/") && !f.url.contains("/master/") && !f.url.contains("/main/"),
                    "{}",
                    f.url
                );
                assert!(f.name.ends_with(".ttf") || f.name.ends_with(".otf"));
            }
            assert_eq!(p.license.sha256.len(), 64);
            assert!(p.license.name.contains("Open Font License"));
        }
        for s in [
            Script::Arabic,
            Script::Hebrew,
            Script::Devanagari,
            Script::Bengali,
            Script::Tamil,
            Script::Thai,
            Script::Hangul,
            Script::Kana,
            Script::Han,
        ] {
            assert!(!packs_for(s).is_empty(), "{s:?}");
        }
        assert_eq!(hint(&[Script::Arabic]), "arabic");
        assert_eq!(hint(&[Script::Han, Script::Kana]), "jp, sc, tc");
    }

    #[test]
    fn install_checks_saves_records_and_is_repeatable() {
        let (pack, fetcher) = test_pack();
        let dir = tempfile::tempdir().unwrap();
        let mut p = crate::scaffold::example_project("T");
        let done = install(dir.path(), &mut p, &pack, &fetcher).unwrap();
        assert!(!done.already);
        assert_eq!(done.fonts, ["assets/fonts/Test-Regular.ttf"]);
        assert_eq!(p.fonts, ["assets/fonts/Test-Regular.ttf"]);
        assert_eq!(std::fs::read(dir.path().join("assets/fonts/Test-Regular.ttf")).unwrap(), b"font-bytes");
        assert_eq!(std::fs::read(dir.path().join("assets/fonts/Test-OFL.txt")).unwrap(), b"license text");
        // The notice only knows catalog packs, so a test pack leaves none.
        assert!(!dir.path().join("assets/fonts/NOTICE.md").exists());
        // A second install finds the files in place and downloads nothing.
        let nothing = Canned(HashMap::new());
        let again = install(dir.path(), &mut p, &pack, &nothing).unwrap();
        assert!(again.already);
        assert_eq!(p.fonts.len(), 1);
    }

    #[test]
    fn a_download_that_does_not_match_saves_nothing() {
        let (pack, mut fetcher) = test_pack();
        fetcher.0.insert("https://example.invalid/t.ttf", b"tampered".to_vec());
        let dir = tempfile::tempdir().unwrap();
        let mut p = crate::scaffold::example_project("T");
        let e = install(dir.path(), &mut p, &pack, &fetcher).unwrap_err().to_string();
        assert!(e.contains("does not match the pinned checksum") && e.contains("nothing was saved"), "{e}");
        assert!(!dir.path().join("assets/fonts").exists());
        assert!(p.fonts.is_empty());
        let e = install(dir.path(), &mut p, &pack, &Canned(HashMap::new())).unwrap_err().to_string();
        assert!(e.contains("not found"), "{e}");
    }

    #[test]
    fn the_notice_lists_installed_catalog_packs() {
        let dir = tempfile::tempdir().unwrap();
        let fdir = dir.path().join(FONT_DIR);
        std::fs::create_dir_all(&fdir).unwrap();
        let thai = find("thai").unwrap();
        for f in thai.files {
            std::fs::write(fdir.join(f.name), b"x").unwrap();
        }
        write_notice(dir.path()).unwrap();
        let n = std::fs::read_to_string(fdir.join(NOTICE)).unwrap();
        assert!(n.contains("## Noto Sans Thai") && n.contains("SIL Open Font License 1.1") && n.contains(thai.files[0].sha256), "{n}");
        assert!(!n.contains("Arabic"));
        for f in thai.files {
            std::fs::remove_file(fdir.join(f.name)).unwrap();
        }
        write_notice(dir.path()).unwrap();
        assert!(!fdir.join(NOTICE).exists());
    }

    #[test]
    fn scripts_needed_reads_every_locale() {
        let mut p = crate::scaffold::example_project("T");
        assert!(scripts_needed(&p).is_empty());
        crate::edit::add_locale(&mut p, "ar");
        let loc = crate::strings::entry_mut(&mut p, "today.headline").unwrap();
        crate::edit::set_localized(loc, "ar", &["en".into(), "de".into(), "ar".into()], "مرحبا");
        assert_eq!(scripts_needed(&p), [Script::Arabic]);
    }
}
