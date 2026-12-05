//! Pixel-level tests of the renderer: what lands where, determinism and store rules.

use std::path::Path;
use std::sync::Arc;

use image::{GenericImageView, RgbImage, Rgba, RgbaImage};
use shotsmith_core::color::Color;
use shotsmith_core::export::{self, ExportOptions};
use shotsmith_core::project::{
    Background, Badge, BadgeKind, Bleed, Frame, FrameKind, LocaleOverride, Localized, Pointer, Project, Screen, ScreenshotRef, Scrim, ScrimKind,
    Severity, Shadow, ShotOverride, Stop,
};
use shotsmith_core::sizes;
use shotsmith_core::{Assets, Renderer, encode_png};

const BLUE: Color = Color::rgb(0, 0, 255);
const RED: [u8; 3] = [255, 0, 0];

/// A project directory with one 400x800 red screenshot and a plain template: blue background,
/// no shadow, square corners, screenshot fully inside with 100 units of padding.
fn fixture() -> (tempfile::TempDir, Project) {
    let dir = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(dir.path().join("assets")).unwrap();
    RgbaImage::from_pixel(400, 800, Rgba([255, 0, 0, 255])).save(dir.path().join("assets/shot.png")).unwrap();
    let mut p = Project::new("T");
    p.template.background = Background::Solid { color: BLUE };
    p.template.shot.shadow = Shadow { dx: 0.0, dy: 0.0, blur: 0.0, color: Color::rgba(0, 0, 0, 0) };
    p.template.shot.radius = 0.0;
    p.template.shot.padding = 100.0;
    p.template.shot.bleed = Bleed::None;
    p.screens.push(Screen {
        id: "one".into(),
        screenshot: ScreenshotRef::Path("assets/shot.png".into()),
        group: Vec::new(),
        headline: Localized::default(),
        subtitle: Localized::default(),
        background: None,
        shot: None,
        text: None,
        sizes: Some(vec!["app-store".into(), "play-store".into()]),
        panorama: 1,
        by_locale: Default::default(),
        badges: Vec::new(),
    });
    (dir, p)
}

fn render(dir: &Path, p: &Project, size: &str, locale: &str) -> RgbImage {
    let mut r = Renderer::new(p, Arc::new(Assets::new(dir))).unwrap();
    r.render(&p.screens[0], sizes::find(size).unwrap(), locale, false).unwrap()
}

fn px(img: &RgbImage, x: u32, y: u32) -> [u8; 3] {
    img.get_pixel(x, y).0
}

#[test]
fn renders_background_padding_and_screenshot_in_the_right_places() {
    let (dir, p) = fixture();
    let img = render(dir.path(), &p, "ios-iphone-6.9", "en");
    assert_eq!(img.dimensions(), (1320, 2868));
    assert_eq!(px(&img, 5, 5), [0, 0, 255], "background in the corner");
    assert_eq!(px(&img, 660, 1434), RED, "screenshot in the middle");
    // Padding is 100 units = 132 px. The 1:2 screenshot is width-limited: 1320 - 264 = 1056 wide and
    // 2112 tall, centered vertically (top edge at 378, bottom edge at 2490).
    assert_eq!(px(&img, 132 + 3, 1434), RED);
    assert_eq!(px(&img, 132 - 3, 1434), [0, 0, 255]);
    assert_eq!(px(&img, 660, 378 + 3), RED);
    assert_eq!(px(&img, 660, 378 - 3), [0, 0, 255]);
    assert_eq!(px(&img, 660, 2490 - 3), RED);
    assert_eq!(px(&img, 660, 2490 + 3), [0, 0, 255]);
}

#[test]
fn corner_radius_cuts_the_corners_only() {
    let (dir, mut p) = fixture();
    p.template.shot.radius = 200.0;
    let img = render(dir.path(), &p, "ios-iphone-6.9", "en");
    assert_eq!(px(&img, 132 + 2, 378 + 2), [0, 0, 255], "corner is cut away");
    assert_eq!(px(&img, 132 + 2, 1434), RED, "edge midpoints stay");
    assert_eq!(px(&img, 660, 378 + 2), RED);
}

#[test]
fn shadow_darkens_the_background_below_the_screenshot() {
    let (dir, mut p) = fixture();
    let plain = render(dir.path(), &p, "ios-iphone-6.9", "en");
    p.template.shot.shadow = Shadow { dx: 0.0, dy: 30.0, blur: 60.0, color: Color::rgba(0, 0, 0, 200) };
    let shadowed = render(dir.path(), &p, "ios-iphone-6.9", "en");
    // Just below the screenshot's bottom edge (y = 2490).
    let (x, y) = (660, 2490 + 12);
    assert_eq!(px(&plain, x, y), [0, 0, 255]);
    assert!(px(&shadowed, x, y)[2] < 200, "{:?}", px(&shadowed, x, y));
    // Far from the shot nothing changed.
    assert_eq!(px(&shadowed, 3, 3), [0, 0, 255]);
    // The shot itself is unchanged.
    assert_eq!(px(&shadowed, 660, 1434), RED);
}

#[test]
fn tilt_moves_corners_and_keeps_the_center() {
    let (dir, mut p) = fixture();
    p.screens[0].shot = Some(ShotOverride { rotation: Some(20.0), ..Default::default() });
    let img = render(dir.path(), &p, "ios-iphone-6.9", "en");
    assert_eq!(px(&img, 660, 1434), RED);
    // The untilted top-left corner area is no longer covered by the shot.
    assert_eq!(px(&img, 132 + 4, 378 + 4), [0, 0, 255]);
}

#[test]
fn offset_and_scale_move_and_resize_the_screenshot() {
    let (dir, mut p) = fixture();
    p.screens[0].shot = Some(ShotOverride { scale: Some(0.5), offset_x: Some(200.0), ..Default::default() });
    let img = render(dir.path(), &p, "ios-iphone-6.9", "en");
    // Center moved right by 200 units = 264 px.
    assert_eq!(px(&img, 660 + 264, 1434), RED);
    assert_eq!(px(&img, 660 + 264, 1434 - 500), RED);
    assert_eq!(px(&img, 660 + 264, 1434 - 600), [0, 0, 255], "half-size shot is only 1056 px tall");
    assert_eq!(px(&img, 660 - 400, 1434), [0, 0, 255]);
}

#[test]
fn bleed_edge_runs_off_the_canvas_bottom() {
    let (dir, mut p) = fixture();
    p.template.shot.bleed = Bleed::Edge;
    let img = render(dir.path(), &p, "ios-iphone-6.9", "en");
    // Width = 1320 - 2*132 = 1056 -> height 2112 < available, so it is centered (no bleed needed).
    assert_eq!(px(&img, 660, 1434), RED);
    assert_eq!(px(&img, 660, 2868 - 3), [0, 0, 255]);
    // A taller screenshot does bleed.
    RgbaImage::from_pixel(400, 1200, Rgba([255, 0, 0, 255])).save(dir.path().join("assets/tall.png")).unwrap();
    p.screens[0].screenshot = ScreenshotRef::Path("assets/tall.png".into());
    let img = render(dir.path(), &p, "ios-iphone-6.9", "en");
    assert_eq!(px(&img, 660, 2868 - 1), RED, "reaches the bottom edge");
    assert_eq!(px(&img, 660, 132 - 3), [0, 0, 255]);
    assert_eq!(px(&img, 660, 132 + 3), RED, "starts one padding below the top when there is no text");
}

#[test]
fn gradient_background_runs_between_its_stops() {
    let (dir, mut p) = fixture();
    p.template.background = Background::Linear {
        angle: 180.0,
        stops: vec![Stop { at: 0.0, color: Color::rgb(255, 255, 255) }, Stop { at: 1.0, color: Color::rgb(0, 0, 0) }],
    };
    let img = render(dir.path(), &p, "ios-iphone-6.9", "en");
    assert!(px(&img, 5, 2).iter().all(|&c| c > 250));
    assert!(px(&img, 5, 2865).iter().all(|&c| c < 5));
}

#[test]
fn image_background_covers_and_dims() {
    let (dir, mut p) = fixture();
    RgbaImage::from_pixel(100, 100, Rgba([0, 200, 0, 255])).save(dir.path().join("assets/bg.png")).unwrap();
    p.template.background = Background::Image { path: "assets/bg.png".into(), fit: Default::default(), dim: 0.0, color: Color::BLACK };
    let img = render(dir.path(), &p, "ios-iphone-6.9", "en");
    assert_eq!(px(&img, 5, 5), [0, 200, 0]);
    assert_eq!(px(&img, 1315, 2860), [0, 200, 0]);
    p.template.background = Background::Image { path: "assets/bg.png".into(), fit: Default::default(), dim: 0.5, color: Color::BLACK };
    let dim = render(dir.path(), &p, "ios-iphone-6.9", "en");
    assert!((98..=102).contains(&px(&dim, 5, 5)[1]));
}

fn with_headline(p: &mut Project) {
    p.screens[0].headline =
        Localized::ByLocale([("en".to_string(), "Hello world".to_string()), ("de".to_string(), "Hallo Welt wie geht es dir".to_string())].into());
    p.locales = vec!["en".into(), "de".into()];
    p.template.headline.color = Color::WHITE;
}

#[test]
fn headline_is_drawn_above_the_screenshot_and_follows_the_locale() {
    let (dir, mut p) = fixture();
    with_headline(&mut p);
    let no_text = render(
        dir.path(),
        &Project {
            screens: {
                let mut s = p.screens.clone();
                s[0].headline = Localized::default();
                s
            },
            ..p.clone()
        },
        "ios-iphone-6.9",
        "en",
    );
    let en = render(dir.path(), &p, "ios-iphone-6.9", "en");
    let de = render(dir.path(), &p, "ios-iphone-6.9", "de");
    let lit = |img: &RgbImage, y0: u32, y1: u32| {
        (y0..y1)
            .flat_map(|y| (0..1320).map(move |x| (x, y)))
            .filter(|&(x, y)| img.get_pixel(x, y).0[0] > 128 && img.get_pixel(x, y).0[1] > 128)
            .count()
    };
    assert_eq!(lit(&no_text, 0, 400), 0);
    assert!(lit(&en, 100, 400) > 1000, "white text pixels in the top band");
    assert_ne!(en.as_raw(), de.as_raw(), "German text differs from English");
    // Text takes room at the top, so the centered shot sits lower than it did without text (378 px).
    assert_eq!(px(&en, 660, 378 + 3), [0, 0, 255]);
    assert_eq!(px(&en, 660, 2490 + 3), RED);
}

#[test]
fn missing_locale_falls_back_to_the_default_locale() {
    let (dir, mut p) = fixture();
    with_headline(&mut p);
    let en = render(dir.path(), &p, "ios-iphone-6.9", "en");
    let fr = render(dir.path(), &p, "ios-iphone-6.9", "fr");
    assert_eq!(en.as_raw(), fr.as_raw());
}

#[test]
fn side_layout_puts_text_left_and_screenshot_right_on_the_feature_graphic() {
    let (dir, mut p) = fixture();
    with_headline(&mut p);
    let img = render(dir.path(), &p, "play-feature", "en");
    assert_eq!(img.dimensions(), (1024, 500));
    let lit_cols: Vec<u32> = (0..1024).filter(|&x| (0..500).any(|y| img.get_pixel(x, y).0[0] > 200 && img.get_pixel(x, y).0[1] > 200)).collect();
    assert!(!lit_cols.is_empty());
    assert!(*lit_cols.iter().max().unwrap() < 512, "text stays in the left column");
    let red_cols: Vec<u32> = (0..1024).filter(|&x| (0..500).any(|y| img.get_pixel(x, y).0 == RED)).collect();
    assert!(*red_cols.iter().min().unwrap() > 470, "screenshot is in the right part");
}

#[test]
fn every_catalog_size_renders_at_its_exact_dimensions_without_alpha() {
    let (dir, mut p) = fixture();
    with_headline(&mut p);
    let assets = Arc::new(Assets::new(dir.path()));
    let mut r = Renderer::new(&p, assets).unwrap();
    for size in sizes::CATALOG {
        for landscape in [false, true] {
            let img = r.render(&p.screens[0], size, "en", landscape).unwrap();
            assert_eq!(img.dimensions(), size.dims(landscape), "{} landscape={landscape}", size.id);
        }
        let png = encode_png(&r.render(&p.screens[0], size, "en", false).unwrap()).unwrap();
        let decoded = image::load_from_memory(&png).unwrap();
        assert_eq!(decoded.color(), image::ColorType::Rgb8, "{} must have no alpha channel", size.id);
        assert_eq!(decoded.dimensions(), size.dims(false));
    }
}

#[test]
fn rendering_twice_gives_identical_bytes() {
    let (dir, mut p) = fixture();
    with_headline(&mut p);
    p.template.shot.shadow = Shadow { dx: 0.0, dy: 40.0, blur: 80.0, color: Color::rgba(0, 0, 0, 120) };
    p.template.shot.radius = 80.0;
    p.screens[0].shot = Some(ShotOverride { rotation: Some(-7.0), ..Default::default() });
    p.template.background = Background::Linear {
        angle: 160.0,
        stops: vec![Stop { at: 0.0, color: Color::rgb(20, 30, 100) }, Stop { at: 1.0, color: Color::rgb(110, 60, 200) }],
    };
    let a = encode_png(&render(dir.path(), &p, "ios-iphone-6.5", "de")).unwrap();
    let b = encode_png(&render(dir.path(), &p, "ios-iphone-6.5", "de")).unwrap();
    assert_eq!(a, b);
    // Rendering with a renderer that has already drawn something else is also identical.
    let mut r = Renderer::new(&p, Arc::new(Assets::new(dir.path()))).unwrap();
    r.render(&p.screens[0], sizes::find("play-phone").unwrap(), "en", false).unwrap();
    let c = encode_png(&r.render(&p.screens[0], sizes::find("ios-iphone-6.5").unwrap(), "de", false).unwrap()).unwrap();
    assert_eq!(a, c);
}

#[test]
fn export_writes_the_planned_tree_and_is_independent_of_the_job_count() {
    let (dir, mut p) = fixture();
    with_headline(&mut p);
    let opts = ExportOptions { sizes: Some(vec!["play-phone".into(), "play-feature".into()]), ..Default::default() };
    let jobs = export::plan(&p, &opts).unwrap();
    assert_eq!(jobs.len(), 4);
    let out1 = tempfile::tempdir().unwrap();
    let out4 = tempfile::tempdir().unwrap();
    let noop = |_: &export::Job, _: &Path| {};
    let w1 = export::run(&p, dir.path(), &jobs, out1.path(), 1, &noop).unwrap();
    let w4 = export::run(&p, dir.path(), &jobs, out4.path(), 4, &noop).unwrap();
    assert_eq!(w1.len(), 4);
    for j in &jobs {
        let a = std::fs::read(out1.path().join(&j.path)).unwrap();
        let b = std::fs::read(out4.path().join(&j.path)).unwrap();
        assert_eq!(a, b, "{}", j.path.display());
    }
    assert!(out1.path().join("play-store/play-phone/de/01-one.png").is_file());
    assert!(out1.path().join("play-store/play-feature/en/01-one.png").is_file());
    assert_eq!(w4.len(), w1.len());
    let img = image::open(out1.path().join("play-store/play-phone/en/01-one.png")).unwrap();
    assert_eq!(img.dimensions(), (1080, 1920));
}

#[test]
fn a_missing_screenshot_for_a_size_is_a_clear_error() {
    let (dir, mut p) = fixture();
    p.screens[0].screenshot = ScreenshotRef::ByClass([("tablet".to_string(), "assets/shot.png".to_string())].into());
    let mut r = Renderer::new(&p, Arc::new(Assets::new(dir.path()))).unwrap();
    let e = r.render(&p.screens[0], sizes::find("play-phone").unwrap(), "en", false).unwrap_err().to_string();
    assert!(e.contains("no screenshot for size play-phone"), "{e}");
}

#[test]
fn project_fonts_are_loaded_and_unknown_families_fail() {
    let (dir, mut p) = fixture();
    with_headline(&mut p);
    p.template.headline.family = Some("Nonexistent Sans".into());
    let mut r = Renderer::new(&p, Arc::new(Assets::new(dir.path()))).unwrap();
    let e = r.render(&p.screens[0], sizes::find("play-phone").unwrap(), "en", false).unwrap_err().to_string();
    assert!(e.contains("Nonexistent Sans"), "{e}");
    // A project font: reuse the bundled Inter file under a project path.
    std::fs::write(dir.path().join("assets/extra.ttf"), include_bytes!("../fonts/Inter-Bold.ttf")).unwrap();
    p.fonts = vec!["assets/extra.ttf".into()];
    p.template.headline.family = Some("Inter".into());
    let mut r = Renderer::new(&p, Arc::new(Assets::new(dir.path()))).unwrap();
    assert!(r.render(&p.screens[0], sizes::find("play-phone").unwrap(), "en", false).is_ok());
}

fn outline(dir: &Path, p: &Project, size: &str) -> shotsmith_core::layout::Outline {
    let mut r = Renderer::new(p, Arc::new(Assets::new(dir))).unwrap();
    let size = sizes::find(size).unwrap();
    r.scene(&p.screens[0], size, "en", false).unwrap().outline()
}

#[test]
fn text_offset_moves_the_text_but_not_the_screenshot() {
    let (dir, mut p) = fixture();
    with_headline(&mut p);
    let before = outline(dir.path(), &p, "ios-iphone-6.9");
    p.template.text.offset_x = 50.0;
    p.template.text.offset_y = -20.0;
    let after = outline(dir.path(), &p, "ios-iphone-6.9");
    assert_eq!(before.shot, after.shot);
    let (b, a) = (before.texts[0].1, after.texts[0].1);
    assert!((a.x - b.x - 50.0 * 1.32).abs() < 0.01 && (a.y - b.y + 20.0 * 1.32).abs() < 0.01, "{b:?} -> {a:?}");
    assert_eq!(after.unit, 1.32);
}

#[test]
fn text_scale_grows_the_text_and_a_screen_override_wins() {
    let (dir, mut p) = fixture();
    with_headline(&mut p);
    let base = outline(dir.path(), &p, "ios-iphone-6.9").texts[0].1.h;
    p.template.text.scale = 2.0;
    let big = outline(dir.path(), &p, "ios-iphone-6.9").texts[0].1.h;
    assert!(big > base * 1.8, "{base} -> {big}");
    p.screens[0].text = Some(shotsmith_core::project::TextOverride { scale: Some(1.0), ..Default::default() });
    assert_eq!(outline(dir.path(), &p, "ios-iphone-6.9").texts[0].1.h, base);
    assert!(p.validate(None).iter().all(|i| !i.message.contains("text.")));
    p.screens[0].text = Some(shotsmith_core::project::TextOverride { scale: Some(0.0), ..Default::default() });
    assert!(p.validate(None).iter().any(|i| i.message.contains("text.scale")));
}

#[test]
fn previews_are_the_export_pipeline_at_a_smaller_scale() {
    let (dir, mut p) = fixture();
    with_headline(&mut p);
    let size = sizes::find("ios-iphone-6.9").unwrap();
    assert_eq!(shotsmith_core::render::preview_dims(size, false, 0.25), (330, 717));
    assert_eq!(shotsmith_core::render::preview_dims(size, false, 7.0), (1320, 2868));
    let assets = Arc::new(Assets::new(dir.path()));
    let engine = shotsmith_core::render::text_engine_for(&p, &assets).unwrap();
    let mut r = Renderer::with_text_engine(&p, Arc::clone(&assets), engine);
    let (img, small) = r.preview(&p.screens[0], size, "en", false, 0.25).unwrap();
    assert_eq!(img.dimensions(), (330, 717));
    let full = r.scene(&p.screens[0], size, "en", false).unwrap().outline();
    let (s, f) = (small.shot.unwrap().0, full.shot.unwrap().0);
    assert!((s.x - f.x / 4.0).abs() <= 1.0 && (s.w - f.w / 4.0).abs() <= 1.0, "{s:?} vs {f:?}");
    // The engine survives a round trip and renders the same pixels.
    let engine = r.into_text_engine();
    let mut again = Renderer::with_text_engine(&p, assets, engine);
    let (img2, _) = again.preview(&p.screens[0], size, "en", false, 0.25).unwrap();
    assert_eq!(img.as_raw(), img2.as_raw());
}

#[test]
fn a_phone_frame_surrounds_the_screenshot_with_its_body_and_bezel() {
    let (dir, mut p) = fixture();
    let green = Color::rgb(0, 255, 0);
    let yellow = Color::rgb(255, 255, 0);
    p.template.shot.frame = Frame { kind: FrameKind::Phone, color: green, bezel_color: yellow, buttons: false, ..Frame::default() };
    let mut r = Renderer::new(&p, Arc::new(Assets::new(dir.path()))).unwrap();
    let size = sizes::find("ios-iphone-6.9").unwrap();
    let scene = r.scene(&p.screens[0], size, "en", false).unwrap();
    let shot = scene.shot.as_ref().unwrap();
    // The device takes the place the bare screenshot had (1056 px wide); the screenshot sits inside it.
    assert_eq!((shot.rect.x, shot.rect.w), (132.0, 1056.0));
    assert!(shot.screen.x > shot.rect.x + 30.0 && shot.screen.right() < shot.rect.right() - 30.0, "{:?}", shot.screen);
    assert!((shot.screen.h / shot.screen.w - 2.0).abs() < 0.01, "the screen keeps the screenshot's shape");
    let (rect, screen) = (shot.rect, shot.screen);
    let img = r.render(&p.screens[0], size, "en", false).unwrap();
    let y = 1434;
    assert_eq!(px(&img, rect.x as u32 - 3, y), [0, 0, 255], "background outside");
    assert_eq!(px(&img, rect.x as u32 + 6, y), [0, 255, 0], "body");
    assert_eq!(px(&img, screen.x as u32 - 8, y), [255, 255, 0], "bezel");
    assert_eq!(px(&img, screen.x as u32 + 3, y), RED, "screen");
    assert_eq!(px(&img, 660, y), RED);
}

#[test]
fn an_image_frame_is_drawn_over_the_screenshot_with_its_screen_area_filled() {
    let (dir, mut p) = fixture();
    let mut frame = RgbaImage::from_pixel(500, 1000, Rgba([255, 0, 255, 255]));
    for y in 50..950 {
        for x in 50..450 {
            frame.put_pixel(x, y, Rgba([0, 0, 0, 0]));
        }
    }
    let screen = shotsmith_core::frame::detect_screen(&frame).unwrap();
    assert_eq!((screen.x, screen.y, screen.w, screen.h), (50.0, 50.0, 400.0, 900.0));
    frame.save(dir.path().join("assets/frame.png")).unwrap();
    p.template.shot.frame = Frame { kind: FrameKind::Image, path: Some("assets/frame.png".into()), screen: Some(screen), ..Frame::default() };
    let errors: Vec<_> = p.validate(Some(dir.path())).into_iter().filter(|i| i.severity == Severity::Error).collect();
    assert!(errors.is_empty(), "{errors:?}");
    let img = render(dir.path(), &p, "ios-iphone-6.9", "en");
    // The 1:2 frame fills the 1056 x 2112 area at (132, 378); its screen starts 50 * 2.112 px in.
    assert_eq!(px(&img, 132 + 20, 1434), [255, 0, 255], "frame border");
    assert_eq!(px(&img, 132 + 110, 1434), RED, "screenshot in the screen area");
    assert_eq!(px(&img, 660, 378 + 30), [255, 0, 255], "top border");
    assert_eq!(px(&img, 132 - 3, 1434), [0, 0, 255]);
    // The screen rectangle must lie inside the image.
    p.template.shot.frame.screen = Some(shotsmith_core::project::FrameScreen { x: 400.0, y: 50.0, w: 400.0, h: 900.0, radius: 0.0 });
    let mut r = Renderer::new(&p, Arc::new(Assets::new(dir.path()))).unwrap();
    let e = r.render(&p.screens[0], sizes::find("ios-iphone-6.9").unwrap(), "en", false).unwrap_err();
    assert!(e.to_string().contains("outside"), "{e}");
}

#[test]
fn auto_frames_follow_the_screenshot_shape_and_every_kind_renders() {
    let (dir, mut p) = fixture();
    RgbaImage::from_pixel(800, 1000, Rgba([255, 0, 0, 255])).save(dir.path().join("assets/tab.png")).unwrap();
    RgbaImage::from_pixel(1600, 1000, Rgba([255, 0, 0, 255])).save(dir.path().join("assets/wide.png")).unwrap();
    p.template.shot.frame.kind = FrameKind::Auto;
    let size = sizes::find("ios-iphone-6.9").unwrap();
    for (shot, kind) in [("assets/shot.png", FrameKind::Phone), ("assets/tab.png", FrameKind::Tablet), ("assets/wide.png", FrameKind::Laptop)] {
        p.screens[0].screenshot = ScreenshotRef::Path(shot.into());
        let mut r = Renderer::new(&p, Arc::new(Assets::new(dir.path()))).unwrap();
        let scene = r.scene(&p.screens[0], size, "en", false).unwrap();
        assert_eq!(scene.shot.as_ref().unwrap().frame.as_ref().unwrap().kind, kind, "{shot}");
    }
    p.template.shot.radius = 40.0;
    p.template.shot.shadow = Shadow { dx: 0.0, dy: 20.0, blur: 40.0, color: Color::rgba(0, 0, 0, 120) };
    p.template.shot.rotation = 7.0;
    for kind in [FrameKind::Phone, FrameKind::ClassicPhone, FrameKind::Tablet, FrameKind::Laptop, FrameKind::Window] {
        p.template.shot.frame = Frame { kind, cutout: shotsmith_core::project::Cutout::Pill, ..Frame::default() };
        let img = render(dir.path(), &p, "ios-iphone-6.9", "en");
        assert_eq!(px(&img, 660, 1434), RED, "{kind:?}: screenshot in the middle");
        assert_eq!(px(&img, 3, 3), [0, 0, 255], "{kind:?}");
    }
}

#[test]
fn group_screenshots_sit_behind_and_beside_the_main_one() {
    use shotsmith_core::project::Arrangement;
    let (dir, mut p) = fixture();
    RgbaImage::from_pixel(400, 800, Rgba([0, 255, 0, 255])).save(dir.path().join("assets/left.png")).unwrap();
    RgbaImage::from_pixel(400, 800, Rgba([255, 255, 0, 255])).save(dir.path().join("assets/right.png")).unwrap();
    let alone = outline(dir.path(), &p, "ios-iphone-6.9");
    p.screens[0].group = vec![ScreenshotRef::Path("assets/left.png".into()), ScreenshotRef::Path("assets/right.png".into())];
    let errors: Vec<_> = p.validate(Some(dir.path())).into_iter().filter(|i| i.severity == Severity::Error).collect();
    assert!(errors.is_empty(), "{errors:?}");

    let o = outline(dir.path(), &p, "ios-iphone-6.9");
    let (main, _) = o.shot.unwrap();
    let [(l, lr), (r, rr)] = [o.others[0], o.others[1]];
    assert!(main.w < alone.shot.unwrap().0.w, "the group fits where one screenshot did, so the main one shrinks");
    assert!(l.center().0 < main.center().0 && main.center().0 < r.center().0);
    assert!((l.w / main.w - 0.86).abs() < 0.01 && (lr, rr) == (0.0, 0.0));
    assert!(l.x >= 99.0 && r.right() <= 1320.0 - 99.0, "the group stays inside the padding: {l:?} {r:?}");
    let img = render(dir.path(), &p, "ios-iphone-6.9", "en");
    let (cy, mcx) = (main.center().1 as u32, main.center().0 as u32);
    assert_eq!(px(&img, mcx, cy), RED, "the main screenshot is in front");
    assert_eq!(px(&img, l.x as u32 + 10, cy), [0, 255, 0], "the left one shows beside it");
    assert_eq!(px(&img, r.right() as u32 - 10, cy), [255, 255, 0], "the right one too");
    assert_eq!(px(&img, main.x as u32 + 5, cy), RED, "and is behind the main one");

    p.template.shot.arrangement = Arrangement::Fan;
    let o = outline(dir.path(), &p, "ios-iphone-6.9");
    assert_eq!((o.others[0].1, o.others[1].1), (-8.0, 8.0));

    p.template.shot.arrangement = Arrangement::Row;
    p.template.shot.rotation = 5.0;
    let o = outline(dir.path(), &p, "ios-iphone-6.9");
    let (main, rot) = o.shot.unwrap();
    let [(l, lr), (r, _)] = [o.others[0], o.others[1]];
    assert_eq!((rot, lr), (5.0, 5.0), "the whole group tilts together");
    assert!((l.h - main.h).abs() <= 1.0 && (r.h - main.h).abs() <= 1.0, "a row keeps one height");
    assert!(l.right() < main.x && main.right() < r.x, "side by side");
    // A group entry with no screenshot for the size is left out.
    p.screens[0].group[1] = ScreenshotRef::ByClass([("tablet".to_string(), "assets/right.png".to_string())].into_iter().collect());
    assert_eq!(outline(dir.path(), &p, "ios-iphone-6.9").others.len(), 1);
    assert!(p.validate(Some(dir.path())).iter().any(|i| i.message.contains("left out")));
}

#[test]
fn a_panorama_shares_one_background_and_screenshots_cross_the_seam() {
    let (dir, mut p) = fixture();
    RgbaImage::from_pixel(400, 800, Rgba([0, 255, 0, 255])).save(dir.path().join("assets/two.png")).unwrap();
    p.screens[0].sizes = None;
    p.screens.push(Screen::new("two", "assets/two.png"));
    p.template.background =
        Background::Linear { angle: 90.0, stops: vec![Stop { at: 0.0, color: Color::rgb(0, 0, 0) }, Stop { at: 1.0, color: Color::WHITE }] };
    let size = "ios-iphone-6.9";
    let (w, y) = (1320, 20);
    let alone = render(dir.path(), &p, size, "en");
    p.screens[0].panorama = 2;
    let errors: Vec<_> = p.validate(Some(dir.path())).into_iter().filter(|i| i.severity == Severity::Error).collect();
    assert!(errors.is_empty(), "{errors:?}");
    let a = render(dir.path(), &p, size, "en");
    let b = {
        let mut r = Renderer::new(&p, Arc::new(Assets::new(dir.path()))).unwrap();
        r.render(&p.screens[1], sizes::find(size).unwrap(), "en", false).unwrap()
    };
    let near = |x: [u8; 3], y: [u8; 3]| x.iter().zip(y).all(|(a, b)| (i16::from(*a) - i16::from(b)).abs() <= 3);
    assert!(px(&alone, w - 1, y)[0] > 240, "alone, the gradient ends white at the right edge");
    assert!(px(&a, w - 1, y)[0] < 140 && px(&a, w - 1, y)[0] > 115, "in a panorama it reaches mid grey at the seam");
    assert!(near(px(&a, w - 1, y), px(&b, 0, y)), "continuous across the seam: {:?} {:?}", px(&a, w - 1, y), px(&b, 0, y));
    assert!(px(&b, w - 1, y)[0] > 240);

    // Move the first screenshot onto the seam: it shows on both images.
    p.screens[0].shot = Some(ShotOverride { offset_x: Some(500.0), ..Default::default() });
    let o = outline(dir.path(), &p, size);
    let (r, _) = o.shot.unwrap();
    assert!(r.x < w as f32 && r.right() > w as f32, "{r:?}");
    let cy = r.center().1 as u32;
    let a = render(dir.path(), &p, size, "en");
    let mut rr = Renderer::new(&p, Arc::new(Assets::new(dir.path()))).unwrap();
    let scene = rr.scene(&p.screens[1], sizes::find(size).unwrap(), "en", false).unwrap();
    assert_eq!(scene.neighbors.len(), 1, "the first screen's screenshot reaches into the second");
    assert!(scene.outline().others.is_empty(), "but is not part of its outline");
    let b = rr.render(&p.screens[1], sizes::find(size).unwrap(), "en", false).unwrap();
    assert_eq!(px(&a, w - 3, cy), RED);
    assert_eq!(px(&b, 3, cy), RED, "the part past the seam is on the second image");

    p.screens[0].panorama = 3;
    assert!(p.validate(None).iter().any(|i| i.message.contains("runs past the last screen")));
    p.screens[0].panorama = 2;
    p.screens[1].panorama = 2;
    assert!(p.validate(None).iter().any(|i| i.message.contains("cannot start another")));
}

#[test]
fn a_locale_can_have_its_own_screenshot_background_and_nudges() {
    let (dir, mut p) = fixture();
    p.locales = vec!["en".into(), "de".into()];
    RgbaImage::from_pixel(400, 800, Rgba([0, 255, 0, 255])).save(dir.path().join("assets/shot-de.png")).unwrap();
    p.screens[0].by_locale.insert(
        "de".into(),
        LocaleOverride {
            screenshot: Some(ScreenshotRef::Path("assets/shot-de.png".into())),
            background: Some(Background::Solid { color: Color::rgb(255, 255, 0) }),
            shot: Some(ShotOverride { offset_x: Some(50.0), ..Default::default() }),
            ..Default::default()
        },
    );
    let en = render(dir.path(), &p, "ios-iphone-6.9", "en");
    let de = render(dir.path(), &p, "ios-iphone-6.9", "de");
    assert_eq!(px(&en, 660, 1434), RED);
    assert_eq!(px(&en, 5, 5), [0, 0, 255]);
    assert_eq!(px(&de, 660, 1434), [0, 255, 0], "the German screenshot");
    assert_eq!(px(&de, 5, 5), [255, 255, 0], "the German background");
    // Offset 50 units = 66 px to the right: the left edge moves from 132 to 198.
    assert_eq!(px(&de, 132 + 30, 1434), [255, 255, 0]);
    assert_eq!(px(&de, 198 + 3, 1434), [0, 255, 0]);
    assert!(p.validate(Some(dir.path())).iter().all(|i| i.severity != Severity::Error), "{:?}", p.validate(Some(dir.path())));
    assert!(p.asset_paths().contains(&"assets/shot-de.png"));
    // Unknown locale, a missing file and a class map without the needed class are reported.
    p.screens[0]
        .by_locale
        .insert("fr".into(), LocaleOverride { screenshot: Some(ScreenshotRef::Path("assets/nope.png".into())), ..Default::default() });
    p.screens[0].by_locale.get_mut("de").unwrap().screenshot =
        Some(ScreenshotRef::ByClass([("tablet".to_string(), "assets/shot-de.png".to_string())].into()));
    let issues: Vec<String> = p.validate(Some(dir.path())).iter().map(|i| i.to_string()).collect();
    assert!(issues.iter().any(|i| i.contains("in fr") && i.contains("not one of the project's locales")), "{issues:?}");
    assert!(issues.iter().any(|i| i.contains("assets/nope.png")), "{issues:?}");
    assert!(issues.iter().any(|i| i.contains("in de: no screenshot for size ios-iphone-6.9")), "{issues:?}");
    // JSON round trip.
    let back: Project = serde_json::from_str(&p.to_json()).unwrap();
    assert_eq!(back.screens[0].by_locale, p.screens[0].by_locale);
}

fn scene_notes(dir: &Path, p: &Project) -> (RgbImage, Vec<String>) {
    let mut r = Renderer::new(p, Arc::new(Assets::new(dir))).unwrap();
    let mut scene = r.scene(&p.screens[0], sizes::find("ios-iphone-6.9").unwrap(), "en", false).unwrap();
    let img = r.draw(&mut scene).unwrap();
    (img, scene.notes)
}

/// Pixels in the top band (y 0 to 400) for which `f` holds.
fn count_top(img: &RgbImage, f: impl Fn([u8; 3]) -> bool) -> usize {
    (0..400).flat_map(|y| (0..1320).map(move |x| (x, y))).filter(|&(x, y)| f(img.get_pixel(x, y).0)).count()
}

#[test]
fn auto_color_picks_dark_text_on_a_light_background_and_low_contrast_is_noted() {
    let (dir, mut p) = fixture();
    with_headline(&mut p);
    p.template.background = Background::Solid { color: Color::rgb(0xf4, 0xf4, 0xf0) };
    let (img, notes) = scene_notes(dir.path(), &p);
    assert!(count_top(&img, |c| c[0] < 100) == 0, "white text on a light background shows no dark pixels");
    assert_eq!(notes.len(), 1, "{notes:?}");
    assert!(notes[0].starts_with("headline: low contrast"), "{notes:?}");
    p.template.headline.auto_color = true;
    let (img, notes) = scene_notes(dir.path(), &p);
    assert!(count_top(&img, |c| c[0] < 60) > 1000, "dark text");
    assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn a_scrim_box_or_fade_sits_behind_the_text() {
    let (dir, mut p) = fixture();
    with_headline(&mut p);
    p.template.background = Background::Solid { color: Color::WHITE };
    p.template.text.scrim = Some(Scrim { kind: ScrimKind::Box, color: Color::rgba(0, 0, 0, 200), padding: 40.0, radius: 20.0 });
    let (img, notes) = scene_notes(dir.path(), &p);
    assert!(notes.is_empty(), "{notes:?}");
    assert_eq!(px(&img, 3, 3), [255, 255, 255], "the box does not reach the corner");
    assert!(count_top(&img, |c| c[0] < 80) > 5000, "a dark box around the text");
    p.template.text.scrim = Some(Scrim { kind: ScrimKind::Fade, color: Color::rgba(0, 0, 0, 255), padding: 200.0, radius: 0.0 });
    let (img, _) = scene_notes(dir.path(), &p);
    assert_eq!(px(&img, 3, 3), [0, 0, 0], "the fade is solid at the top edge");
    let bottom = px(&img, 3, 2860);
    assert_eq!(bottom, [255, 255, 255], "and gone at the bottom");
}

#[test]
fn markup_changes_the_drawn_text_and_accent_spans_use_the_accent_color() {
    let (dir, mut p) = fixture();
    with_headline(&mut p);
    let plain = render(dir.path(), &p, "ios-iphone-6.9", "en");
    let text = p.screens[0].headline.get("en", "en").unwrap().to_string();
    p.screens[0].headline = Localized::All(format!("=={text}=="));
    p.template.headline.accent = Some(Color::rgb(255, 0, 0));
    let accent = render(dir.path(), &p, "ios-iphone-6.9", "en");
    assert!(count_top(&plain, |c| c == [255, 0, 0]) == 0);
    assert!(count_top(&accent, |c| c[0] > 200 && c[1] < 60 && c[2] < 60) > 1000, "red text");
    assert_eq!(count_top(&accent, |c| c[1] > 200), 0, "no white text left");
}

fn scene_in(dir: &Path, p: &Project, size: &str, locale: &str) -> shotsmith_core::layout::Scene {
    let mut r = Renderer::new(p, Arc::new(Assets::new(dir))).unwrap();
    r.scene(&p.screens[0], sizes::find(size).unwrap(), locale, false).unwrap()
}

#[test]
fn text_over_its_limits_is_noted_and_shrinks_to_fit() {
    let (dir, mut p) = fixture();
    p.screens[0].headline = Localized::All("A headline that is too long for two lines here".into());
    p.template.headline.max_lines = Some(2);
    let s = scene_in(dir.path(), &p, "ios-iphone-6.9", "en");
    assert!(s.notes.iter().any(|n| n == "headline: more lines than its max_lines (2)"), "{:?}", s.notes);
    let big = s.texts[0].rect.h;
    p.template.text.shrink = true;
    let s = scene_in(dir.path(), &p, "ios-iphone-6.9", "en");
    assert!(s.notes.is_empty(), "{:?}", s.notes);
    assert_eq!(s.texts[0].layout.lines, 2);
    assert!(s.texts[0].rect.h < big);
    // Height limits work the same way, and a limit no shrink can meet is noted.
    p.template.headline.max_lines = None;
    p.template.text.max_height = Some(10.0);
    let s = scene_in(dir.path(), &p, "ios-iphone-6.9", "en");
    assert_eq!(s.notes, vec!["text: taller than the text block's max_height even at the smallest auto-shrink size".to_string()]);
    // Text pushed off the canvas is noted.
    p.template.text.max_height = None;
    p.template.text.offset_x = 2000.0;
    let s = scene_in(dir.path(), &p, "ios-iphone-6.9", "en");
    assert!(s.notes.iter().any(|n| n == "headline: runs off the canvas"), "{:?}", s.notes);
}

#[test]
fn right_to_left_locales_mirror_alignment_and_the_side_column() {
    let (dir, mut p) = fixture();
    p.locales = vec!["en".into(), "ar".into()];
    p.screens[0].headline = Localized::All("Hello".into());
    p.template.headline.align = shotsmith_core::project::TextAlign::Left;
    let en = scene_in(dir.path(), &p, "ios-iphone-6.9", "en");
    let ar = scene_in(dir.path(), &p, "ios-iphone-6.9", "ar");
    let (e, a) = (en.texts[0].ink, ar.texts[0].ink);
    assert_eq!(e.x, en.texts[0].rect.x, "left aligned in English");
    assert!((a.right() - ar.texts[0].rect.right()).abs() < 0.5, "right aligned in Arabic");
    // The side layout puts the text column on the right.
    let en = scene_in(dir.path(), &p, "play-feature", "en");
    let ar = scene_in(dir.path(), &p, "play-feature", "ar");
    assert!(en.texts[0].rect.x < 512.0 && ar.texts[0].rect.x > 512.0, "{:?} {:?}", en.texts[0].rect, ar.texts[0].rect);
    assert!(en.shot.as_ref().unwrap().rect.x > ar.shot.as_ref().unwrap().rect.x);
    p.template.mirror_rtl = false;
    let ar = scene_in(dir.path(), &p, "play-feature", "ar");
    assert!(ar.texts[0].rect.x < 512.0);
}

#[test]
fn text_with_characters_no_font_has_is_noted_with_its_script() {
    let (dir, mut p) = fixture();
    p.screens[0].headline = Localized::All("مرحبا بالعالم".into());
    let s = scene_in(dir.path(), &p, "ios-iphone-6.9", "en");
    assert_eq!(s.notes.len(), 1, "{:?}", s.notes);
    assert!(
        s.notes[0].starts_with("headline: no glyph in the loaded fonts for ")
            && s.notes[0].contains("(Arabic)")
            && s.notes[0].ends_with("(recommended fonts: arabic)"),
        "{:?}",
        s.notes
    );
}

#[test]
fn badges_and_callouts_are_drawn_on_top_and_point_into_the_screenshot() {
    let (dir, mut p) = fixture();
    let mut b = Badge::new("New", 0.5, 0.1);
    b.color = Color::rgb(0, 255, 0);
    p.screens[0].badges.push(b);
    let img = render(dir.path(), &p, "ios-iphone-6.9", "en");
    // The badge is centered at (660, 287) and drawn green with dark text.
    assert_eq!(px(&img, 660 - 60, 287), [0, 255, 0]);
    assert!((0..1320).filter(|&x| px(&img, x, 287) == [0, 255, 0]).count() > 40);
    assert!((0..1320).filter(|&x| px(&img, x, 287)[0] < 40 && px(&img, x, 287)[2] < 40 && px(&img, x, 287)[1] < 40).count() > 5, "dark text");
    assert_eq!(px(&img, 5, 5), [0, 0, 255]);
    // A callout over the screenshot: a label in the middle pointing at the screenshot's top left area.
    let mut c = Badge::new("Look", 0.8, 0.9);
    c.kind = BadgeKind::Label;
    c.color = Color::rgb(0, 255, 0);
    c.pointer = Some(Pointer { x: 0.25, y: 0.25 });
    p.screens[0].badges = vec![c];
    let s = scene_in(dir.path(), &p, "ios-iphone-6.9", "en");
    let shot = s.shot.as_ref().unwrap().screen;
    let (_, to, _, _) = s.badges[0].pointer.unwrap();
    assert!((to.0 - (shot.x + shot.w * 0.25)).abs() < 1.0 && (to.1 - (shot.y + shot.h * 0.25)).abs() < 1.0);
    let img = render(dir.path(), &p, "ios-iphone-6.9", "en");
    assert_eq!(px(&img, to.0 as u32, to.1 as u32), [0, 255, 0], "the dot on the screenshot");
    // A badge without text in this locale is left out; low contrast colors are a warning.
    p.screens[0].badges[0].text = Localized::ByLocale([("de".to_string(), "Schau".to_string())].into());
    assert_eq!(scene_in(dir.path(), &p, "ios-iphone-6.9", "fr").badges.len(), 0, "no text in fr or the default locale");
    assert_eq!(scene_in(dir.path(), &p, "ios-iphone-6.9", "de").badges.len(), 1);
    p.screens[0].badges[0].text = Localized::All("Hi".into());
    p.screens[0].badges[0].text_color = Color::rgb(0, 250, 0);
    let issues: Vec<String> = p.validate(None).iter().map(|i| i.to_string()).collect();
    assert!(issues.iter().any(|i| i.contains("badge 1: text color") && i.contains("below 3:1")), "{issues:?}");
}
