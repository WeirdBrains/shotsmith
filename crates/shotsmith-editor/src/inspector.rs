//! The property inspector: every field of the project model, bound directly to it. Style edits go
//! through `shotsmith_core::edit` so they land in the template or the current screen per the scope.

use egui::Ui;
use shotsmith_core::Color;
use shotsmith_core::edit::{self, Element, Scope};
use shotsmith_core::project::{
    Arrangement, Background, Bleed, Cutout, FrameKind, FrameScreen, ImageFit, LayoutKind, Localized, Project, ScreenshotRef, Scrim, ScrimKind,
    Shadow, Stop, TextAlign, TextPosition, TextStyle,
};
use shotsmith_core::project::{Badge, BadgeKind, MAX_BADGES, MAX_GROUP, MAX_PANORAMA, Pointer};
use shotsmith_core::sizes;

use crate::app::Editor;
use crate::pick::{Pick, Picker};
use crate::widgets::{check, choice, color, form, note, num, text, text_multi};

/// Something the inspector needs a file dialog for, handled after drawing.
enum Ask {
    Screenshot(Option<String>),
    BackgroundImage,
    Font,
    FrameImage,
    DetectFrameScreen,
    FrameWindow,
    /// A group screenshot: replace entry `Some(k)` or add one.
    GroupShot(Option<usize>),
    /// Open the translations window.
    Translations,
    /// Open the recommended fonts window.
    Fonts,
    /// The current screen's own screenshot in the canvas locale.
    LocaleScreenshot,
}

/// Hover text on every Remove button: the keyboard does the same.
const REMOVE_HINT: &str = "Or click the row and press Delete or Backspace";

/// Draws the inspector.
pub fn inspector(ed: &mut Editor, ui: &mut Ui) {
    let mut asks = Vec::new();
    let families = ed.families.clone();
    let (i, scope, selection) = (ed.screen, ed.scope, ed.selection);
    let locale = ed.locale.clone();
    let new_locale = &mut ed.new_locale;
    let picker = &mut ed.picker;
    let Some(doc) = ed.doc.as_mut() else { return };
    let p = &mut doc.project;
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        if i < p.screens.len() {
            let scope_note = match scope {
                Scope::AllScreens => "Style edits apply to all screens",
                Scope::ThisScreen => "Style edits apply to this screen only",
            };
            ui.label(egui::RichText::new(scope_note).weak().small());
            egui::CollapsingHeader::new(selection.name()).id_salt("element").default_open(true).show(ui, |ui| match selection {
                Element::Background => background(ui, p, i, scope, &mut asks, picker),
                Element::Shot => shot(ui, p, i, scope, &mut asks),
                Element::Headline | Element::Subtitle => text_element(ui, p, i, scope, selection, &families),
            });
            egui::CollapsingHeader::new("Screen").default_open(true).show(ui, |ui| screen(ui, p, i, &locale, &mut asks, picker));
            egui::CollapsingHeader::new("Layout").default_open(false).show(ui, |ui| layout(ui, p));
        }
        egui::CollapsingHeader::new("Project").default_open(p.screens.is_empty()).show(ui, |ui| project(ui, p, new_locale, &mut asks, picker));
    });
    for a in asks {
        answer(ed, a);
    }
}

fn answer(ed: &mut Editor, a: Ask) {
    let start = ed.doc.as_ref().map(|d| d.dir().to_path_buf());
    match a {
        Ask::Screenshot(key) => {
            let files = ed.dialogs.pick_images("Choose screenshot", start.as_deref(), false);
            if let Some(rel) = files.first().and_then(|f| ed.import_image(f)) {
                let i = ed.screen;
                if let Some(s) = ed.doc.as_mut().and_then(|d| d.project.screens.get_mut(i)) {
                    edit::set_screenshot(s, key.as_deref(), &rel);
                }
            }
        }
        Ask::BackgroundImage => {
            let files = ed.dialogs.pick_images("Choose background image", start.as_deref(), false);
            if let Some(rel) = files.first().and_then(|f| ed.import_image(f)) {
                let (i, scope) = (ed.screen, ed.scope);
                if let Some(d) = ed.doc.as_mut() {
                    let p = &mut d.project;
                    let current = p.screens.get(i).and_then(|s| s.background.clone()).unwrap_or_else(|| p.template.background.clone());
                    let bg = match current {
                        Background::Image { fit, dim, color, .. } => Background::Image { path: rel, fit, dim, color },
                        _ => Background::Image { path: rel, fit: ImageFit::Cover, dim: 0.0, color: Color::BLACK },
                    };
                    edit::set_background(p, i, scope, bg);
                }
            }
        }
        Ask::FrameImage => {
            let files = ed.dialogs.pick_images("Choose frame image", start.as_deref(), false);
            let Some(rel) = files.first().and_then(|f| ed.import_image_to(f, "assets/frames")) else { return };
            let detected = ed.load_image(&rel).and_then(|img| shotsmith_core::frame::detect_screen(&img));
            if detected.is_none() {
                ed.complain("No transparent screen area found in the frame image; set it with \u{201c}Adjust screen area\u{201d}.");
            }
            ed.edit_frame(|f, size| {
                f.kind = FrameKind::Image;
                f.path = Some(rel.clone());
                f.screen = detected.or_else(|| size.map(|(w, h)| FrameScreen { x: w * 0.1, y: h * 0.1, w: w * 0.8, h: h * 0.8, radius: 0.0 }));
            });
        }
        Ask::DetectFrameScreen => {
            let path = ed.current_shot_style().and_then(|s| s.frame.path);
            match path.and_then(|p| ed.load_image(&p)).and_then(|img| shotsmith_core::frame::detect_screen(&img)) {
                Some(found) => ed.edit_frame(|f, _| f.screen = Some(found)),
                None => ed.complain("No transparent area around the center of the frame image."),
            }
        }
        Ask::FrameWindow => ed.frame_window.open = true,
        Ask::Translations => ed.text_window.open = true,
        Ask::Fonts => ed.fonts_window.open = true,
        Ask::LocaleScreenshot => {
            let locale = ed.locale.clone();
            let files = ed.dialogs.pick_images(&format!("Choose the {locale} screenshot"), start.as_deref(), false);
            if let Some(rel) = files.first().and_then(|f| ed.import_image(f)) {
                let i = ed.screen;
                if let Some(s) = ed.doc.as_mut().and_then(|d| d.project.screens.get_mut(i)) {
                    edit::set_locale_screenshot(s, &locale, Some(&rel));
                }
            }
        }
        Ask::GroupShot(k) => {
            let files = ed.dialogs.pick_images("Choose a screenshot for the group", start.as_deref(), false);
            if let Some(rel) = files.first().and_then(|f| ed.import_image(f)) {
                let i = ed.screen;
                if let Some(s) = ed.doc.as_mut().and_then(|d| d.project.screens.get_mut(i)) {
                    let r = ScreenshotRef::Path(rel);
                    match k {
                        Some(k) if k < s.group.len() => s.group[k] = r,
                        _ if s.group.len() < MAX_GROUP => s.group.push(r),
                        _ => {}
                    }
                }
            }
        }
        Ask::Font => {
            let Some(f) = ed.dialogs.pick_font(start.as_deref()) else { return };
            let Some(doc) = ed.doc.as_mut() else { return };
            match doc.import(&f, "assets/fonts") {
                Ok(rel) => {
                    if !doc.project.fonts.contains(&rel) {
                        doc.project.fonts.push(rel);
                    }
                }
                Err(e) => ed.complain(e.to_string()),
            }
        }
    }
}

fn first_color(bg: &Background) -> Color {
    match bg {
        Background::Solid { color } => *color,
        Background::Linear { stops, .. } | Background::Radial { stops, .. } => stops.first().map_or(Color::BLACK, |s| s.color),
        Background::Image { color, .. } => *color,
    }
}

fn darker(c: Color) -> Color {
    Color::rgb(c.r / 2, c.g / 2, c.b / 2)
}

fn hex(c: &str) -> Color {
    c.parse().unwrap_or(Color::BLACK)
}

fn stops2(a: &str, b: &str) -> Vec<Stop> {
    vec![Stop { at: 0.0, color: hex(a) }, Stop { at: 1.0, color: hex(b) }]
}

/// Ready-made backgrounds offered under the background properties.
pub fn background_presets() -> Vec<(&'static str, Background)> {
    vec![
        ("Indigo", Background::Linear { angle: 160.0, stops: stops2("#1b2a6b", "#6a3cc9") }),
        ("Ocean", Background::Linear { angle: 165.0, stops: stops2("#0b3a5c", "#1fb5c9") }),
        (
            "Sunset",
            Background::Linear {
                angle: 150.0,
                stops: vec![
                    Stop { at: 0.0, color: hex("#3b1c5a") },
                    Stop { at: 0.55, color: hex("#c2410c") },
                    Stop { at: 1.0, color: hex("#fbbf24") },
                ],
            },
        ),
        ("Forest", Background::Linear { angle: 170.0, stops: stops2("#0f2e22", "#2f9e62") }),
        ("Graphite", Background::Linear { angle: 180.0, stops: stops2("#2a2d34", "#0e0f12") }),
        ("Spotlight", Background::Radial { center_x: 0.5, center_y: 0.38, radius: 0.62, stops: stops2("#3d4a8f", "#0b0d1a") }),
        (
            "Glow",
            Background::Radial {
                center_x: 0.5,
                center_y: 0.0,
                radius: 0.8,
                stops: vec![
                    Stop { at: 0.0, color: hex("#ff8a5b") },
                    Stop { at: 0.45, color: hex("#8e2d6e") },
                    Stop { at: 1.0, color: hex("#1a0f2e") },
                ],
            },
        ),
        ("Paper", Background::Solid { color: hex("#f4f1ea") }),
    ]
}

fn stop_rows(ui: &mut Ui, stops: &mut Vec<Stop>, picker: &mut Picker) {
    let mut remove = None;
    let n = stops.len();
    for (k, s) in stops.iter_mut().enumerate() {
        let mut draw = |ui: &mut Ui| {
            num(ui, &format!("Stop {} position", k + 1), &mut s.at, 0.0..=1.0, 0.005);
            color(ui, &format!("Stop {} color", k + 1), &mut s.color);
            if n > 2 {
                ui.label("");
                if ui.small_button(format!("Remove stop {}", k + 1)).on_hover_text(REMOVE_HINT).clicked() {
                    remove = Some(k);
                }
                ui.end_row();
            }
        };
        // Only stops that can be removed (more than two) are picked for Delete or Backspace.
        if n > 2 {
            if picker.item(ui, Pick::Stop(k), draw) {
                remove = Some(k);
            }
        } else {
            draw(ui);
        }
    }
    if let Some(k) = remove {
        stops.remove(k);
        picker.removed();
    }
    ui.label("");
    if ui.button("Add stop").clicked() {
        let last = stops.last().map_or(Color::WHITE, |s| s.color);
        let at = stops.last().map_or(1.0, |s| s.at);
        if let Some(prev) = stops.last_mut() {
            prev.at = (at - 0.1).max(0.0);
        }
        stops.push(Stop { at, color: last });
    }
    ui.end_row();
}

fn background(ui: &mut Ui, p: &mut Project, i: usize, scope: Scope, asks: &mut Vec<Ask>, picker: &mut Picker) {
    let overridden = p.screens[i].background.is_some();
    let mut bg = p.screens[i].background.clone().unwrap_or_else(|| p.template.background.clone());
    let before = bg.clone();
    form(ui, "background", |ui| {
        let mut kind = match bg {
            Background::Solid { .. } => 0,
            Background::Linear { .. } => 1,
            Background::Radial { .. } => 3,
            Background::Image { .. } => 2,
        };
        if choice(ui, "Type", &mut kind, &[(0, "Solid color"), (1, "Linear gradient"), (3, "Radial gradient"), (2, "Image")]) {
            let c = first_color(&before);
            let stops = match &before {
                Background::Linear { stops, .. } | Background::Radial { stops, .. } => stops.clone(),
                _ => vec![Stop { at: 0.0, color: c }, Stop { at: 1.0, color: darker(c) }],
            };
            match kind {
                0 => bg = Background::Solid { color: Color::rgb(c.r, c.g, c.b) },
                1 => bg = Background::Linear { angle: 160.0, stops },
                3 => bg = Background::Radial { center_x: 0.5, center_y: 0.4, radius: 0.6, stops },
                _ => asks.push(Ask::BackgroundImage),
            }
        }
        match &mut bg {
            Background::Solid { color: c } => {
                color(ui, "Color", c);
            }
            Background::Linear { angle, stops } => {
                num(ui, "Angle", angle, -360.0..=360.0, 1.0);
                note(ui, "0 runs bottom to top, 90 left to right, 180 top to bottom");
                stop_rows(ui, stops, picker);
            }
            Background::Radial { center_x, center_y, radius, stops } => {
                num(ui, "Center X", center_x, -2.0..=3.0, 0.005);
                num(ui, "Center Y", center_y, -2.0..=3.0, 0.005);
                num(ui, "Radius", radius, 0.01..=4.0, 0.005);
                note(ui, "Center as fractions of the width and height; radius as a fraction of the diagonal");
                stop_rows(ui, stops, picker);
            }
            Background::Image { path, fit, dim, color: c } => {
                let l = ui.label("Image");
                ui.horizontal(|ui| {
                    ui.monospace(path.as_str()).labelled_by(l.id);
                    if ui.button("Choose\u{2026}").clicked() {
                        asks.push(Ask::BackgroundImage);
                    }
                });
                ui.end_row();
                choice(ui, "Fit", fit, &[(ImageFit::Cover, "Cover (crop)"), (ImageFit::Contain, "Contain (letterbox)")]);
                num(ui, "Dim", dim, 0.0..=1.0, 0.01);
                color(ui, "Letterbox color", c);
            }
        }
    });
    ui.label(egui::RichText::new("Presets").strong());
    ui.horizontal_wrapped(|ui| {
        for (name, preset) in background_presets() {
            if ui.small_button(name).on_hover_text("Use this background").clicked() {
                bg = preset;
            }
        }
    });
    if overridden {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("This screen has its own background.").weak());
            if ui.small_button("Use the template background").clicked() {
                p.screens[i].background = None;
            }
        });
    }
    if bg != before {
        edit::set_background(p, i, scope, bg);
    }
}

/// Tilt presets: name and rotation in degrees.
pub const TILT_PRESETS: [(&str, f32); 5] =
    [("Straight", 0.0), ("Tilt left", -8.0), ("Tilt right", 8.0), ("Steep left", -16.0), ("Steep right", 16.0)];

/// Shadow presets.
pub fn shadow_presets() -> [(&'static str, Shadow); 4] {
    [
        ("No shadow", Shadow { dx: 0.0, dy: 0.0, blur: 0.0, color: Color::rgba(0, 0, 0, 0) }),
        ("Soft", Shadow { dx: 0.0, dy: 30.0, blur: 80.0, color: Color::rgba(0, 0, 0, 0x66) }),
        ("Deep", Shadow { dx: 0.0, dy: 45.0, blur: 60.0, color: Color::rgba(0, 0, 0, 0xa6) }),
        ("Floating", Shadow { dx: 0.0, dy: 90.0, blur: 140.0, color: Color::rgba(0, 0, 0, 0x59) }),
    ]
}

/// Group arrangements in the inspector's list.
pub const ARRANGEMENTS: [(Arrangement, &str); 3] =
    [(Arrangement::Overlap, "Overlap (main in front)"), (Arrangement::Fan, "Fan (sides tilted)"), (Arrangement::Row, "Row (side by side)")];

/// Frame types in the inspector's list.
pub const FRAME_KINDS: [(FrameKind, &str); 8] = [
    (FrameKind::None, "None"),
    (FrameKind::Auto, "Automatic (by screenshot shape)"),
    (FrameKind::Phone, "Phone"),
    (FrameKind::ClassicPhone, "Phone with home button"),
    (FrameKind::Tablet, "Tablet"),
    (FrameKind::Laptop, "Laptop"),
    (FrameKind::Window, "Desktop window"),
    (FrameKind::Image, "Frame image"),
];

fn shot(ui: &mut Ui, p: &mut Project, i: usize, scope: Scope, asks: &mut Vec<Ask>) {
    let mut st = p.screens[i].shot_style(&p.template);
    let before = st.clone();
    let grouped = !p.screens[i].group.is_empty();
    form(ui, "shot", |ui| {
        num(ui, "Padding", &mut st.padding, 0.0..=1000.0, 1.0);
        num(ui, "Corner radius", &mut st.radius, 0.0..=1000.0, 1.0);
        choice(ui, "Bleed", &mut st.bleed, &[(Bleed::Edge, "Run off the edge"), (Bleed::None, "Fit inside")]);
        num(ui, "Offset X", &mut st.offset_x, -5000.0..=5000.0, 1.0);
        num(ui, "Offset Y", &mut st.offset_y, -5000.0..=5000.0, 1.0);
        num(ui, "Scale", &mut st.scale, 0.05..=5.0, 0.005);
        num(ui, "Tilt", &mut st.rotation, -180.0..=180.0, 0.25);
        num(ui, "Shadow X", &mut st.shadow.dx, -5000.0..=5000.0, 1.0);
        num(ui, "Shadow Y", &mut st.shadow.dy, -5000.0..=5000.0, 1.0);
        num(ui, "Shadow blur", &mut st.shadow.blur, 0.0..=1000.0, 1.0);
        color(ui, "Shadow color", &mut st.shadow.color);
        if grouped {
            choice(ui, "Arrangement", &mut st.arrangement, &ARRANGEMENTS);
        }
        note(ui, "Lengths are in design units: 1/1000 of the canvas width");
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("Tilt:");
        for (name, deg) in TILT_PRESETS {
            if ui.small_button(name).clicked() {
                st.rotation = deg;
            }
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.label("Shadow:");
        for (name, sh) in shadow_presets() {
            if ui.small_button(name).clicked() {
                st.shadow = sh;
            }
        }
    });
    ui.separator();
    ui.label(egui::RichText::new("Device frame").strong());
    form(ui, "frame", |ui| {
        let was = st.frame.kind;
        if choice(ui, "Frame", &mut st.frame.kind, &FRAME_KINDS) && st.frame.kind == FrameKind::Image && st.frame.path.is_none() {
            st.frame.kind = was;
            asks.push(Ask::FrameImage);
        }
        match st.frame.kind {
            FrameKind::None => {}
            FrameKind::Image => {
                let l = ui.label("Frame image");
                ui.horizontal(|ui| {
                    ui.monospace(st.frame.path.as_deref().unwrap_or("")).labelled_by(l.id);
                    if ui.small_button("Choose\u{2026}").clicked() {
                        asks.push(Ask::FrameImage);
                    }
                });
                ui.end_row();
                let mut r = st.frame.screen.unwrap_or(FrameScreen { x: 0.0, y: 0.0, w: 1.0, h: 1.0, radius: 0.0 });
                let mut changed = num(ui, "Screen area X", &mut r.x, 0.0..=16384.0, 1.0);
                changed |= num(ui, "Screen area Y", &mut r.y, 0.0..=16384.0, 1.0);
                changed |= num(ui, "Screen area width", &mut r.w, 1.0..=16384.0, 1.0);
                changed |= num(ui, "Screen area height", &mut r.h, 1.0..=16384.0, 1.0);
                changed |= num(ui, "Screen corner radius", &mut r.radius, 0.0..=8192.0, 1.0);
                if changed {
                    st.frame.screen = Some(r);
                }
                note(ui, "In the frame image's pixels");
            }
            kind => {
                color(ui, "Frame color", &mut st.frame.color);
                color(ui, "Bezel color", &mut st.frame.bezel_color);
                num(ui, "Bezel thickness", &mut st.frame.bezel, 0.2..=4.0, 0.01);
                if matches!(kind, FrameKind::Phone | FrameKind::Auto) {
                    choice(ui, "Camera cutout", &mut st.frame.cutout, &[(Cutout::None, "None"), (Cutout::Pill, "Pill"), (Cutout::Hole, "Hole")]);
                }
                if matches!(kind, FrameKind::Phone | FrameKind::ClassicPhone | FrameKind::Auto) {
                    check(ui, "Side buttons", &mut st.frame.buttons);
                }
            }
        }
    });
    if st.frame.kind == FrameKind::Image {
        ui.horizontal(|ui| {
            if ui.small_button("Find screen area").on_hover_text("Use the transparent area around the image center").clicked() {
                asks.push(Ask::DetectFrameScreen);
            }
            if ui.small_button("Adjust screen area\u{2026}").clicked() {
                asks.push(Ask::FrameWindow);
            }
        });
    }
    if let Some(o) = p.screens[i].shot.clone() {
        let mut names = Vec::new();
        for (n, set) in [
            ("padding", o.padding.is_some()),
            ("radius", o.radius.is_some()),
            ("shadow", o.shadow.is_some()),
            ("bleed", o.bleed.is_some()),
            ("offset", o.offset_x.is_some() || o.offset_y.is_some()),
            ("scale", o.scale.is_some()),
            ("tilt", o.rotation.is_some()),
            ("frame", o.frame.is_some()),
            ("arrangement", o.arrangement.is_some()),
        ] {
            if set {
                names.push(n);
            }
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(egui::RichText::new(format!("This screen overrides: {}.", names.join(", "))).weak());
            if ui.small_button("Reset to template").clicked() {
                p.screens[i].shot = None;
            }
        });
    }
    if st != before {
        edit::set_shot_style(p, i, scope, &st);
    }
}

fn family_combo(ui: &mut Ui, family: &mut Option<String>, families: &[String]) -> bool {
    let current = family.clone().unwrap_or_else(|| format!("{} (bundled)", shotsmith_core::text::DEFAULT_FAMILY));
    let mut changed = false;
    let l = ui.label("Font");
    egui::ComboBox::from_id_salt("family")
        .selected_text(current)
        .show_ui(ui, |ui| {
            if ui.selectable_label(family.is_none(), format!("{} (bundled)", shotsmith_core::text::DEFAULT_FAMILY)).clicked() && family.is_some() {
                *family = None;
                changed = true;
            }
            for f in families.iter().filter(|f| f.as_str() != shotsmith_core::text::DEFAULT_FAMILY) {
                if ui.selectable_label(family.as_deref() == Some(f), f).clicked() && family.as_deref() != Some(f) {
                    *family = Some(f.clone());
                    changed = true;
                }
            }
        })
        .response
        .labelled_by(l.id);
    ui.end_row();
    changed
}

fn style_rows(ui: &mut Ui, st: &mut TextStyle, families: &[String]) {
    family_combo(ui, &mut st.family, families);
    let weights: Vec<(u16, &str)> = vec![
        (100, "100 Thin"),
        (200, "200"),
        (300, "300 Light"),
        (400, "400 Regular"),
        (500, "500"),
        (600, "600 Semibold"),
        (700, "700 Bold"),
        (800, "800 Extra bold"),
        (900, "900 Black"),
    ];
    choice(ui, "Weight", &mut st.weight, &weights);
    num(ui, "Size", &mut st.size, 1.0..=1000.0, 0.5);
    color(ui, "Text color", &mut st.color);
    check(ui, "Auto color", &mut st.auto_color);
    let mut has_accent = st.accent.is_some();
    if check(ui, "Accent color", &mut has_accent) {
        st.accent = has_accent.then_some(st.accent.unwrap_or(Color::rgb(0xff, 0xd6, 0x0a)));
    }
    if let Some(a) = st.accent.as_mut() {
        color(ui, "Accent", a);
    }
    choice(ui, "Align", &mut st.align, &[(TextAlign::Left, "Left"), (TextAlign::Center, "Center"), (TextAlign::Right, "Right")]);
    num(ui, "Line height", &mut st.line_height, 0.5..=4.0, 0.01);
    let mut ml = st.max_lines.unwrap_or(0) as f32;
    if num(ui, "Max lines", &mut ml, 0.0..=20.0, 0.05) {
        let n = ml.round() as u32;
        st.max_lines = (n > 0).then_some(n);
    }
}

fn scrim_rows(ui: &mut Ui, scrim: &mut Option<Scrim>) {
    form(ui, "scrim", |ui| {
        let mut kind = scrim.map(|s| s.kind);
        if choice(
            ui,
            "Scrim",
            &mut kind,
            &[(None, "None"), (Some(ScrimKind::Box), "Box behind the text"), (Some(ScrimKind::Fade), "Fade from the edge")],
        ) {
            *scrim = kind.map(|k| {
                let mut s = scrim.unwrap_or_default();
                if k == ScrimKind::Fade && s.kind != k {
                    s.padding = 160.0;
                }
                s.kind = k;
                s
            });
        }
        if let Some(s) = scrim.as_mut() {
            color(ui, "Scrim color", &mut s.color);
            num(ui, if s.kind == ScrimKind::Fade { "Fade length" } else { "Scrim padding" }, &mut s.padding, 0.0..=2000.0, 1.0);
            if s.kind == ScrimKind::Box {
                num(ui, "Scrim corners", &mut s.radius, 0.0..=1000.0, 1.0);
            }
            note(ui, "Behind the headline and subtitle on every screen");
        }
    });
}

fn text_element(ui: &mut Ui, p: &mut Project, i: usize, scope: Scope, which: Element, families: &[String]) {
    form(ui, "text-style", |ui| {
        let st = if which == Element::Headline { &mut p.template.headline } else { &mut p.template.subtitle };
        style_rows(ui, st, families);
        note(ui, "Text styles are shared by all screens. Auto color picks white or near-black from what is under the text");
        note(ui, "In the text: **strong**, ==accent== and ^^big^^");
    });
    ui.separator();
    scrim_rows(ui, &mut p.template.text.scrim);
    ui.separator();
    let mut pose = edit::text_pose(p, i);
    let before = pose;
    form(ui, "text-pose", |ui| {
        num(ui, "Text offset X", &mut pose.offset_x, -5000.0..=5000.0, 1.0);
        num(ui, "Text offset Y", &mut pose.offset_y, -5000.0..=5000.0, 1.0);
        num(ui, "Text scale", &mut pose.scale, 0.1..=5.0, 0.005);
    });
    if p.screens[i].text.is_some() {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("This screen moves or scales its text.").weak());
            if ui.small_button("Reset text position").clicked() {
                p.screens[i].text = None;
            }
        });
    }
    if pose != before {
        edit::set_text_pose(p, i, scope, pose);
    }
}

fn localized_row(ui: &mut Ui, label: &str, loc: &mut Localized, locale: &str, default_locale: &str, locales: &[String]) {
    let mut s = if loc.has(locale) { loc.get(locale, locale).unwrap_or_default().to_string() } else { String::new() };
    let hint = loc.get(locale, default_locale).filter(|_| !loc.has(locale)).map(|f| format!("(falls back to: {f})")).unwrap_or_default();
    if text_multi(ui, label, &mut s, &hint) {
        edit::set_localized(loc, locale, locales, &s);
    }
}

fn screen(ui: &mut Ui, p: &mut Project, i: usize, locale: &str, asks: &mut Vec<Ask>, picker: &mut Picker) {
    let locales = p.export_locales();
    let default_locale = p.default_locale.clone();
    let left = (p.screens.len() - i).min(MAX_PANORAMA as usize) as u32;
    let member_of = p.panorama_range(i).filter(|r| r.start != i).map(|r| p.screens[r.start].id.clone());
    let s = &mut p.screens[i];
    form(ui, "screen", |ui| {
        text(ui, "Screen id", &mut s.id);
        localized_row(ui, &format!("Headline ({locale})"), &mut s.headline, locale, &default_locale, &locales);
        localized_row(ui, &format!("Subtitle ({locale})"), &mut s.subtitle, locale, &default_locale, &locales);
        let mut list = s.sizes.as_ref().map(|v| v.join(", ")).unwrap_or_default();
        if text(ui, "Sizes", &mut list) {
            let v: Vec<String> = list.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect();
            s.sizes = (!v.is_empty()).then_some(v);
        }
        note(ui, "Size ids, classes or stores; empty means every size that is not opt-in");
        if let Some(lead) = &member_of {
            note(ui, &format!("Part of the panorama that starts at screen {lead:?}"));
        } else {
            let options: Vec<(u32, String)> =
                (1..=left.max(s.panorama)).map(|n| (n, if n == 1 { "Off".to_string() } else { format!("{n} screens") })).collect();
            let options: Vec<(u32, &str)> = options.iter().map(|(n, l)| (*n, l.as_str())).collect();
            choice(ui, "Panorama", &mut s.panorama, &options);
            note(ui, "This screen and the next ones share one wide background; move screenshots across the seams with Offset X");
        }
    });
    ui.label(egui::RichText::new("Screenshot").strong());
    let entries: Vec<(Option<String>, String)> = match &s.screenshot {
        ScreenshotRef::Path(p) => vec![(None, p.clone())],
        ScreenshotRef::ByClass(m) => m.iter().map(|(k, v)| (Some(k.clone()), v.clone())).collect(),
    };
    let mut remove = None;
    for (k, path) in &entries {
        let removable = k.as_ref().filter(|k| k.as_str() != "default");
        let mut draw = |ui: &mut Ui| {
            ui.horizontal(|ui| {
                ui.label(k.as_deref().unwrap_or("all sizes"));
                ui.monospace(path);
                if ui.small_button("Replace\u{2026}").clicked() {
                    asks.push(Ask::Screenshot(k.clone()));
                }
                if let Some(key) = removable
                    && ui.small_button("Remove").on_hover_text(REMOVE_HINT).clicked()
                {
                    remove = Some(key.clone());
                }
            });
        };
        match removable {
            Some(key) => {
                if picker.item(ui, Pick::ScreenshotClass(key.clone()), draw) {
                    remove = Some(key.clone());
                }
            }
            None => draw(ui),
        }
    }
    if let (Some(k), ScreenshotRef::ByClass(m)) = (remove, &mut s.screenshot) {
        m.remove(&k);
        picker.removed();
    }
    ui.horizontal_wrapped(|ui| {
        ui.label("Add a screenshot for:");
        for class in ["phone", "tablet", "wide"] {
            let has = matches!(&s.screenshot, ScreenshotRef::ByClass(m) if m.contains_key(class));
            if !has && ui.small_button(class).clicked() {
                asks.push(Ask::Screenshot(Some(class.to_string())));
            }
        }
    });
    if locale != default_locale {
        ui.label(egui::RichText::new(format!("Screenshot in {locale}")).strong());
        let own = s.by_locale.get(locale).and_then(|o| o.screenshot.as_ref()).map(|r| r.paths().join(", "));
        ui.horizontal_wrapped(|ui| {
            match &own {
                Some(p) => ui.monospace(p),
                None => ui.label(egui::RichText::new(format!("same as {default_locale}")).weak()),
            };
            if ui.small_button(format!("Use a {locale} screenshot\u{2026}")).clicked() {
                asks.push(Ask::LocaleScreenshot);
            }
            if own.is_some() && ui.small_button(format!("Use the {default_locale} screenshot")).clicked() {
                edit::set_locale_screenshot(s, locale, None);
            }
        });
        note(ui, "The app in this language: used at every size in this locale");
    }
    ui.label(egui::RichText::new("Group").strong());
    let mut remove = None;
    for (k, g) in s.group.iter().enumerate() {
        let hit = picker.item(ui, Pick::Group(k), |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("{}", k + 2));
                ui.monospace(g.paths().join(", "));
                if ui.small_button("Replace\u{2026}").on_hover_text("Choose another screenshot").clicked() {
                    asks.push(Ask::GroupShot(Some(k)));
                }
                if ui.small_button("Remove").on_hover_text(format!("Take this screenshot out of the group. {REMOVE_HINT}")).clicked() {
                    remove = Some(k);
                }
            });
        });
        if hit {
            remove = Some(k);
        }
    }
    if let Some(k) = remove {
        s.group.remove(k);
        picker.removed();
    }
    if s.group.len() < MAX_GROUP && ui.small_button("Add to group\u{2026}").on_hover_text("Show another screenshot with this one").clicked() {
        asks.push(Ask::GroupShot(None));
    }
    note(ui, "Up to two more screenshots shown with the main one; arrange them under Screenshot");
    badges(ui, &mut s.badges, locale, &default_locale, &locales, picker);
}

fn badges(ui: &mut Ui, list: &mut Vec<Badge>, locale: &str, default_locale: &str, locales: &[String], picker: &mut Picker) {
    ui.label(egui::RichText::new("Badges").strong());
    let mut remove = None;
    for (k, b) in list.iter_mut().enumerate() {
        let hit = picker.item(ui, Pick::Badge(k), |ui| {
            badge(ui, k, b, &mut remove, locale, default_locale, locales);
        });
        if hit {
            remove = Some(k);
        }
    }
    if let Some(k) = remove {
        list.remove(k);
        picker.removed();
    }
    if list.len() < MAX_BADGES && ui.small_button("Add badge").clicked() {
        list.push(Badge::new("New", 0.5, 0.06));
    }
    note(ui, "Badge X and Y are fractions of the canvas; a callout points at a spot in the screenshot (fractions of its width and height)");
}

fn badge(ui: &mut Ui, k: usize, b: &mut Badge, remove: &mut Option<usize>, locale: &str, default_locale: &str, locales: &[String]) {
    ui.push_id(("badge", k), |ui| {
        egui::CollapsingHeader::new(format!("Badge {}", k + 1)).default_open(true).show(ui, |ui| {
            form(ui, "badge", |ui| {
                localized_row(ui, &format!("Badge text ({locale})"), &mut b.text, locale, default_locale, locales);
                choice(ui, "Shape", &mut b.kind, &[(BadgeKind::Pill, "Pill"), (BadgeKind::Label, "Label")]);
                num(ui, "Badge X", &mut b.x, -0.5..=1.5, 0.002);
                num(ui, "Badge Y", &mut b.y, -0.5..=1.5, 0.002);
                num(ui, "Badge size", &mut b.size, 1.0..=1000.0, 0.5);
                color(ui, "Badge color", &mut b.color);
                color(ui, "Badge text color", &mut b.text_color);
                let mut points = b.pointer.is_some();
                if check(ui, "Points at the screenshot", &mut points) {
                    b.pointer = points.then_some(Pointer { x: 0.5, y: 0.5 });
                }
                if let Some(pt) = b.pointer.as_mut() {
                    num(ui, "Points at X", &mut pt.x, -1.0..=2.0, 0.002);
                    num(ui, "Points at Y", &mut pt.y, -1.0..=2.0, 0.002);
                }
            });
            if ui.small_button(format!("Remove badge {}", k + 1)).on_hover_text(REMOVE_HINT).clicked() {
                *remove = Some(k);
            }
        });
    });
}

fn layout(ui: &mut Ui, p: &mut Project) {
    let t = &mut p.template;
    form(ui, "layout", |ui| {
        choice(
            ui,
            "Layout",
            &mut t.layout,
            &[(LayoutKind::Auto, "Auto"), (LayoutKind::Stack, "Stack (text above or below)"), (LayoutKind::Side, "Side (text beside)")],
        );
        num(ui, "Side layout scale", &mut t.side_scale, 0.05..=4.0, 0.01);
        choice(ui, "Text position", &mut t.text.position, &[(TextPosition::Start, "Top or left"), (TextPosition::End, "Bottom or right")]);
        num(ui, "Text margin top/bottom", &mut t.text.margin_y, 0.0..=2000.0, 1.0);
        num(ui, "Text margin sides", &mut t.text.margin_x, 0.0..=2000.0, 1.0);
        num(ui, "Headline-subtitle gap", &mut t.text.gap, 0.0..=2000.0, 1.0);
        num(ui, "Side text column", &mut t.text.side_width, 0.1..=1.0, 0.005);
        let mut mh = t.text.max_height.unwrap_or(0.0);
        if num(ui, "Max text height", &mut mh, 0.0..=5000.0, 1.0) {
            t.text.max_height = (mh > 0.0).then_some(mh);
        }
        check(ui, "Shrink text to fit", &mut t.text.shrink);
        check(ui, "Mirror for right-to-left", &mut t.mirror_rtl);
        note(ui, "Max lines (in the text styles) and max text height of 0 mean no limit; text over a limit shows in Problems, or shrinks to fit");
        note(ui, "Right-to-left locales (Arabic, Hebrew, Persian, Urdu) swap left and right alignment and the side column");
        note(ui, "Shared by all screens");
    });
}

fn project(ui: &mut Ui, p: &mut Project, new_locale: &mut String, asks: &mut Vec<Ask>, picker: &mut Picker) {
    form(ui, "project", |ui| {
        text(ui, "Name", &mut p.name);
        text(ui, "Default locale", &mut p.default_locale);
    });
    ui.label(egui::RichText::new("Locales").strong());
    let mut remove = None;
    for l in p.export_locales() {
        if l == p.default_locale {
            ui.horizontal(|ui| {
                ui.monospace(&l);
                ui.label(egui::RichText::new("default").weak());
            });
            continue;
        }
        let hit = picker.item(ui, Pick::Locale(l.clone()), |ui| {
            ui.horizontal(|ui| {
                ui.monospace(&l);
                if ui.small_button(format!("Remove {l}")).on_hover_text(REMOVE_HINT).clicked() {
                    remove = Some(l.clone());
                }
            });
        });
        if hit {
            remove = Some(l.clone());
        }
    }
    if let Some(l) = remove {
        edit::remove_locale(p, &l);
        picker.removed();
    }
    ui.horizontal(|ui| {
        let r = ui.add(egui::TextEdit::singleline(new_locale).desired_width(80.0).hint_text("e.g. de"));
        let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if (ui.button("Add locale").clicked() || enter) && edit::add_locale(p, new_locale) {
            new_locale.clear();
        }
    });
    if ui.button("Translations\u{2026}").clicked() {
        asks.push(Ask::Translations);
    }
    ui.label(egui::RichText::new("Fonts").strong());
    let mut remove = None;
    for (k, f) in p.fonts.iter().enumerate() {
        let hit = picker.item(ui, Pick::Font(k), |ui| {
            ui.horizontal(|ui| {
                ui.monospace(f);
                if ui.small_button("Remove").on_hover_text(REMOVE_HINT).clicked() {
                    remove = Some(k);
                }
            });
        });
        if hit {
            remove = Some(k);
        }
    }
    if let Some(k) = remove {
        p.fonts.remove(k);
        picker.removed();
    }
    if ui.button("Add font\u{2026}").clicked() {
        asks.push(Ask::Font);
    }
    if ui.button("Recommended fonts\u{2026}").clicked() {
        asks.push(Ask::Fonts);
    }
    ui.label(egui::RichText::new("System fonts are never used, so exports look the same everywhere.").weak().small());
    ui.label(egui::RichText::new("Default export").strong());
    form(ui, "export-defaults", |ui| {
        check(ui, "Landscape", &mut p.export.landscape);
    });
    egui::CollapsingHeader::new("Default sizes").show(ui, |ui| {
        for z in sizes::CATALOG {
            let mut on = if p.export.sizes.is_empty() { z.default } else { p.export.sizes.iter().any(|s| s == z.id) };
            if ui.checkbox(&mut on, format!("{} ({}\u{d7}{})", z.label, z.width, z.height)).changed() {
                if p.export.sizes.is_empty() {
                    p.export.sizes = sizes::defaults().map(|d| d.id.to_string()).collect();
                }
                p.export.sizes.retain(|s| s != z.id);
                if on {
                    p.export.sizes = sizes::CATALOG
                        .iter()
                        .filter(|c| c.id == z.id || p.export.sizes.iter().any(|s| s == c.id))
                        .map(|c| c.id.to_string())
                        .collect();
                }
                let defaults: Vec<String> = sizes::defaults().map(|d| d.id.to_string()).collect();
                if p.export.sizes == defaults {
                    p.export.sizes.clear();
                }
            }
        }
    });
}
