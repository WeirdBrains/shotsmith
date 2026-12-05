//! The stores' upload rules, checked against a project (how many screens each size gets) and against
//! rendered images on disk (count per device, dimensions, alpha, file size). The rules are the ones in
//! `docs/store-sizes.md`, from the pages in [`crate::sizes`].

use std::path::{Path, PathBuf};

use image::ImageDecoder;

use crate::error::{Error, Result};
use crate::project::{Issue, Severity};
use crate::sizes::{self, SizeClass, SizeSpec, Store};

/// Google Play's limit for a screenshot file.
pub const PLAY_MAX_BYTES: u64 = 8 * 1024 * 1024;
/// Google Play's limit for the feature graphic file.
pub const PLAY_FEATURE_MAX_BYTES: u64 = 15 * 1024 * 1024;

/// How many images a store takes for one size (per locale): at least, at most.
pub fn count_limits(size: &SizeSpec) -> (usize, usize) {
    match (size.store, size.class) {
        (Store::AppStore, _) => (1, 10),
        (Store::PlayStore, _) if size.id == "play-feature" => (1, 1),
        (Store::PlayStore, SizeClass::Tablet) => (4, 8),
        (Store::PlayStore, _) => (2, 8),
    }
}

/// The pixel sizes App Store Connect accepts for a size's display class (portrait; landscape is the
/// same swapped). Empty for Play sizes, which go by the general rules in [`check_image`].
pub fn apple_accepted(size: &SizeSpec) -> &'static [(u32, u32)] {
    match size.id {
        "ios-iphone-6.9" => &[(1320, 2868), (1290, 2796), (1260, 2736)],
        "ios-iphone-6.5" => &[(1284, 2778), (1242, 2688)],
        "ios-iphone-6.3" => &[(1206, 2622), (1179, 2556)],
        "ios-iphone-5.5" => &[(1242, 2208)],
        "ios-ipad-13" => &[(2064, 2752), (2048, 2732)],
        "ios-ipad-11" => &[(1668, 2420), (1668, 2388), (1640, 2360), (1488, 2266)],
        "mac-2880" => &[(1280, 800), (1440, 900), (2560, 1600), (2880, 1800)],
        _ => &[],
    }
}

/// Problems with one image for `size`: its pixel size, an alpha channel, its file size. Empty when it is fine.
pub fn check_image(size: &SizeSpec, width: u32, height: u32, alpha: bool, bytes: u64) -> Vec<String> {
    let mut out = Vec::new();
    let (short, long) = (width.min(height), width.max(height));
    match size.store {
        Store::AppStore => {
            let ok = apple_accepted(size).iter().any(|&(w, h)| (w, h) == (width, height) || (!size.landscape_only && (h, w) == (width, height)));
            if !ok {
                let list: Vec<String> = apple_accepted(size).iter().map(|(w, h)| format!("{w} x {h}")).collect();
                out.push(format!("{width} x {height} is not a size the App Store takes for {}: {}", size.label, list.join(", ")));
            }
        }
        Store::PlayStore if size.id == "play-feature" => {
            if (width, height) != (1024, 500) {
                out.push(format!("{width} x {height}: the feature graphic must be exactly 1024 x 500"));
            }
            if bytes > PLAY_FEATURE_MAX_BYTES {
                out.push(format!("{}: the feature graphic may be at most 15 MB", mb(bytes)));
            }
        }
        Store::PlayStore => {
            let (lo, hi) = if size.class == SizeClass::Tablet { (1080, 7680) } else { (320, 3840) };
            if short < lo || long > hi {
                out.push(format!("{width} x {height}: each side must be between {lo} and {hi} px"));
            }
            if size.class == SizeClass::Tablet {
                if long * 9 != short * 16 {
                    out.push(format!("{width} x {height}: tablet screenshots must be 9:16 or 16:9"));
                }
            } else if long as f32 > short as f32 * 2.3 {
                out.push(format!("{width} x {height}: the long side may be at most 2.3 times the short side"));
            }
            if bytes > PLAY_MAX_BYTES {
                out.push(format!("{}: Google Play takes screenshots of at most 8 MB", mb(bytes)));
            }
        }
    }
    if alpha {
        out.push("has an alpha channel; the stores take opaque images only".to_string());
    }
    out
}

fn mb(bytes: u64) -> String {
    format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
}

/// The count rule for `n` images of `size`, if it is broken.
pub fn check_count(size: &SizeSpec, n: usize) -> Option<String> {
    let (min, max) = count_limits(size);
    let store = match size.store {
        Store::AppStore => "the App Store",
        Store::PlayStore => "Google Play",
    };
    if n > max {
        Some(format!("{n} images; {store} takes at most {max} for {} (later ones are not uploaded)", size.label))
    } else if n < min {
        Some(format!("{n} image{}; {store} needs at least {min} for {}", if n == 1 { "" } else { "s" }, size.label))
    } else {
        None
    }
}

/// One image found in an output folder.
#[derive(Clone, Debug)]
pub struct Found {
    /// The file.
    pub path: PathBuf,
    /// The size it is for.
    pub size: &'static SizeSpec,
    /// The folder it is counted in (one device and locale).
    pub group: PathBuf,
}

/// Finds the images in an output folder, in Shotsmith's layout (`STORE/SIZE/LOCALE/*.png|jpg`) and in the
/// fastlane layout (`fastlane/screenshots/LOCALE` and `fastlane/metadata/android/LOCALE/images`).
/// Folders that are not a known size are reported.
pub fn find_images(dir: &Path, issues: &mut Vec<Issue>) -> Result<Vec<Found>> {
    let mut out = Vec::new();
    find_fastlane(&dir.join("fastlane"), &mut out, issues)?;
    for store in [Store::AppStore, Store::PlayStore] {
        let sdir = dir.join(store.dir());
        if !sdir.is_dir() {
            continue;
        }
        for size_dir in sorted_dirs(&sdir)? {
            let name = size_dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let Some(size) = sizes::find(&name).filter(|s| s.store == store) else {
                issues.push(Issue {
                    severity: Severity::Warning,
                    message: format!("{}: not a {} size folder; skipped", size_dir.display(), store.dir()),
                });
                continue;
            };
            for locale_dir in sorted_dirs(&size_dir)? {
                for f in sorted_images(&locale_dir)? {
                    out.push(Found { path: f, size, group: locale_dir.clone() });
                }
            }
        }
    }
    Ok(out)
}

/// The size `deliver` takes an image of this pixel size for: it goes by the pixel size alone.
fn deliver_size(width: u32, height: u32) -> Option<&'static SizeSpec> {
    sizes::CATALOG
        .iter()
        .filter(|s| s.store == Store::AppStore)
        .find(|s| apple_accepted(s).iter().any(|&(w, h)| (w, h) == (width, height) || (h, w) == (width, height)))
}

fn find_fastlane(root: &Path, out: &mut Vec<Found>, issues: &mut Vec<Issue>) -> Result<()> {
    let shots = root.join("screenshots");
    if shots.is_dir() {
        for locale_dir in sorted_dirs(&shots)? {
            for f in sorted_images(&locale_dir)? {
                let (w, h, _) = image_info(&f)?;
                match deliver_size(w, h) {
                    Some(size) => out.push(Found { path: f, size, group: locale_dir.clone() }),
                    None => issues.push(Issue {
                        severity: Severity::Error,
                        message: format!("{}: {w} x {h} is not a size deliver recognizes for any device; it would be rejected", f.display()),
                    }),
                }
            }
        }
    }
    let android = root.join("metadata/android");
    if android.is_dir() {
        for locale_dir in sorted_dirs(&android)? {
            let images = locale_dir.join("images");
            for (folder, id) in
                [("phoneScreenshots", "play-phone"), ("sevenInchScreenshots", "play-tablet-7"), ("tenInchScreenshots", "play-tablet-10")]
            {
                let size = sizes::find(id).expect("catalog size");
                for f in sorted_images(&images.join(folder))? {
                    out.push(Found { path: f, size, group: images.join(folder) });
                }
            }
            let feature = sizes::find("play-feature").expect("catalog size");
            for f in sorted_images(&images)?.into_iter().filter(|f| f.file_stem().is_some_and(|s| s.eq_ignore_ascii_case("featureGraphic"))) {
                out.push(Found { path: f, size: feature, group: images.clone() });
            }
        }
    }
    Ok(())
}

/// Checks images: each one's pixel size, alpha and file size, and the count in each group.
pub fn check_images(found: &[Found]) -> Result<Vec<Issue>> {
    let mut issues = Vec::new();
    let mut groups: Vec<(&Path, &'static SizeSpec, usize)> = Vec::new();
    for f in found {
        let bytes = std::fs::metadata(&f.path).map_err(|e| Error::io(&f.path, e))?.len();
        let (w, h, alpha) = image_info(&f.path)?;
        for m in check_image(f.size, w, h, alpha, bytes) {
            issues.push(Issue { severity: Severity::Error, message: format!("{}: {m}", f.path.display()) });
        }
        match groups.iter_mut().find(|(g, s, _)| *g == f.group.as_path() && s.id == f.size.id) {
            Some(g) => g.2 += 1,
            None => groups.push((&f.group, f.size, 1)),
        }
    }
    for (g, size, n) in groups {
        if let Some(m) = check_count(size, n) {
            issues.push(Issue { severity: Severity::Warning, message: format!("{}: {m}", g.display()) });
        }
    }
    Ok(issues)
}

/// Checks a folder of rendered images against the store rules: dimensions, alpha, file size and the
/// count per device and locale. Findings that break an upload are errors; counts are warnings.
pub fn check_output(dir: &Path) -> Result<Vec<Issue>> {
    if !dir.is_dir() {
        return Err(Error::Invalid(format!("{} is not a directory", dir.display())));
    }
    let mut issues = Vec::new();
    let found = find_images(dir, &mut issues)?;
    if found.is_empty() {
        return Err(Error::Invalid(format!(
            "no images found in {} (expected app-store/SIZE/LOCALE/*.png or play-store/SIZE/LOCALE/*.png)",
            dir.display()
        )));
    }
    issues.extend(check_images(&found)?);
    Ok(issues)
}

/// Pixel size and whether the image has an alpha channel, read from the file header.
pub fn image_info(path: &Path) -> Result<(u32, u32, bool)> {
    let bad = |e: &dyn std::fmt::Display| Error::Asset(format!("{}: {e}", path.display()));
    let dec = image::ImageReader::open(path)
        .map_err(|e| Error::io(path, e))?
        .with_guessed_format()
        .map_err(|e| bad(&e))?
        .into_decoder()
        .map_err(|e| bad(&e))?;
    let (w, h) = dec.dimensions();
    Ok((w, h, dec.color_type().has_alpha()))
}

fn sorted_dirs(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut v: Vec<PathBuf> =
        std::fs::read_dir(dir).map_err(|e| Error::io(dir, e))?.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.is_dir()).collect();
    v.sort();
    Ok(v)
}

/// The PNG and JPEG files in `dir`, sorted by name.
pub fn sorted_images(dir: &Path) -> Result<Vec<PathBuf>> {
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| Error::io(dir, e))?
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| {
            p.is_file() && p.extension().and_then(|x| x.to_str()).is_some_and(|x| matches!(x.to_ascii_lowercase().as_str(), "png" | "jpg" | "jpeg"))
        })
        .collect();
    v.sort();
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_catalog_size_meets_its_store_rules() {
        for s in sizes::CATALOG {
            for landscape in [false, true] {
                let (w, h) = s.dims(landscape);
                assert!(check_image(s, w, h, false, 1000).is_empty(), "{} {w}x{h}: {:?}", s.id, check_image(s, w, h, false, 1000));
            }
        }
    }

    #[test]
    fn broken_rules_are_reported() {
        let iphone = sizes::find("ios-iphone-6.9").unwrap();
        let phone = sizes::find("play-phone").unwrap();
        let tablet = sizes::find("play-tablet-10").unwrap();
        let feature = sizes::find("play-feature").unwrap();
        assert!(check_image(iphone, 1290, 2796, false, 1).is_empty(), "another accepted 6.9-inch size");
        assert!(check_image(iphone, 1284, 2778, false, 1)[0].contains("not a size the App Store takes"));
        assert!(check_image(phone, 1080, 1920, true, 1)[0].contains("alpha"));
        assert!(check_image(phone, 1080, 1920, false, 9 * 1024 * 1024)[0].contains("at most 8 MB"));
        assert!(check_image(phone, 300, 600, false, 1)[0].contains("between 320 and 3840"));
        assert!(check_image(phone, 1000, 2400, false, 1)[0].contains("2.3 times"));
        assert!(check_image(tablet, 1600, 2400, false, 1)[0].contains("9:16"));
        assert!(check_image(feature, 1024, 512, false, 1)[0].contains("exactly 1024 x 500"));
        assert_eq!(check_count(iphone, 10), None);
        assert!(check_count(iphone, 11).unwrap().contains("at most 10"));
        assert!(check_count(phone, 1).unwrap().contains("at least 2"));
        assert!(check_count(phone, 9).unwrap().contains("at most 8"));
        assert!(check_count(tablet, 3).unwrap().contains("at least 4"));
        assert!(check_count(feature, 2).unwrap().contains("at most 1"));
    }

    #[test]
    fn fastlane_folders_are_checked() {
        let t = tempfile::tempdir().unwrap();
        let root = t.path().join("fastlane");
        let ios = root.join("screenshots/en-US");
        let play = root.join("metadata/android/en-US/images");
        std::fs::create_dir_all(ios.clone()).unwrap();
        std::fs::create_dir_all(play.join("phoneScreenshots")).unwrap();
        image::RgbImage::new(1320, 2868).save(ios.join("ios-iphone-6.9-01-a.png")).unwrap();
        image::RgbImage::new(1000, 1000).save(ios.join("odd.png")).unwrap();
        image::RgbImage::new(1080, 1920).save(play.join("phoneScreenshots/01-a.png")).unwrap();
        image::RgbImage::new(1024, 500).save(play.join("featureGraphic.png")).unwrap();
        let mut issues = Vec::new();
        let found = find_images(t.path(), &mut issues).unwrap();
        assert_eq!(found.len(), 3);
        assert!(issues[0].message.contains("odd.png: 1000 x 1000 is not a size deliver recognizes"), "{issues:?}");
        let issues = check_images(&found).unwrap();
        // One phone screenshot is under Play's minimum of two; nothing else is wrong.
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert!(issues[0].message.contains("1 image; Google Play needs at least 2"), "{issues:?}");
    }

    #[test]
    fn output_folders_are_checked() {
        let t = tempfile::tempdir().unwrap();
        let d = t.path().join("play-store/play-phone/en");
        std::fs::create_dir_all(&d).unwrap();
        image::RgbImage::new(1080, 1920).save(d.join("01-a.png")).unwrap();
        image::RgbaImage::new(1080, 1920).save(d.join("02-b.png")).unwrap();
        std::fs::create_dir_all(t.path().join("app-store/ios-nope/en")).unwrap();
        let mut issues = Vec::new();
        let found = find_images(t.path(), &mut issues).unwrap();
        assert_eq!(found.len(), 2);
        assert!(issues[0].message.contains("ios-nope: not a app-store size folder"), "{issues:?}");
        let issues = check_images(&found).unwrap();
        assert_eq!(issues.len(), 1, "{issues:?}");
        assert!(issues[0].message.ends_with("02-b.png: has an alpha channel; the stores take opaque images only"), "{issues:?}");
    }
}
