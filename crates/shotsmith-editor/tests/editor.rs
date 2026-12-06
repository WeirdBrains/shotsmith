//! Headless UI tests: the editor runs in egui_kittest without a window, GPU or display server. Each
//! test works on a project in a temporary directory and answers file dialogs with canned paths.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use egui::Role;
use egui::{Event, Modifiers, PointerButton, Pos2, Vec2, pos2, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use shotsmith_core::document::Document;
use shotsmith_core::edit::{Element, Scope};
use shotsmith_core::export::{self, ExportOptions};
use shotsmith_core::project::Localized;
use shotsmith_editor::chrome::Chrome;
use shotsmith_editor::dialogs::ScriptedDialogs;
use shotsmith_editor::{Editor, Options};

fn editor(dialogs: ScriptedDialogs) -> Editor {
    let ctx = egui::Context::default();
    let mut ed = Editor::new(
        &ctx,
        Options { inline_render: true, dialogs: Box::new(dialogs), chrome: Chrome { mac: false, tiling: false }, recent: Vec::new() },
    );
    ed.export.inline = true;
    ed
}

fn harness(ed: Editor) -> Harness<'static, Editor> {
    let mut h = Harness::builder().with_size(vec2(1400.0, 900.0)).build_ui_state(|ui, ed: &mut Editor| ed.show(ui), ed);
    settle(&mut h);
    h
}

fn settle(h: &mut Harness<'_, Editor>) {
    h.run_steps(6);
}

/// The example project (four screens, English and German) in a temp dir.
fn example() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let proj = dir.path().join("proj");
    Document::create(&proj, "Trailmix", true).unwrap();
    (dir, proj)
}

fn opened(dialogs: ScriptedDialogs) -> (tempfile::TempDir, PathBuf, Harness<'static, Editor>) {
    let (dir, proj) = example();
    let mut ed = editor(dialogs);
    ed.open(&proj);
    (dir, proj, harness(ed))
}

fn write_png(path: &Path, w: u32, h: u32) {
    image::RgbaImage::from_pixel(w, h, image::Rgba([200, 30, 30, 255])).save(path).unwrap();
}

/// Screen position of a canvas pixel of the shown preview.
fn on_canvas(h: &Harness<'_, Editor>, px: (f32, f32)) -> Pos2 {
    let ed = h.state();
    let rect = ed.canvas.rect.unwrap();
    let o = ed.canvas.outline.as_ref().unwrap();
    pos2(rect.min.x + px.0 * rect.width() / o.width as f32, rect.min.y + px.1 * rect.height() / o.height as f32)
}

fn drag(h: &mut Harness<'_, Editor>, from: Pos2, by: Vec2) {
    h.event(Event::PointerMoved(from));
    h.step();
    h.event(Event::PointerButton { pos: from, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.step();
    for k in 1..=4 {
        h.event(Event::PointerMoved(from + by * (k as f32 / 4.0)));
        h.step();
    }
    let dragging_scale = h.state().canvas.render_scale();
    h.event(Event::PointerButton { pos: from + by, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    settle(h);
    assert!(dragging_scale < h.state().canvas.render_scale(), "the preview renders at a reduced scale while dragging");
}

#[derive(Debug)]
struct Dropped(PathBuf);

impl egui::DroppedFile for Dropped {
    fn path(&self) -> &Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

#[test]
fn opening_a_project_renders_the_preview_and_every_thumbnail() {
    let (_d, _p, mut h) = opened(ScriptedDialogs::default());
    let ed = h.state();
    assert!(ed.canvas.has_image(), "preview texture");
    assert!(ed.canvas.error.is_none(), "{:?}", ed.canvas.error);
    let o = ed.canvas.outline.as_ref().unwrap();
    assert!(o.shot.is_some() && o.texts.len() == 2);
    let (w, hgt) = ed.size.dims(false);
    assert!((o.width as f32 / o.height as f32 - w as f32 / hgt as f32).abs() < 0.01, "preview keeps the export aspect");
    assert_eq!(ed.thumbs.len(), 4);
    assert!(ed.thumbs.values().all(|t| t.texture.is_ok()));
    assert_eq!(ed.issue_counts(), (0, 0));

    let n = h.get_by_label("3 \u{b7} insights");
    n.click();
    settle(&mut h);
    assert_eq!(h.state().screen, 2);
}

#[test]
fn inspector_edits_are_undoable_and_redoable() {
    let (_d, _p, mut h) = opened(ScriptedDialogs::default());
    let before = h.state().project().unwrap().clone();
    h.get_by_label("Headline (en)").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Headline (en)").click();
    settle(&mut h);
    h.get_by_label("Headline (en)").type_text(" now");
    settle(&mut h);
    // Leave the field so the edit is committed as one undo step.
    h.event(Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE });
    settle(&mut h);
    let edited = h.state().project().unwrap().screens[0].headline.get("en", "en").unwrap().to_string();
    assert!(edited.contains(" now"), "{edited}");
    assert_eq!(h.state().project().unwrap().screens[0].headline.get("de", "en"), before.screens[0].headline.get("de", "en"), "German is untouched");
    assert!(h.state().doc.as_ref().unwrap().is_dirty());

    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
    settle(&mut h);
    assert_eq!(h.state().project().unwrap(), &before);
    h.key_press_modifiers(Modifiers::COMMAND | Modifiers::SHIFT, egui::Key::Z);
    settle(&mut h);
    assert!(h.state().project().unwrap().screens[0].headline.get("en", "en").unwrap().contains(" now"));
}

#[test]
fn dragging_the_screenshot_moves_it_for_all_screens_and_undoes_in_one_step() {
    let (_d, _p, mut h) = opened(ScriptedDialogs::default());
    let o = h.state().canvas.outline.clone().unwrap();
    let (r, _) = o.shot.unwrap();
    // Grab the visible upper part of the screenshot (it bleeds off the bottom).
    let from = on_canvas(&h, (r.x + r.w / 2.0, r.y + 40.0));
    let pts_per_px = h.state().canvas.rect.unwrap().width() / o.width as f32;
    drag(&mut h, from, vec2(60.0, 30.0));
    let ed = h.state();
    let p = ed.project().unwrap();
    let expect_x = 60.0 / pts_per_px / o.unit;
    assert!((p.template.shot.offset_x - expect_x).abs() < 1.5, "offset_x {} vs {expect_x}", p.template.shot.offset_x);
    assert!(p.template.shot.offset_y > 0.0);
    assert!(p.screens[0].shot.as_ref().is_none_or(|o| o.offset_x.is_none()), "the current screen's override is dropped");
    assert_eq!(ed.selection, Element::Shot);

    h.state_mut().undo();
    settle(&mut h);
    assert_eq!(h.state().project().unwrap().template.shot.offset_x, 0.0, "one undo step undoes the whole drag");
}

#[test]
fn this_screen_scope_stores_drags_and_handle_resizes_on_the_screen() {
    let (_d, _p, mut h) = opened(ScriptedDialogs::default());
    h.get_by_label("This screen").click();
    settle(&mut h);
    assert_eq!(h.state().scope, Scope::ThisScreen);
    let o = h.state().canvas.outline.clone().unwrap();
    let (_, tr) = o.texts[0];
    let from = on_canvas(&h, (tr.x + tr.w / 2.0, tr.y + tr.h / 2.0));
    drag(&mut h, from, vec2(0.0, 25.0));
    let p = h.state().project().unwrap().clone();
    assert!(p.screens[0].text.and_then(|t| t.offset_y).is_some_and(|y| y > 0.0), "{:?}", p.screens[0].text);
    assert_eq!(p.template.text.offset_y, 0.0);
    assert_eq!(h.state().selection, Element::Headline);

    // The text's resize handle sits at the bottom right of the text block.
    let o = h.state().canvas.outline.clone().unwrap();
    let right = o.texts.iter().map(|(_, r)| r.right()).fold(0.0, f32::max);
    let bottom = o.texts.iter().map(|(_, r)| r.bottom()).fold(0.0, f32::max);
    let from = on_canvas(&h, (right, bottom));
    drag(&mut h, from, vec2(40.0, 40.0));
    let p = h.state().project().unwrap();
    assert!(p.screens[0].text.and_then(|t| t.scale).is_some_and(|s| s > 1.0), "{:?}", p.screens[0].text);
    assert_eq!(p.template.text.scale, 1.0);
}

#[test]
fn screens_are_added_from_the_dialog_and_by_dropping_then_reordered_and_removed() {
    let outside = tempfile::tempdir().unwrap();
    let a = outside.path().join("New Shot.png");
    let b = outside.path().join("dropped.jpg");
    write_png(&a, 300, 650);
    image::RgbImage::from_pixel(300, 650, image::Rgb([10, 200, 10])).save(&b).unwrap();
    let dialogs = ScriptedDialogs { images: vec![vec![a.clone()]], ..Default::default() };
    let (_d, proj, mut h) = opened(dialogs);

    h.get_by_label("Add screens\u{2026}").click();
    settle(&mut h);
    let ids = |h: &Harness<'_, Editor>| h.state().project().unwrap().screens.iter().map(|s| s.id.clone()).collect::<Vec<_>>();
    assert_eq!(ids(&h), ["today", "new-shot", "activity", "insights", "profile"]);
    assert_eq!(h.state().screen, 1);
    assert!(proj.join("assets/new-shot.png").is_file(), "the screenshot is copied into the project");

    h.input_mut().dropped_files.push(Arc::new(Dropped(b.clone())));
    settle(&mut h);
    assert_eq!(ids(&h)[2], "dropped");
    assert_eq!(h.state().thumbs.len(), 6);

    h.get_by_label("Move right").click();
    settle(&mut h);
    assert_eq!(ids(&h)[3], "dropped");
    assert_eq!(h.state().screen, 3);
    h.get_by_label("Remove").click();
    settle(&mut h);
    assert_eq!(ids(&h), ["today", "new-shot", "activity", "insights", "profile"]);
    h.get_by_label("Duplicate").click();
    settle(&mut h);
    assert_eq!(ids(&h).len(), 6);
}

#[test]
fn size_and_locale_switches_re_render_the_preview() {
    let (_d, _p, mut h) = opened(ScriptedDialogs::default());
    let en = h.state().canvas.requested_key;
    h.state_mut().locale = "de".into();
    settle(&mut h);
    assert_ne!(h.state().canvas.requested_key, en);
    h.state_mut().size = shotsmith_core::sizes::find("play-feature").unwrap();
    settle(&mut h);
    let o = h.state().canvas.outline.clone().unwrap();
    assert!((o.width as f32 / o.height as f32 - 1024.0 / 500.0).abs() < 0.02, "{}x{}", o.width, o.height);
    assert!(h.state().canvas.error.is_none());
}

#[test]
fn background_type_and_colors_are_edited_in_the_inspector() {
    let (_d, _p, mut h) = opened(ScriptedDialogs::default());
    h.get_by_label_contains("Background").click();
    settle(&mut h);
    assert_eq!(h.state().selection, Element::Background);
    h.get_by_label("Type").click();
    settle(&mut h);
    h.get_by_label("Solid color").click();
    settle(&mut h);
    let p = h.state().project().unwrap();
    assert!(matches!(p.template.background, shotsmith_core::project::Background::Solid { .. }), "{:?}", p.template.background);
    h.get_by_label("Type").click();
    settle(&mut h);
    h.get_by_label("Radial gradient").click();
    settle(&mut h);
    let p = h.state().project().unwrap();
    assert!(matches!(p.template.background, shotsmith_core::project::Background::Radial { .. }), "{:?}", p.template.background);
    h.get_by_label("Sunset").click();
    settle(&mut h);
    let p = h.state().project().unwrap();
    let shotsmith_core::project::Background::Linear { stops, .. } = &p.template.background else { panic!("{:?}", p.template.background) };
    assert_eq!(stops.len(), 3, "presets can have more than two stops");
    assert!(h.state().canvas.error.is_none());
}

#[test]
fn export_writes_the_same_files_as_the_command_line() {
    let (dir, proj, mut h) = opened(ScriptedDialogs::default());
    h.get_by_label("Export\u{2026}").click();
    settle(&mut h);
    assert!(h.state().export.open);
    let out = dir.path().join("out-editor");
    h.state_mut().export.out = out.display().to_string();
    // A leftover with an alpha channel in the folder is reported with the export's notes.
    std::fs::create_dir_all(out.join("play-store/play-phone/en")).unwrap();
    image::RgbaImage::new(1080, 1920).save(out.join("play-store/play-phone/en/01-old.png")).unwrap();
    h.state_mut().export.sizes = ["ios-iphone-6.9", "play-feature"].into_iter().collect();
    settle(&mut h);
    let b = h.get_by_role_and_label(Role::Button, "Export");
    b.click();
    settle(&mut h);
    // Even an inline export hands its result over through a thread, whose start can lag on a busy runner.
    for _ in 0..200 {
        if h.state().export.last.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
        h.run();
    }
    let last = h.state().export.last.clone();
    let Some(Ok((n, _, notes))) = last else { panic!("export failed: {last:?}") };
    assert!(notes.iter().any(|m| m.ends_with("01-old.png: has an alpha channel; the stores take opaque images only")), "{notes:?}");
    // One feature graphic (only the first screen renders at it) plus four screens, in two locales.
    assert_eq!(n, 10);

    let (project, base) = shotsmith_core::Project::load(&proj.join("shotsmith.json")).unwrap();
    let opts = ExportOptions { sizes: Some(vec!["ios-iphone-6.9".into(), "play-feature".into()]), landscape: Some(false), ..Default::default() };
    let jobs = export::plan(&project, &opts).unwrap();
    let cli_out = dir.path().join("out-cli");
    export::run(&project, &base, &jobs, &cli_out, 2, &|_, _| {}).unwrap();
    for j in &jobs {
        assert_eq!(std::fs::read(out.join(&j.path)).unwrap(), std::fs::read(cli_out.join(&j.path)).unwrap(), "{}", j.path.display());
    }
}

#[test]
fn export_can_write_the_fastlane_layout() {
    let (dir, _proj, mut h) = opened(ScriptedDialogs::default());
    h.get_by_label("Export\u{2026}").click();
    settle(&mut h);
    let out = dir.path().join("app");
    h.state_mut().export.out = out.display().to_string();
    h.state_mut().export.sizes = ["ios-iphone-6.9", "play-phone"].into_iter().collect();
    settle(&mut h);
    h.get_by_label("fastlane folders (deliver and supply)").click();
    settle(&mut h);
    assert!(h.state().export.fastlane);
    h.get_by_role_and_label(Role::Button, "Export").click();
    settle(&mut h);
    for _ in 0..200 {
        if h.state().export.last.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
        h.run();
    }
    let last = h.state().export.last.clone();
    let Some(Ok((n, _, _))) = last else { panic!("export failed: {last:?}") };
    assert_eq!(n, 16);
    assert!(out.join("fastlane/screenshots/de-DE/ios-iphone-6.9-02-activity.png").is_file());
    assert!(out.join("fastlane/metadata/android/en-US/images/phoneScreenshots/01-today.png").is_file());
}

/// Serves one canned font and one license, whatever the URL.
struct CannedFonts {
    font: Vec<u8>,
}

impl shotsmith_core::fonts::Fetcher for CannedFonts {
    fn get(&self, _url: &str, name: &str) -> Result<Vec<u8>, String> {
        Ok(if name.ends_with(".txt") { b"license".to_vec() } else { self.font.clone() })
    }
}

fn test_pack() -> &'static shotsmith_core::fonts::Pack {
    use shotsmith_core::fonts::{File, License, Pack, sha256_hex};
    let files: &'static [File] = Box::leak(Box::new([File {
        name: "Test-Regular.ttf",
        url: "https://example.invalid/t.ttf",
        sha256: Box::leak(sha256_hex(b"the font").into_boxed_str()),
        bytes: 8,
    }]));
    Box::leak(Box::new(Pack {
        id: "test",
        label: "Test Sans",
        family: "Test Sans",
        scripts: &[shotsmith_core::scripts::Script::Arabic],
        files,
        copyright: "Copyright Test",
        license: License {
            name: "OFL",
            file: "Test-OFL.txt",
            url: "https://example.invalid/OFL.txt",
            sha256: Box::leak(sha256_hex(b"license").into_boxed_str()),
            bytes: 7,
        },
        source: "https://example.invalid",
    }))
}

#[test]
fn recommended_fonts_download_only_on_request_and_are_added_to_the_project() {
    let (_dir, proj, mut h) = opened(ScriptedDialogs::default());
    h.state_mut().fonts_window.packs = std::slice::from_ref(test_pack());
    h.state_mut().fonts_window.inline = true;
    h.state_mut().fonts_window.fetcher = Arc::new(CannedFonts { font: b"the font".to_vec() });
    settle(&mut h);
    h.get_by_label("Project").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Project").click();
    settle(&mut h);
    h.get_by_label("Recommended fonts\u{2026}").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Recommended fonts\u{2026}").click();
    settle(&mut h);
    assert!(h.state().fonts_window.open);
    assert!(!proj.join("assets/fonts").exists() && h.state().project().unwrap().fonts.is_empty(), "opening the window downloads nothing");
    h.get_by_label("Download 0.0 MB").click();
    for _ in 0..100 {
        if h.state().fonts_window.last.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.run();
    }
    assert!(matches!(h.state().fonts_window.last, Some(Ok(_))), "{:?}", h.state().fonts_window.last);
    assert_eq!(h.state().project().unwrap().fonts, ["assets/fonts/Test-Regular.ttf"]);
    let fonts_dir = h.state().doc.as_ref().unwrap().dir().join("assets/fonts");
    assert_eq!(std::fs::read(fonts_dir.join("Test-Regular.ttf")).unwrap(), b"the font");
    assert_eq!(std::fs::read(fonts_dir.join("Test-OFL.txt")).unwrap(), b"license");
    settle(&mut h);
    let _ = h.get_by_label("Installed");
}

#[test]
fn a_font_download_that_does_not_match_is_refused() {
    let (_dir, _proj, mut h) = opened(ScriptedDialogs::default());
    h.state_mut().fonts_window.packs = std::slice::from_ref(test_pack());
    h.state_mut().fonts_window.inline = true;
    h.state_mut().fonts_window.fetcher = Arc::new(CannedFonts { font: b"tampered".to_vec() });
    h.state_mut().fonts_window.open = true;
    settle(&mut h);
    h.get_by_label("Download 0.0 MB").click();
    for _ in 0..100 {
        if h.state().fonts_window.last.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
        h.run();
    }
    let Some(Err(e)) = h.state().fonts_window.last.clone() else { panic!("{:?}", h.state().fonts_window.last) };
    assert!(e.contains("does not match the pinned checksum"), "{e}");
    assert!(h.state().project().unwrap().fonts.is_empty());
}

#[test]
fn save_clears_the_dirty_state_and_writes_the_file() {
    let (_d, proj, mut h) = opened(ScriptedDialogs::default());
    h.state_mut().doc.as_mut().unwrap().project.screens[1].headline = Localized::All("Changed".into());
    settle(&mut h);
    assert!(h.state().doc.as_ref().unwrap().is_dirty());
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::S);
    settle(&mut h);
    assert!(!h.state().doc.as_ref().unwrap().is_dirty());
    let (p, _) = shotsmith_core::Project::load(&proj.join("shotsmith.json")).unwrap();
    assert_eq!(p.screens[1].headline, Localized::All("Changed".into()));
}

#[test]
fn autosaved_work_is_offered_for_recovery() {
    let (_dir, proj) = example();
    let mut doc = Document::open(&proj).unwrap();
    doc.project.name = "Recovered".into();
    doc.autosave().unwrap();
    let mut ed = editor(ScriptedDialogs::default());
    ed.open(&proj);
    let mut h = harness(ed);
    h.get_by_label("Restore").click();
    settle(&mut h);
    assert_eq!(h.state().project().unwrap().name, "Recovered");
    assert!(h.state().doc.as_ref().unwrap().is_dirty());
}

#[test]
fn a_new_project_is_created_from_the_welcome_screen() {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("fresh");
    let mut h = harness(editor(ScriptedDialogs { folders: vec![target.clone()], ..Default::default() }));
    h.get_by_label("New project\u{2026}").click();
    settle(&mut h);
    h.get_by_label("Choose folder and create\u{2026}").click();
    settle(&mut h);
    assert!(target.join("shotsmith.json").is_file());
    assert_eq!(h.state().project().unwrap().screens.len(), 4);
    assert!(h.state().canvas.has_image());
}

#[test]
fn unsaved_changes_are_confirmed_before_opening_another_project() {
    let (other_dir, other) = example();
    let dialogs = ScriptedDialogs { files: vec![other.join("shotsmith.json")], ..Default::default() };
    let (_d, _p, mut h) = opened(dialogs);
    h.state_mut().doc.as_mut().unwrap().project.name = "Dirty".into();
    settle(&mut h);
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::O);
    settle(&mut h);
    h.get_by_label("Don\u{2019}t save").click();
    settle(&mut h);
    let file = h.state().doc.as_ref().unwrap().file().to_path_buf();
    assert!(file.starts_with(std::path::absolute(other_dir.path()).unwrap()), "{}", file.display());
}

#[test]
fn dragging_a_thumbnail_reorders_the_screens() {
    let (_d, _p, mut h) = opened(ScriptedDialogs::default());
    let first = h.get_by_label("1 \u{b7} today").rect();
    let third = h.get_by_label("3 \u{b7} insights").rect();
    // Grab the first thumbnail (above its label) and drop it past the third.
    let from = first.center() - vec2(0.0, 40.0);
    let by = vec2(third.right() + 2.0 - from.x, 0.0);
    h.event(Event::PointerMoved(from));
    h.step();
    h.event(Event::PointerButton { pos: from, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.step();
    for k in 1..=4 {
        h.event(Event::PointerMoved(from + by * (k as f32 / 4.0)));
        h.step();
    }
    h.event(Event::PointerButton { pos: from + by, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    settle(&mut h);
    let ids: Vec<String> = h.state().project().unwrap().screens.iter().map(|s| s.id.clone()).collect();
    assert_eq!(ids, ["activity", "insights", "today", "profile"]);
    assert_eq!(h.state().screen, 2);
}

#[test]
fn a_screenshot_changed_on_disk_re_renders_the_preview() {
    let (_d, proj, mut h) = opened(ScriptedDialogs::default());
    let before = h.state().canvas.outline.clone().unwrap().shot.unwrap().0;
    assert!(before.h > before.w * 1.5, "the sample screenshot is tall");
    write_png(&proj.join("assets/phone-today.png"), 900, 900);
    // Files are polled about once a second.
    std::thread::sleep(shotsmith_editor::app::FILE_CHECK_EVERY + std::time::Duration::from_millis(100));
    settle(&mut h);
    let after = h.state().canvas.outline.clone().unwrap().shot.unwrap().0;
    assert!((after.w - after.h).abs() <= 1.0, "now square: {after:?}");
    assert!(!h.state().doc.as_ref().unwrap().is_dirty(), "a file change is not an edit");
}

#[test]
fn device_frames_are_picked_in_the_inspector_and_frame_images_find_their_screen() {
    use shotsmith_core::project::{Cutout, FrameKind};
    let src = tempfile::tempdir().unwrap();
    let frame_png = src.path().join("my-frame.png");
    let mut img = image::RgbaImage::from_pixel(300, 600, image::Rgba([90, 90, 90, 255]));
    for y in 40..560 {
        for x in 30..270 {
            img.put_pixel(x, y, image::Rgba([0, 0, 0, 0]));
        }
    }
    img.save(&frame_png).unwrap();
    let (_d, proj, mut h) = opened(ScriptedDialogs { images: vec![vec![frame_png]], ..Default::default() });
    assert_eq!(h.state().selection, Element::Shot);
    h.get_by_label("Frame").click();
    settle(&mut h);
    h.get_by_label("Phone").click();
    settle(&mut h);
    h.get_by_label("Camera cutout").click();
    settle(&mut h);
    h.get_by_label("Pill").click();
    settle(&mut h);
    let f = h.state().project().unwrap().template.shot.frame.clone();
    assert_eq!((f.kind, f.cutout), (FrameKind::Phone, Cutout::Pill));
    assert!(h.state().canvas.error.is_none(), "{:?}", h.state().canvas.error);

    h.get_by_label("Tilt right").click();
    settle(&mut h);
    assert_eq!(h.state().project().unwrap().template.shot.rotation, 8.0);

    h.get_by_label("Frame").click();
    settle(&mut h);
    h.get_by_label("Frame image").click();
    settle(&mut h);
    let f = h.state().project().unwrap().template.shot.frame.clone();
    assert_eq!(f.kind, FrameKind::Image);
    assert_eq!(f.path.as_deref(), Some("assets/frames/my-frame.png"));
    assert!(proj.join("assets/frames/my-frame.png").is_file(), "imported into the project");
    let s = f.screen.unwrap();
    assert_eq!((s.x, s.y, s.w, s.h), (30.0, 40.0, 240.0, 520.0));
    assert!(h.state().canvas.error.is_none(), "{:?}", h.state().canvas.error);

    h.get_by_label("Adjust screen area\u{2026}").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Adjust screen area\u{2026}").click();
    settle(&mut h);
    assert!(h.state().frame_window.open);
    h.get_by_label("Done").click();
    settle(&mut h);
    assert!(!h.state().frame_window.open);
}

#[test]
fn group_screenshots_are_added_in_the_inspector_and_arranged() {
    use shotsmith_core::project::Arrangement;
    let src = tempfile::tempdir().unwrap();
    let extra = src.path().join("extra.png");
    image::RgbaImage::from_pixel(300, 600, image::Rgba([20, 200, 90, 255])).save(&extra).unwrap();
    let (_d, proj, mut h) = opened(ScriptedDialogs { images: vec![vec![extra]], ..Default::default() });
    // The example's first screen already has a full group; use the second.
    h.state_mut().screen = 1;
    settle(&mut h);
    // The Screen section is below the fold: scroll the button into view first.
    h.get_by_label("Add to group\u{2026}").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Add to group\u{2026}").click();
    settle(&mut h);
    let s = &h.state().project().unwrap().screens[1];
    assert_eq!(s.group.len(), 1);
    assert!(proj.join("assets/extra.png").is_file());
    assert_eq!(h.state().canvas.outline.as_ref().unwrap().others.len(), 1, "the preview shows the group");
    h.get_by_label("Arrangement").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Arrangement").click();
    settle(&mut h);
    h.get_by_label("Fan (sides tilted)").click();
    settle(&mut h);
    assert_eq!(h.state().project().unwrap().template.shot.arrangement, Arrangement::Fan);
    let o = h.state().canvas.outline.clone().unwrap();
    assert!(o.others[0].1 != o.shot.unwrap().1, "fanned out");
}

#[test]
fn a_panorama_is_switched_on_in_the_screen_section() {
    let (_d, _proj, mut h) = opened(ScriptedDialogs::default());
    h.get_by_label("Panorama").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Panorama").click();
    settle(&mut h);
    h.get_by_label("2 screens").click();
    settle(&mut h);
    let p = h.state().project().unwrap();
    assert_eq!(p.screens[0].panorama, 2);
    assert_eq!(p.panorama_range(1), Some(0..2));
    assert!(h.state().canvas.error.is_none(), "{:?}", h.state().canvas.error);
}

#[test]
fn translations_window_exports_and_imports_text() {
    let out = tempfile::tempdir().unwrap();
    let csv = out.path().join("text.csv");
    let (_d, _proj, mut h) = opened(ScriptedDialogs { texts: vec![csv.clone(), csv.clone()], ..Default::default() });
    h.get_by_label("Project").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Project").click();
    settle(&mut h);
    h.get_by_label("Translations\u{2026}").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Translations\u{2026}").click();
    settle(&mut h);
    assert!(h.state().text_window.open);
    let _ = h.get_by_label("today.headline");
    h.get_by_label("Export text\u{2026}").click();
    settle(&mut h);
    let text = std::fs::read_to_string(&csv).unwrap();
    assert!(text.starts_with("key,en,de\ntoday.headline,"), "{text}");
    std::fs::write(&csv, "key,en,fr\ntoday.headline,,Votre journée\n").unwrap();
    h.get_by_label("Import text\u{2026}").click();
    settle(&mut h);
    let p = h.state().project().unwrap();
    assert_eq!(p.screens[0].headline.get("fr", "en"), Some("Votre journée"));
    assert!(p.export_locales().contains(&"fr".to_string()));
    let status = h.state().status.as_ref().unwrap().text.clone();
    assert!(status.contains("Imported 1 strings, added fr"), "{status}");
    // The grid now has a French column with the imported text and a missing-only filter.
    assert!(h.query_all_by_label("fr").count() >= 1);
    h.get_by_label("Only missing").click();
    settle(&mut h);
    assert!(h.state().text_window.missing_only);
}

#[test]
fn translations_window_reads_and_writes_apple_strings() {
    let out = tempfile::tempdir().unwrap();
    let en = out.path().join("Localizable.strings");
    let fr = out.path().join("fr.lproj/Localizable.strings");
    std::fs::create_dir_all(fr.parent().unwrap()).unwrap();
    std::fs::write(&fr, "/* from Xcode */\n\"today.headline\" = \"Votre journ\\U00e9e\";\n").unwrap();
    let (_d, _proj, mut h) = opened(ScriptedDialogs { texts: vec![en.clone(), fr.clone()], ..Default::default() });
    h.get_by_label("Project").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Project").click();
    settle(&mut h);
    h.get_by_label("Translations\u{2026}").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Translations\u{2026}").click();
    settle(&mut h);
    // Exported in the locale on the canvas (en), one line per string.
    h.get_by_label("Export text\u{2026}").click();
    settle(&mut h);
    let text = std::fs::read_to_string(&en).unwrap();
    assert!(text.contains("\"today.headline\" = \""), "{text}");
    assert!(!text.contains("key,en"), "{text}");
    // Imported from fr.lproj: the folder names the locale.
    h.get_by_label("Import text\u{2026}").click();
    settle(&mut h);
    let p = h.state().project().unwrap();
    assert_eq!(p.screens[0].headline.get("fr", "en"), Some("Votre journée"));
}

#[test]
fn a_screen_gets_its_own_screenshot_in_another_locale() {
    let extra = tempfile::tempdir().unwrap();
    let de_png = extra.path().join("today-de.png");
    write_png(&de_png, 400, 800);
    let (_d, _proj, mut h) = opened(ScriptedDialogs { images: vec![vec![de_png]], ..Default::default() });
    assert!(h.query_by_label("Use a de screenshot\u{2026}").is_none(), "only shown for a non-default locale");
    h.state_mut().locale = "de".into();
    settle(&mut h);
    h.get_by_label("Use a de screenshot\u{2026}").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Use a de screenshot\u{2026}").click();
    settle(&mut h);
    let s = &h.state().project().unwrap().screens[0];
    assert_eq!(s.by_locale["de"].screenshot, Some(shotsmith_core::project::ScreenshotRef::Path("assets/today-de.png".into())));
    h.get_by_label("Use the en screenshot").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Use the en screenshot").click();
    settle(&mut h);
    assert!(h.state().project().unwrap().screens[0].by_locale.is_empty());
}

#[test]
fn text_contrast_notes_show_in_problems_and_auto_color_fixes_them() {
    let (_d, _proj, mut h) = opened(ScriptedDialogs::default());
    h.state_mut().selection = Element::Headline;
    h.state_mut().doc.as_mut().unwrap().project.template.background =
        shotsmith_core::project::Background::Solid { color: shotsmith_core::Color::rgb(0xf6, 0xf6, 0xf2) };
    settle(&mut h);
    let notes = h.state().canvas.outline.as_ref().unwrap().notes.clone();
    assert!(notes.iter().any(|n| n.starts_with("headline: low contrast")), "{notes:?}");
    h.state_mut().show_issues = true;
    settle(&mut h);
    assert!(h.query_by_label("In this preview").is_some());
    h.get_by_label("Auto color").click();
    settle(&mut h);
    assert!(h.state().project().unwrap().template.headline.auto_color);
    settle(&mut h);
    let notes = h.state().canvas.outline.as_ref().unwrap().notes.clone();
    assert!(!notes.iter().any(|n| n.starts_with("headline")), "{notes:?}");
}

#[test]
fn text_limits_and_shrink_to_fit_from_the_layout_section() {
    let (_d, _proj, mut h) = opened(ScriptedDialogs::default());
    {
        let p = &mut h.state_mut().doc.as_mut().unwrap().project;
        p.screens[0].headline = Localized::All("A headline that is too long for two lines here".into());
        p.template.headline.max_lines = Some(2);
    }
    settle(&mut h);
    let notes = h.state().canvas.outline.as_ref().unwrap().notes.clone();
    assert!(notes.iter().any(|n| n.starts_with("headline: more lines")), "{notes:?}");
    h.get_by_label("Layout").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Layout").click();
    settle(&mut h);
    h.get_by_label("Shrink text to fit").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Shrink text to fit").click();
    settle(&mut h);
    assert!(h.state().project().unwrap().template.text.shrink);
    settle(&mut h);
    let notes = h.state().canvas.outline.as_ref().unwrap().notes.clone();
    assert!(!notes.iter().any(|n| n.starts_with("headline: more lines")), "{notes:?}");
}

#[test]
fn badges_are_added_edited_and_removed_in_the_screen_section() {
    let (_d, _proj, mut h) = opened(ScriptedDialogs::default());
    h.get_by_label("Add badge").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Add badge").click();
    settle(&mut h);
    assert_eq!(h.state().project().unwrap().screens[0].badges.len(), 1);
    h.get_by_label("Points at the screenshot").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Points at the screenshot").click();
    settle(&mut h);
    assert!(h.state().project().unwrap().screens[0].badges[0].pointer.is_some());
    settle(&mut h);
    assert!(h.state().canvas.outline.is_some());
    h.get_by_label("Remove badge 1").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Remove badge 1").click();
    settle(&mut h);
    assert!(h.state().project().unwrap().screens[0].badges.is_empty());
}

#[test]
fn the_view_menu_switches_between_the_brand_themes() {
    let mut h = harness(editor(ScriptedDialogs::default()));
    assert!(h.ctx.style_of(h.ctx.theme()).visuals.dark_mode, "dark is the default");
    assert_eq!(h.ctx.style_of(h.ctx.theme()).visuals.panel_fill, shotsmith_editor::theme::palette::MILL_SCALE);
    assert_eq!(h.query_all_by_label("Shotsmith").count(), 2, "the title bar mark and the welcome lockup");
    h.get_by_label("View").click();
    settle(&mut h);
    h.get_by_label("Light").click();
    settle(&mut h);
    assert_eq!(h.state().theme, egui::ThemePreference::Light);
    assert!(!h.ctx.style_of(h.ctx.theme()).visuals.dark_mode);
    assert_eq!(h.ctx.style_of(h.ctx.theme()).visuals.extreme_bg_color, shotsmith_editor::theme::palette::BRIGHT_STEEL);
}

fn click_at(h: &mut Harness<'_, Editor>, pos: Pos2) {
    h.event(Event::PointerMoved(pos));
    h.step();
    h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.step();
    h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    settle(h);
}

/// Picks the row that holds the Remove button at `r` the way a person would: a click on the row's first
/// label, or beside the button when the row has no label (egui widens a button's click area a little).
fn pick_at(h: &mut Harness<'_, Editor>, r: egui::Rect) {
    use egui_kittest::kittest::by;
    let label = h
        .query_all(by().role(Role::Label))
        .map(|n| n.rect())
        .filter(|l| l.left() > 400.0 && l.right() < r.left() && (l.center().y - r.center().y).abs() < 4.0)
        .min_by(|a, b| a.left().total_cmp(&b.left()));
    let at = label.map_or(pos2(r.right() + 12.0, r.center().y), |l| pos2(l.left() + 2.0, r.center().y));
    click_at(h, at);
}

/// Picks the row that holds the Remove button `label`.
fn pick_row(h: &mut Harness<'_, Editor>, label: &str) {
    h.get_by_label(label).scroll_to_me();
    settle(h);
    let r = h.get_by_label(label).rect();
    pick_at(h, r);
}

/// The inspector's plain "Remove" buttons (not the screen strip's), top to bottom.
fn inspector_removes(h: &Harness<'_, Editor>) -> Vec<egui::Rect> {
    let mut v: Vec<egui::Rect> = h.query_all_by_label("Remove").map(|n| n.rect()).filter(|r| r.left() > 400.0).collect();
    v.sort_by(|a, b| a.top().total_cmp(&b.top()));
    v
}

fn press(h: &mut Harness<'_, Editor>, key: egui::Key) {
    h.key_press(key);
    settle(h);
}

#[test]
fn delete_and_backspace_remove_the_picked_item_wherever_there_is_a_remove_button() {
    use egui::Key::{Backspace, Delete};
    use shotsmith_core::project::{Background, ScreenshotRef};
    use shotsmith_editor::pick::Pick;
    let (_d, _p, mut h) = opened(ScriptedDialogs::default());
    let project = |h: &Harness<'_, Editor>| h.state().project().unwrap().clone();
    {
        let p = &mut h.state_mut().doc.as_mut().unwrap().project;
        p.fonts.push("fonts/one.ttf".into());
        p.fonts.push("fonts/two.ttf".into());
        let path = p.screens[0].screenshot.paths()[0].to_string();
        p.screens[0].screenshot = ScreenshotRef::ByClass([("default".to_string(), path.clone()), ("tablet".to_string(), path)].into());
        p.screens[0].badges.push(shotsmith_core::project::Badge::new("New", 0.5, 0.06));
    }
    settle(&mut h);

    // Screens: a click in the strip picks the current screen; the strip stays picked after a removal.
    let n = project(&h).screens.len();
    h.get_by_label("2 \u{b7} activity").click();
    settle(&mut h);
    assert_eq!(h.state().picker.picked, Some(Pick::Screen));
    press(&mut h, Delete);
    let ids: Vec<String> = project(&h).screens.iter().map(|s| s.id.clone()).collect();
    assert_eq!(ids.len(), n - 1);
    assert!(!ids.contains(&"activity".to_string()));
    press(&mut h, Backspace);
    assert_eq!(project(&h).screens.len(), n - 2, "Backspace removes the screen that became current");
    // Each removal is its own undo step, like the Remove button.
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
    settle(&mut h);
    assert_eq!(project(&h).screens.len(), n - 1);
    h.key_press_modifiers(Modifiers::COMMAND, egui::Key::Z);
    settle(&mut h);
    assert_eq!(project(&h).screens.len(), n);
    assert_eq!(h.state().picker.picked, None, "undo forgets the pick");
    h.state_mut().screen = 0;
    settle(&mut h);

    // A per-class screenshot of the screen.
    h.query_all_by_label("Replace\u{2026}").next().unwrap().scroll_to_me();
    settle(&mut h);
    let r = inspector_removes(&h)[0];
    pick_at(&mut h, r);
    assert_eq!(h.state().picker.picked, Some(Pick::ScreenshotClass("tablet".into())));
    press(&mut h, Delete);
    let ScreenshotRef::ByClass(m) = &project(&h).screens[0].screenshot else { panic!() };
    assert_eq!(m.keys().collect::<Vec<_>>(), ["default"]);
    assert_eq!(h.state().picker.picked, None, "the next row does not inherit the pick");

    // Group screenshots (the example's first screen has two).
    let second = project(&h).screens[0].group[1].clone();
    h.get_by_label("Group").scroll_to_me();
    settle(&mut h);
    let rows = inspector_removes(&h);
    assert_eq!(rows.len(), 2, "the two group rows");
    pick_at(&mut h, rows[0]);
    assert_eq!(h.state().picker.picked, Some(Pick::Group(0)));
    press(&mut h, Backspace);
    assert_eq!(project(&h).screens[0].group, [second]);

    // Badges.
    pick_row(&mut h, "Remove badge 1");
    assert_eq!(h.state().picker.picked, Some(Pick::Badge(0)));
    press(&mut h, Delete);
    assert!(project(&h).screens[0].badges.is_empty());

    // Locales (not the default one) and fonts, in the Project section.
    h.get_by_label("Project").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Project").click();
    settle(&mut h);
    pick_row(&mut h, "Remove de");
    assert_eq!(h.state().picker.picked, Some(Pick::Locale("de".into())));
    press(&mut h, Backspace);
    assert_eq!(project(&h).export_locales(), ["en"]);
    h.get_by_label("Add font\u{2026}").scroll_to_me();
    settle(&mut h);
    let r = *inspector_removes(&h).last().unwrap();
    pick_at(&mut h, r);
    assert_eq!(h.state().picker.picked, Some(Pick::Font(1)));
    press(&mut h, Delete);
    assert_eq!(project(&h).fonts, ["fonts/one.ttf"]);

    // Background gradient stops (only while there are more than two).
    h.get_by_label_contains("Background").click();
    settle(&mut h);
    h.get_by_label("Sunset").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Sunset").click();
    settle(&mut h);
    pick_row(&mut h, "Remove stop 2");
    assert_eq!(h.state().picker.picked, Some(Pick::Stop(1)));
    press(&mut h, Delete);
    let Background::Linear { stops, .. } = &project(&h).template.background else { panic!() };
    assert_eq!(stops.len(), 2);
    assert!(h.query_by_label("Remove stop 1").is_none(), "two stops cannot be removed");

    // A click outside every row clears the pick, and then the keys do nothing.
    pick_row(&mut h, "Add stop");
    let before = project(&h);
    press(&mut h, Delete);
    press(&mut h, Backspace);
    assert_eq!(project(&h), before);
}

#[test]
fn backspace_while_typing_edits_the_text_and_removes_nothing() {
    use shotsmith_editor::pick::Pick;
    let (_d, _p, mut h) = opened(ScriptedDialogs::default());
    h.state_mut().doc.as_mut().unwrap().project.screens[0].badges.push(shotsmith_core::project::Badge::new("New", 0.5, 0.06));
    settle(&mut h);
    // Clicking into the badge's text field picks the badge and focuses the field.
    h.get_by_label("Badge text (en)").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Badge text (en)").click();
    settle(&mut h);
    assert_eq!(h.state().picker.picked, Some(Pick::Badge(0)));
    h.key_press(egui::Key::End);
    settle(&mut h);
    h.key_press(egui::Key::Backspace);
    settle(&mut h);
    h.key_press(egui::Key::Delete);
    settle(&mut h);
    let badges = &h.state().project().unwrap().screens[0].badges;
    assert_eq!(badges.len(), 1, "typing never removes the item");
    assert_eq!(badges[0].text.get("en", "en"), Some("Ne"), "Backspace went to the text field");
    // The screen strip's keys are ignored while typing too.
    h.get_by_label("Screen id").scroll_to_me();
    settle(&mut h);
    h.get_by_label("Screen id").click();
    settle(&mut h);
    h.key_press(egui::Key::End);
    settle(&mut h);
    h.key_press(egui::Key::Backspace);
    settle(&mut h);
    assert_eq!(h.state().project().unwrap().screens.len(), 4);
    assert_eq!(h.state().project().unwrap().screens[0].id, "toda");
    // Once the field lets go of the keyboard, Delete removes the picked badge.
    h.event(Event::Key { key: egui::Key::Escape, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE });
    settle(&mut h);
    pick_row(&mut h, "Remove badge 1");
    h.key_press(egui::Key::Delete);
    settle(&mut h);
    assert!(h.state().project().unwrap().screens[0].badges.is_empty());
}
