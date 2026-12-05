//! End-to-end tests of the `shotsmith` binary.

use std::path::Path;
use std::process::{Command, Output};

fn shotsmith(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_shotsmith")).args(args).env_remove("SHOTSMITH_OUT").env_remove("SHOTSMITH_JOBS").output().expect("run shotsmith")
}

fn s(o: &[u8]) -> String {
    String::from_utf8_lossy(o).into_owned()
}

fn new_project(dir: &Path) -> String {
    let p = dir.join("proj");
    let o = shotsmith(&["new", p.to_str().unwrap()]);
    assert!(o.status.success(), "{}", s(&o.stderr));
    p.to_str().unwrap().to_string()
}

#[test]
fn new_creates_a_valid_project_with_sample_screenshots() {
    let t = tempfile::tempdir().unwrap();
    let p = new_project(t.path());
    assert!(Path::new(&p).join("shotsmith.json").is_file());
    assert!(Path::new(&p).join("assets/phone-today.png").is_file());
    let v = shotsmith(&["validate", &p]);
    assert!(v.status.success(), "{}", s(&v.stdout));
    assert!(s(&v.stdout).contains("ok: 4 screens, 2 locales"));
    // Refuses to overwrite.
    let again = shotsmith(&["new", &p]);
    assert_eq!(again.status.code(), Some(1));
    assert!(s(&again.stderr).contains("already exists"));
}

#[test]
fn new_empty_makes_a_project_with_no_screens_that_fails_validation() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("blank");
    let o = shotsmith(&["new", p.to_str().unwrap(), "--empty", "--name", "Blank"]);
    assert!(o.status.success());
    assert!(!p.join("assets/phone-today.png").exists());
    let v = shotsmith(&["validate", p.to_str().unwrap()]);
    assert_eq!(v.status.code(), Some(1));
    assert!(s(&v.stdout).contains("no screens"));
}

#[test]
fn render_writes_the_store_device_locale_tree() {
    let t = tempfile::tempdir().unwrap();
    let p = new_project(t.path());
    let out = t.path().join("out");
    let o =
        shotsmith(&["render", &p, "--out", out.to_str().unwrap(), "--size", "play-phone,play-feature", "--locale", "de", "--quiet", "--jobs", "2"]);
    assert!(o.status.success(), "{}", s(&o.stderr));
    assert!(s(&o.stderr).contains("wrote 5 images"), "{}", s(&o.stderr));
    let phone = out.join("play-store/play-phone/de/01-today.png");
    let dims = image::image_dimensions(&phone).unwrap();
    assert_eq!(dims, (1080, 1920));
    assert_eq!(image::image_dimensions(out.join("play-store/play-feature/de/01-today.png")).unwrap(), (1024, 500));
    assert!(!out.join("play-store/play-feature/de/02-activity.png").exists(), "feature graphic is opt-in per screen");
    assert!(!out.join("app-store").exists());
    assert!(!out.join("play-store/play-phone/en").exists());
    assert_eq!(image::open(&phone).unwrap().color(), image::ColorType::Rgb8);
}

#[test]
fn render_dry_run_lists_files_and_writes_nothing() {
    let t = tempfile::tempdir().unwrap();
    let p = new_project(t.path());
    let out = t.path().join("out");
    let o = shotsmith(&[
        "render",
        &p,
        "--out",
        out.to_str().unwrap(),
        "--dry-run",
        "--size",
        "ios-iphone-6.9",
        "--locale",
        "en",
        "--screen",
        "insights,profile",
    ]);
    assert!(o.status.success());
    let lines: Vec<String> = s(&o.stdout).lines().map(str::to_owned).collect();
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert!(Path::new(&lines[0]).ends_with("app-store/ios-iphone-6.9/en/03-insights.png"));
    assert!(!out.exists());
}

#[test]
fn shotsmith_out_sets_the_default_output_directory() {
    let t = tempfile::tempdir().unwrap();
    let p = new_project(t.path());
    let out = t.path().join("env-out");
    let o = Command::new(env!("CARGO_BIN_EXE_shotsmith"))
        .args(["render", &p, "--size", "play-phone", "--locale", "en", "--screen", "today", "--quiet"])
        .env("SHOTSMITH_OUT", &out)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", s(&o.stderr));
    assert!(out.join("play-store/play-phone/en/01-today.png").is_file());
}

#[test]
fn render_accepts_the_project_file_path_too() {
    let t = tempfile::tempdir().unwrap();
    let p = new_project(t.path());
    let file = format!("{p}/shotsmith.json");
    let o = shotsmith(&["render", &file, "--dry-run", "--size", "play-phone"]);
    assert!(o.status.success(), "{}", s(&o.stderr));
}

#[test]
fn errors_exit_1_with_a_message_and_usage_errors_exit_2() {
    let t = tempfile::tempdir().unwrap();
    let missing = t.path().join("nope");
    let o = shotsmith(&["render", missing.to_str().unwrap()]);
    assert_eq!(o.status.code(), Some(1));
    assert!(s(&o.stderr).starts_with("shotsmith: error:"), "{}", s(&o.stderr));
    let p = new_project(t.path());
    let o = shotsmith(&["render", &p, "--size", "nope", "--dry-run"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(s(&o.stderr).contains("unknown size"));
    let o = shotsmith(&["render", &p, "--locale", "fr", "--dry-run"]);
    assert_eq!(o.status.code(), Some(1));
    let o = shotsmith(&["render"]);
    assert_eq!(o.status.code(), Some(2));
    let o = shotsmith(&["bogus"]);
    assert_eq!(o.status.code(), Some(2));
}

#[test]
fn render_refuses_a_project_that_reaches_outside_its_directory() {
    let t = tempfile::tempdir().unwrap();
    let p = new_project(t.path());
    let file = Path::new(&p).join("shotsmith.json");
    let text = std::fs::read_to_string(&file).unwrap().replace("assets/phone-today.png", "../outside.png");
    std::fs::write(&file, text).unwrap();
    let o = shotsmith(&["render", &p, "--dry-run"]);
    assert_eq!(o.status.code(), Some(1));
    assert!(s(&o.stderr).contains("inside the project directory"), "{}", s(&o.stderr));
}

#[test]
fn validate_strict_fails_on_warnings() {
    let t = tempfile::tempdir().unwrap();
    let p = new_project(t.path());
    let file = Path::new(&p).join("shotsmith.json");
    // Drop one German headline: a warning, not an error.
    let text = std::fs::read_to_string(&file).unwrap().replace("\"de\": \"Dein Tag auf einen Blick\"", "\"xx\": \"?\"");
    std::fs::write(&file, text).unwrap();
    let lax = shotsmith(&["validate", &p]);
    assert!(lax.status.success(), "{}", s(&lax.stdout));
    assert!(s(&lax.stdout).contains("warning:"));
    let strict = shotsmith(&["validate", &p, "--strict"]);
    assert_eq!(strict.status.code(), Some(1));
}

#[test]
fn sizes_lists_the_catalog_as_a_table_and_as_json() {
    let table = shotsmith(&["sizes"]);
    assert!(table.status.success());
    let t = s(&table.stdout);
    for id in ["ios-iphone-6.9", "ios-ipad-13", "play-phone", "play-tablet-7", "play-tablet-10", "play-feature"] {
        assert!(t.contains(id), "{id}");
    }
    assert!(t.contains("1320x2868") && t.contains("1024x500"));
    assert!(t.contains("https://developer.apple.com/") && t.contains("https://support.google.com/"));

    let play = shotsmith(&["sizes", "--store", "play-store"]);
    assert!(!s(&play.stdout).contains("ios-iphone"));

    let json = shotsmith(&["sizes", "--json"]);
    let v: serde_json::Value = serde_json::from_slice(&json.stdout).unwrap();
    assert_eq!(v["verified"], "2026-12-05");
    assert_eq!(v["sizes"].as_array().unwrap().len(), shotsmith_core::sizes::CATALOG.len());
    assert_eq!(v["sizes"][0]["id"], "ios-iphone-6.9");

    assert_eq!(shotsmith(&["sizes", "--store", "nope"]).status.code(), Some(1));
}

#[test]
fn version_and_help_work() {
    let v = shotsmith(&["--version"]);
    assert!(s(&v.stdout).starts_with("shotsmith "));
    let h = shotsmith(&["--help"]);
    let t = s(&h.stdout);
    for c in ["render", "new", "validate", "sizes", "check", "fonts", "add-font"] {
        assert!(t.contains(c), "{c}");
    }
    assert!(!t.lines().any(|l| l.trim_start().starts_with("man ")), "the maintainer command stays hidden");
}

fn example_dir() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/trailmix")
}

#[test]
fn the_committed_example_validates_and_matches_what_new_creates() {
    let ex = example_dir();
    let v = shotsmith(&["validate", ex.to_str().unwrap(), "--strict"]);
    assert!(v.status.success(), "{}", s(&v.stdout));
    let t = tempfile::tempdir().unwrap();
    let fresh = t.path().join("fresh");
    assert!(shotsmith(&["new", fresh.to_str().unwrap(), "--name", "Trailmix"]).status.success());
    assert_eq!(std::fs::read_to_string(ex.join("shotsmith.json")).unwrap(), std::fs::read_to_string(fresh.join("shotsmith.json")).unwrap());
    for entry in std::fs::read_dir(fresh.join("assets")).unwrap() {
        let name = entry.unwrap().file_name();
        assert_eq!(
            std::fs::read(ex.join("assets").join(&name)).unwrap(),
            std::fs::read(fresh.join("assets").join(&name)).unwrap(),
            "{name:?} differs; regenerate examples/trailmix with `shotsmith new`"
        );
    }
}

#[test]
fn check_passes_rendered_output_and_fails_on_a_bad_image() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("p");
    assert!(shotsmith(&["new", p.to_str().unwrap()]).status.success());
    let out = t.path().join("out");
    let r = shotsmith(&[
        "render",
        p.to_str().unwrap(),
        "--out",
        out.to_str().unwrap(),
        "--size",
        "ios-iphone-6.9,play-phone,play-feature",
        "--locale",
        "en",
        "--quiet",
    ]);
    assert!(r.status.success(), "{}", s(&r.stderr));
    let ok = shotsmith(&["check", out.to_str().unwrap()]);
    assert!(ok.status.success(), "{}", s(&ok.stdout));
    assert!(s(&ok.stdout).starts_with("ok:"), "{}", s(&ok.stdout));
    // An alpha channel and a wrong size are errors.
    let bad = out.join("play-store/play-phone/en/99-bad.png");
    image::RgbaImage::new(1080, 1920).save(&bad).unwrap();
    image::RgbImage::new(300, 300).save(out.join("play-store/play-phone/en/98-small.png")).unwrap();
    let f = shotsmith(&["check", out.to_str().unwrap()]);
    assert_eq!(f.status.code(), Some(1));
    let o = s(&f.stdout);
    assert!(o.contains("99-bad.png: has an alpha channel"), "{o}");
    assert!(o.contains("98-small.png: 300 x 300: each side must be between 320 and 3840"), "{o}");
    // Too many images is only a warning, unless --strict.
    std::fs::remove_file(&bad).unwrap();
    std::fs::remove_file(out.join("play-store/play-phone/en/98-small.png")).unwrap();
    let en = out.join("play-store/play-phone/en");
    let first = std::fs::read_dir(&en).unwrap().next().unwrap().unwrap().path();
    for i in 0..5 {
        std::fs::copy(&first, en.join(format!("5{i}-copy.png"))).unwrap();
    }
    let w = shotsmith(&["check", out.to_str().unwrap()]);
    assert!(w.status.success());
    assert!(s(&w.stdout).contains("takes at most 8"), "{}", s(&w.stdout));
    assert_eq!(shotsmith(&["check", out.to_str().unwrap(), "--strict"]).status.code(), Some(1));
    let none = shotsmith(&["check", t.path().to_str().unwrap()]);
    assert_eq!(none.status.code(), Some(1));
    assert!(s(&none.stderr).contains("no images found"), "{}", s(&none.stderr));
}

#[test]
fn the_fastlane_layout_renders_and_checks() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("p");
    assert!(shotsmith(&["new", p.to_str().unwrap()]).status.success());
    let repo = t.path().join("app");
    let args = [
        "render",
        p.to_str().unwrap(),
        "--out",
        repo.to_str().unwrap(),
        "--layout",
        "fastlane",
        "--size",
        "ios-iphone-6.9,play-phone,play-feature",
        "--quiet",
    ];
    let r = shotsmith(&args);
    assert!(r.status.success(), "{}", s(&r.stderr));
    for f in [
        "fastlane/screenshots/en-US/ios-iphone-6.9-01-today.png",
        "fastlane/screenshots/de-DE/ios-iphone-6.9-04-profile.png",
        "fastlane/metadata/android/de-DE/images/phoneScreenshots/02-activity.png",
        "fastlane/metadata/android/en-US/images/featureGraphic.png",
    ] {
        assert!(repo.join(f).is_file(), "{f}");
    }
    let c = shotsmith(&["check", repo.to_str().unwrap()]);
    assert!(c.status.success(), "{}", s(&c.stdout));
    let bad = shotsmith(&["render", p.to_str().unwrap(), "--out", repo.to_str().unwrap(), "--layout", "nope"]);
    assert_eq!(bad.status.code(), Some(1));
    assert!(s(&bad.stderr).contains("unknown layout"), "{}", s(&bad.stderr));
}

#[test]
fn fonts_are_listed_and_a_download_that_does_not_match_is_refused() {
    let t = tempfile::tempdir().unwrap();
    let p = t.path().join("p");
    assert!(shotsmith(&["new", p.to_str().unwrap()]).status.success());
    let l = shotsmith(&["fonts", p.to_str().unwrap()]);
    let o = s(&l.stdout);
    assert!(l.status.success() && o.contains("Noto Sans Arabic") && o.contains("Noto Sans JP") && o.contains("SIL Open Font License 1.1"), "{o}");
    let unknown = shotsmith(&["add-font", p.to_str().unwrap(), "klingon"]);
    assert_eq!(unknown.status.code(), Some(1));
    assert!(s(&unknown.stderr).contains("no font pack"), "{}", s(&unknown.stderr));
    // A mirror whose file is not the pinned one is refused, and nothing is saved.
    let mirror = t.path().join("mirror");
    std::fs::create_dir_all(&mirror).unwrap();
    for f in ["NotoSansThai-Regular.ttf", "NotoSansThai-Bold.ttf", "NotoSansThai-OFL.txt"] {
        std::fs::write(mirror.join(f), b"not the font").unwrap();
    }
    let bad = shotsmith(&["add-font", p.to_str().unwrap(), "thai", "--mirror", mirror.to_str().unwrap()]);
    assert_eq!(bad.status.code(), Some(1));
    assert!(s(&bad.stderr).contains("does not match the pinned checksum"), "{}", s(&bad.stderr));
    assert!(!p.join("assets/fonts").exists());
    let missing = shotsmith(&["add-font", p.to_str().unwrap(), "thai", "--mirror", t.path().join("nope").to_str().unwrap()]);
    assert_eq!(missing.status.code(), Some(1));
}

#[test]
fn text_exports_and_imports_for_translators() {
    let t = tempfile::tempdir().unwrap();
    let p = new_project(t.path());
    let o = shotsmith(&["export-text", &p]);
    assert!(o.status.success(), "{}", s(&o.stderr));
    assert!(s(&o.stdout).starts_with("key,en,de\ntoday.headline,Your day at a glance,Dein Tag auf einen Blick\n"), "{}", s(&o.stdout));
    let fr = t.path().join("fr.json");
    let o = shotsmith(&["export-text", &p, "--locale", "en", "--out", fr.to_str().unwrap()]);
    assert!(o.status.success(), "{}", s(&o.stderr));
    let flat: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&fr).unwrap()).unwrap();
    assert_eq!(flat["today.headline"], "Your day at a glance");
    std::fs::write(&fr, r#"{"today.headline": "Votre journée", "gone.headline": "x"}"#).unwrap();
    let dry = shotsmith(&["import-text", &p, fr.to_str().unwrap(), "--locale", "fr", "--dry-run"]);
    assert!(dry.status.success(), "{}", s(&dry.stderr));
    assert!(s(&dry.stdout).contains("would change 1 strings"), "{}", s(&dry.stdout));
    assert!(s(&dry.stderr).contains("gone.headline: no such string"), "{}", s(&dry.stderr));
    assert!(!std::fs::read_to_string(Path::new(&p).join("shotsmith.json")).unwrap().contains("Votre"));
    let o = shotsmith(&["import-text", &p, fr.to_str().unwrap(), "--locale", "fr"]);
    assert!(o.status.success(), "{}", s(&o.stderr));
    assert!(s(&o.stdout).contains("added locale fr"));
    assert!(s(&o.stderr).contains("fr: 8 strings still untranslated"), "{}", s(&o.stderr));
    let missing = shotsmith(&["export-text", &p, "--locale", "fr", "--missing"]);
    assert!(!s(&missing.stdout).contains("today.headline"));
    assert!(s(&missing.stdout).contains("today.subtitle"));
    let bad = shotsmith(&["import-text", &p, fr.to_str().unwrap()]);
    assert_eq!(bad.status.code(), Some(1));
    assert!(s(&bad.stderr).contains("say which locale"), "{}", s(&bad.stderr));
}

#[test]
fn apple_strings_export_and_import() {
    let t = tempfile::tempdir().unwrap();
    let p = new_project(t.path());
    let o = shotsmith(&["export-text", &p, "--format", "strings", "--locale", "de"]);
    assert!(o.status.success(), "{}", s(&o.stderr));
    assert!(s(&o.stdout).contains("\"today.headline\" = \"Dein Tag auf einen Blick\";\n"), "{}", s(&o.stdout));
    // Xcode writes UTF-16; the folder name gives the locale.
    let lproj = t.path().join("ios/fr.lproj");
    std::fs::create_dir_all(&lproj).unwrap();
    let file = lproj.join("Localizable.strings");
    let text = "/* Screens */\n\"today.headline\" = \"Votre journ\u{e9}e\";\n";
    let bytes: Vec<u8> = [0xFF, 0xFE].into_iter().chain(text.encode_utf16().flat_map(u16::to_le_bytes)).collect();
    std::fs::write(&file, bytes).unwrap();
    let o = shotsmith(&["import-text", &p, file.to_str().unwrap()]);
    assert!(o.status.success(), "{}", s(&o.stderr));
    assert!(s(&o.stdout).contains("added locale fr") && s(&o.stdout).contains("changed 1 strings"), "{}", s(&o.stdout));
    assert!(std::fs::read_to_string(Path::new(&p).join("shotsmith.json")).unwrap().contains("Votre journée"));
    let loose = t.path().join("x.strings");
    std::fs::write(&loose, text).unwrap();
    let bad = shotsmith(&["import-text", &p, loose.to_str().unwrap()]);
    assert_eq!(bad.status.code(), Some(1));
    assert!(s(&bad.stderr).contains("say which"), "{}", s(&bad.stderr));
}

#[test]
fn shell_completions_are_printed_and_written() {
    let o = shotsmith(&["completions", "bash"]);
    assert!(o.status.success(), "{}", s(&o.stderr));
    assert!(s(&o.stdout).contains("export-text"), "{}", s(&o.stdout));
    let t = tempfile::tempdir().unwrap();
    for (shell, name) in [("zsh", "_shotsmith"), ("fish", "shotsmith.fish"), ("bash", "shotsmith.bash")] {
        let o = shotsmith(&["completions", shell, "--out", t.path().to_str().unwrap()]);
        assert!(o.status.success(), "{}", s(&o.stderr));
        assert!(t.path().join(name).is_file(), "{name}");
    }
    assert_eq!(shotsmith(&["completions", "tcsh"]).status.code(), Some(2));
}
