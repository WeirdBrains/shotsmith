//! Editing operations for front ends: hit-testing, drags and snapping, scoped style edits, the screen
//! list and localized text. They are plain functions on the project model so the editor stays a thin
//! front end and the behavior is tested here.

use std::collections::BTreeMap;

use crate::layout::{Outline, TextRole};
use crate::project::{Background, Localized, Project, Screen, ScreenshotRef, ShotOverride, ShotStyle, TextOverride};
use crate::raster::Rect;

/// A thing on the canvas that can be selected.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Element {
    /// The canvas background.
    Background,
    /// The screenshot.
    Shot,
    /// The headline.
    Headline,
    /// The subtitle.
    Subtitle,
}

impl Element {
    /// Every element, in layer order from the top.
    pub const ALL: [Element; 4] = [Element::Headline, Element::Subtitle, Element::Shot, Element::Background];

    /// Display name.
    pub const fn name(self) -> &'static str {
        match self {
            Element::Background => "Background",
            Element::Shot => "Screenshot",
            Element::Headline => "Headline",
            Element::Subtitle => "Subtitle",
        }
    }

    /// True for the two text elements, which move and scale together as the text block.
    pub const fn is_text(self) -> bool {
        matches!(self, Element::Headline | Element::Subtitle)
    }
}

impl From<TextRole> for Element {
    fn from(r: TextRole) -> Self {
        match r {
            TextRole::Headline => Element::Headline,
            TextRole::Subtitle => Element::Subtitle,
        }
    }
}

/// Where a style edit goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scope {
    /// The template, shared by every screen. The current screen's override of the edited field is
    /// dropped so the change is visible.
    #[default]
    AllScreens,
    /// An override on the current screen only.
    ThisScreen,
}

fn rotate(p: (f32, f32), c: (f32, f32), deg: f32) -> (f32, f32) {
    let (s, co) = deg.to_radians().sin_cos();
    let (dx, dy) = (p.0 - c.0, p.1 - c.1);
    (c.0 + dx * co - dy * s, c.1 + dx * s + dy * co)
}

fn contains(r: &Rect, x: f32, y: f32) -> bool {
    x >= r.x && x <= r.x + r.w && y >= r.y && y <= r.y + r.h
}

impl Outline {
    /// The topmost element at canvas pixel (`x`, `y`): text, then the screenshot (honoring its tilt),
    /// then the background.
    pub fn hit(&self, x: f32, y: f32) -> Element {
        for (role, r) in &self.texts {
            if contains(r, x, y) {
                return (*role).into();
            }
        }
        if let Some((r, rot)) = &self.shot {
            let p = rotate((x, y), r.center(), -rot);
            if contains(r, p.0, p.1) {
                return Element::Shot;
            }
        }
        for (r, rot) in &self.others {
            let p = rotate((x, y), r.center(), -rot);
            if contains(r, p.0, p.1) {
                return Element::Shot;
            }
        }
        Element::Background
    }

    /// Bounding box of an element in canvas pixels: the screenshot before tilt, a text box, or the canvas.
    pub fn bounds(&self, e: Element) -> Option<Rect> {
        match e {
            Element::Background => Some(Rect { x: 0.0, y: 0.0, w: self.width as f32, h: self.height as f32 }),
            Element::Shot => self.shot.map(|(r, _)| r),
            Element::Headline => self.texts.iter().find(|(role, _)| *role == TextRole::Headline).map(|(_, r)| *r),
            Element::Subtitle => self.texts.iter().find(|(role, _)| *role == TextRole::Subtitle).map(|(_, r)| *r),
        }
    }

    /// The four corners of the tilted screenshot, clockwise from top left.
    pub fn shot_corners(&self) -> Option<[(f32, f32); 4]> {
        let (r, rot) = self.shot?;
        let c = r.center();
        Some([(r.x, r.y), (r.right(), r.y), (r.right(), r.bottom()), (r.x, r.bottom())].map(|p| rotate(p, c, rot)))
    }

    /// The four corners of each tilted group screenshot, clockwise from top left.
    pub fn other_corners(&self) -> Vec<[(f32, f32); 4]> {
        self.others
            .iter()
            .map(|(r, rot)| {
                let c = r.center();
                [(r.x, r.y), (r.right(), r.y), (r.right(), r.bottom()), (r.x, r.bottom())].map(|p| rotate(p, c, *rot))
            })
            .collect()
    }

    /// Converts a pixel distance on this canvas to design units.
    pub fn to_units(&self, px: f32) -> f32 {
        if self.unit > 0.0 { px / self.unit } else { 0.0 }
    }
}

/// A snap guide: a line on the canvas, in canvas pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Guide {
    /// A vertical line at this x.
    Vertical(f32),
    /// A horizontal line at this y.
    Horizontal(f32),
}

/// Snaps the center (`cx`, `cy`) of a moving box to the canvas's center lines when it is within
/// `threshold` pixels. Returns the correction to add and the guides to show.
pub fn snap_to_center(outline: &Outline, cx: f32, cy: f32, threshold: f32) -> ((f32, f32), Vec<Guide>) {
    let (mx, my) = (outline.width as f32 / 2.0, outline.height as f32 / 2.0);
    let mut fix = (0.0, 0.0);
    let mut guides = Vec::new();
    if (cx - mx).abs() <= threshold {
        fix.0 = mx - cx;
        guides.push(Guide::Vertical(mx));
    }
    if (cy - my).abs() <= threshold {
        fix.1 = my - cy;
        guides.push(Guide::Horizontal(my));
    }
    (fix, guides)
}

/// The scale factor for a resize drag about `center` from `start` to `now`.
pub fn drag_scale(center: (f32, f32), start: (f32, f32), now: (f32, f32)) -> f32 {
    let d0 = (start.0 - center.0).hypot(start.1 - center.1);
    let d1 = (now.0 - center.0).hypot(now.1 - center.1);
    if d0 < 1.0 { 1.0 } else { d1 / d0 }
}

/// The change in degrees (clockwise) of a rotate drag about `center` from `start` to `now`.
pub fn drag_angle(center: (f32, f32), start: (f32, f32), now: (f32, f32)) -> f32 {
    let a0 = (start.1 - center.1).atan2(start.0 - center.0);
    let a1 = (now.1 - center.1).atan2(now.0 - center.0);
    let mut d = (a1 - a0).to_degrees();
    while d > 180.0 {
        d -= 360.0;
    }
    while d < -180.0 {
        d += 360.0;
    }
    d
}

/// Rounds `deg` to a multiple of `step` when within `threshold` of one; also keeps it in -180..=180.
pub fn snap_angle(deg: f32, step: f32, threshold: f32) -> f32 {
    let mut d = deg % 360.0;
    if d > 180.0 {
        d -= 360.0;
    } else if d < -180.0 {
        d += 360.0;
    }
    let near = (d / step).round() * step;
    if (d - near).abs() <= threshold { near } else { d }
}

macro_rules! scoped_fields {
    ($old:expr, $new:expr, $tmpl:expr, $ovr:expr, $scope:expr, [$($f:ident),*]) => {
        $(
            if $new.$f != $old.$f {
                match $scope {
                    Scope::AllScreens => {
                        $tmpl.$f = $new.$f;
                        $ovr.$f = None;
                    }
                    Scope::ThisScreen => $ovr.$f = Some($new.$f),
                }
            }
        )*
    };
}

/// Applies an edited screenshot style. `new` is the effective style of screen `screen` after the edit;
/// only fields that differ from the current effective style are written, to the template or the
/// screen's override depending on `scope`.
pub fn set_shot_style(project: &mut Project, screen: usize, scope: Scope, new: &ShotStyle) {
    let Some(s) = project.screens.get_mut(screen) else { return };
    let old = s.shot_style(&project.template);
    let mut o = s.shot.clone().unwrap_or_default();
    let t = &mut project.template.shot;
    scoped_fields!(old, new, t, o, scope, [padding, radius, shadow, bleed, offset_x, offset_y, scale, rotation, arrangement]);
    if new.frame != old.frame {
        match scope {
            Scope::AllScreens => {
                t.frame = new.frame.clone();
                o.frame = None;
            }
            Scope::ThisScreen => o.frame = Some(new.frame.clone()),
        }
    }
    s.shot = (!o.is_empty()).then_some(o);
}

/// The text nudge and scale of a screen: offset in design units and font scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextPose {
    /// Horizontal nudge.
    pub offset_x: f32,
    /// Vertical nudge.
    pub offset_y: f32,
    /// Font scale.
    pub scale: f32,
}

/// The effective text pose of screen `screen`.
pub fn text_pose(project: &Project, screen: usize) -> TextPose {
    let tb = project.screens.get(screen).map(|s| s.text_block(&project.template)).unwrap_or_else(|| project.template.text.clone());
    TextPose { offset_x: tb.offset_x, offset_y: tb.offset_y, scale: tb.scale }
}

/// Sets the text pose of screen `screen`, in the template or the screen's override depending on `scope`.
pub fn set_text_pose(project: &mut Project, screen: usize, scope: Scope, new: TextPose) {
    let old = text_pose(project, screen);
    let Some(s) = project.screens.get_mut(screen) else { return };
    let mut o = s.text.unwrap_or_default();
    let t = &mut project.template.text;
    scoped_fields!(old, new, t, o, scope, [offset_x, offset_y, scale]);
    s.text = (!o.is_empty()).then_some(o);
}

/// Sets the background of screen `screen`: the template's (dropping the screen's override) or an
/// override on the screen, depending on `scope`.
pub fn set_background(project: &mut Project, screen: usize, scope: Scope, bg: Background) {
    match scope {
        Scope::AllScreens => {
            project.template.background = bg;
            if let Some(s) = project.screens.get_mut(screen) {
                s.background = None;
            }
        }
        Scope::ThisScreen => {
            if let Some(s) = project.screens.get_mut(screen) {
                s.background = Some(bg);
            }
        }
    }
}

/// Removes every per-screen style override of screen `screen` (background, screenshot style, text pose).
pub fn reset_overrides(project: &mut Project, screen: usize) {
    if let Some(s) = project.screens.get_mut(screen) {
        s.background = None;
        s.shot = None::<ShotOverride>;
        s.text = None::<TextOverride>;
    }
}

/// Turns any string into a valid screen id: lowercase letters, digits, `-` and `_`, at most 40 characters.
pub fn sanitize_id(raw: &str) -> String {
    let mut out = String::new();
    for c in raw.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' {
            out.push(c);
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let out: String = out.trim_matches('-').chars().take(40).collect();
    let out = out.trim_matches('-').to_string();
    if out.is_empty() { "screen".to_string() } else { out }
}

/// A screen id based on `base` that no screen uses yet (`base`, `base-2`, `base-3`, ...).
pub fn unique_screen_id(project: &Project, base: &str) -> String {
    let base = sanitize_id(base);
    let taken = |id: &str| project.screens.iter().any(|s| s.id == id);
    if !taken(&base) {
        return base;
    }
    (2..).map(|n| format!("{base}-{n}")).find(|id| !taken(id)).expect("some id is free")
}

/// Adds a screen for a project-relative screenshot path, after `after` (or at the end). The id comes
/// from the file name. Returns the new screen's index.
pub fn add_screen(project: &mut Project, screenshot: &str, after: Option<usize>) -> usize {
    let stem = std::path::Path::new(screenshot).file_stem().and_then(|s| s.to_str()).unwrap_or("screen");
    let id = unique_screen_id(project, stem);
    let at = after.map(|i| (i + 1).min(project.screens.len())).unwrap_or(project.screens.len());
    project.screens.insert(at, Screen::new(&id, screenshot));
    at
}

/// Duplicates screen `i` right after it, with a fresh id. Returns the copy's index.
pub fn duplicate_screen(project: &mut Project, i: usize) -> Option<usize> {
    let mut copy = project.screens.get(i)?.clone();
    copy.id = unique_screen_id(project, &copy.id);
    project.screens.insert(i + 1, copy);
    Some(i + 1)
}

/// Removes screen `i`.
pub fn remove_screen(project: &mut Project, i: usize) -> Option<Screen> {
    (i < project.screens.len()).then(|| project.screens.remove(i))
}

/// Moves screen `from` to position `to` (clamped). Returns the new index.
pub fn move_screen(project: &mut Project, from: usize, to: usize) -> Option<usize> {
    if from >= project.screens.len() {
        return None;
    }
    let s = project.screens.remove(from);
    let to = to.min(project.screens.len());
    project.screens.insert(to, s);
    Some(to)
}

/// Sets the text for `locale` in a localized string. A plain string stays plain while the project has one locale; otherwise it becomes a per-locale map
/// (every locale keeps the old text) before `locale` changes. Empty text removes the locale's entry.
pub fn set_localized(loc: &mut Localized, locale: &str, export_locales: &[String], text: &str) {
    if let Localized::All(old) = loc {
        if export_locales.len() <= 1 && export_locales.iter().all(|l| l == locale) {
            *old = text.to_string();
            return;
        }
        let old = old.clone();
        let mut m = BTreeMap::new();
        if !old.is_empty() {
            for l in export_locales {
                m.insert(l.clone(), old.clone());
            }
        }
        *loc = Localized::ByLocale(m);
    }
    if let Localized::ByLocale(m) = loc {
        if text.is_empty() {
            m.remove(locale);
        } else {
            m.insert(locale.to_string(), text.to_string());
        }
    }
}

/// Sets a screen's screenshot: for every size (`key` None), or for a size id or class key such as
/// `phone`, keeping the others (a single path becomes the `default` entry).
pub fn set_screenshot(screen: &mut Screen, key: Option<&str>, path: &str) {
    match key {
        None => screen.screenshot = ScreenshotRef::Path(path.to_string()),
        Some(k) => {
            if let ScreenshotRef::Path(p) = &screen.screenshot {
                screen.screenshot = ScreenshotRef::ByClass(BTreeMap::from([("default".to_string(), p.clone())]));
            }
            if let ScreenshotRef::ByClass(m) = &mut screen.screenshot {
                m.insert(k.to_string(), path.to_string());
            }
        }
    }
}

/// Adds a locale to the export list (which then also lists the default locale). Returns false if it was there.
pub fn add_locale(project: &mut Project, code: &str) -> bool {
    let code = code.trim();
    if code.is_empty() || project.export_locales().iter().any(|l| l == code) {
        return false;
    }
    if project.locales.is_empty() {
        project.locales.push(project.default_locale.clone());
    }
    project.locales.push(code.to_string());
    true
}

/// Removes a locale and its strings. The default locale cannot be removed. Returns false if nothing changed.
pub fn remove_locale(project: &mut Project, code: &str) -> bool {
    if code == project.default_locale || !project.locales.iter().any(|l| l == code) {
        return false;
    }
    project.locales.retain(|l| l != code);
    if project.locales.len() == 1 {
        project.locales.clear();
    }
    for s in &mut project.screens {
        for loc in [&mut s.headline, &mut s.subtitle] {
            if let Localized::ByLocale(m) = loc {
                m.remove(code);
            }
        }
        s.by_locale.remove(code);
        for b in &mut s.badges {
            if let Localized::ByLocale(m) = &mut b.text {
                m.remove(code);
            }
        }
    }
    true
}

/// Gives `screen` its own screenshot (one file for every size) in `locale`, or with `None` goes back to
/// the screen's own screenshot there. An entry left with nothing in it is removed.
pub fn set_locale_screenshot(screen: &mut Screen, locale: &str, path: Option<&str>) {
    let o = screen.by_locale.entry(locale.to_string()).or_default();
    o.screenshot = path.map(|p| ScreenshotRef::Path(p.to_string()));
    if o.is_empty() {
        screen.by_locale.remove(locale);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outline() -> Outline {
        Outline {
            width: 1000,
            height: 2000,
            unit: 1.0,
            shot: Some((Rect { x: 300.0, y: 800.0, w: 400.0, h: 800.0 }, 0.0)),
            others: vec![(Rect { x: 600.0, y: 900.0, w: 300.0, h: 600.0 }, 8.0)],
            texts: vec![(TextRole::Headline, Rect { x: 70.0, y: 100.0, w: 860.0, h: 90.0 })],
            notes: Vec::new(),
        }
    }

    fn project() -> Project {
        let mut p = Project::new("T");
        p.screens.push(Screen::new("one", "assets/one.png"));
        p.screens.push(Screen::new("two", "assets/two.png"));
        p
    }

    #[test]
    fn hit_testing_finds_text_then_the_tilted_screenshot_then_the_background() {
        let mut o = outline();
        assert_eq!(o.hit(500.0, 150.0), Element::Headline);
        assert_eq!(o.hit(500.0, 1200.0), Element::Shot);
        assert_eq!(o.hit(310.0, 805.0), Element::Shot);
        assert_eq!(o.hit(50.0, 1900.0), Element::Background);
        // A group screenshot beside the main one selects the screenshot too.
        assert_eq!(o.hit(850.0, 1200.0), Element::Shot);
        assert_eq!(o.hit(950.0, 1200.0), Element::Background);
        assert_eq!(o.other_corners().len(), 1);
        o.others.clear();
        // Tilted 90 degrees, the shot is 800 wide and 400 tall about the same center.
        o.shot = Some((o.shot.unwrap().0, 90.0));
        assert_eq!(o.hit(310.0, 805.0), Element::Background);
        assert_eq!(o.hit(150.0, 1200.0), Element::Shot);
        let c = o.shot_corners().unwrap();
        assert!((c[0].0 - 900.0).abs() < 0.01 && (c[0].1 - 1000.0).abs() < 0.01, "{c:?}");
    }

    #[test]
    fn drags_convert_to_units_scales_and_angles() {
        let mut o = outline();
        o.unit = 0.5;
        assert_eq!(o.to_units(10.0), 20.0);
        assert_eq!(drag_scale((0.0, 0.0), (10.0, 0.0), (0.0, 20.0)), 2.0);
        assert!((drag_angle((0.0, 0.0), (10.0, 0.0), (0.0, 10.0)) - 90.0).abs() < 1e-4);
        assert!((drag_angle((0.0, 0.0), (-10.0, 1.0), (-10.0, -1.0)) - 11.42).abs() < 0.1, "wraps around 180");
        assert_eq!(snap_angle(1.5, 15.0, 2.0), 0.0);
        assert_eq!(snap_angle(8.0, 15.0, 2.0), 8.0);
        assert_eq!(snap_angle(350.0, 15.0, 0.5), -10.0);
    }

    #[test]
    fn snapping_pulls_centers_onto_the_canvas_center_lines() {
        let o = outline();
        let ((dx, dy), g) = snap_to_center(&o, 503.0, 1300.0, 5.0);
        assert_eq!((dx, dy), (-3.0, 0.0));
        assert_eq!(g, vec![Guide::Vertical(500.0)]);
        let (_, g) = snap_to_center(&o, 400.0, 998.0, 5.0);
        assert_eq!(g, vec![Guide::Horizontal(1000.0)]);
    }

    #[test]
    fn scoped_shot_edits_go_to_the_template_or_the_screen() {
        let mut p = project();
        let mut st = p.screens[0].shot_style(&p.template);
        st.rotation = -6.0;
        set_shot_style(&mut p, 0, Scope::ThisScreen, &st);
        assert_eq!(p.screens[0].shot.as_ref().unwrap().rotation, Some(-6.0));
        assert_eq!(p.template.shot.rotation, 0.0);
        assert_eq!(p.screens[1].shot_style(&p.template).rotation, 0.0);

        // An all-screens edit of the same field moves it to the template and drops the override.
        st.rotation = 4.0;
        set_shot_style(&mut p, 0, Scope::AllScreens, &st);
        assert_eq!(p.template.shot.rotation, 4.0);
        assert!(p.screens[0].shot.is_none());
        assert_eq!(p.screens[1].shot_style(&p.template).rotation, 4.0);

        // Unchanged fields are not copied into an override.
        let mut st = p.screens[1].shot_style(&p.template);
        st.padding = 10.0;
        set_shot_style(&mut p, 1, Scope::ThisScreen, &st);
        assert_eq!(p.screens[1].shot, Some(ShotOverride { padding: Some(10.0), ..Default::default() }));
    }

    #[test]
    fn text_pose_and_background_follow_the_scope() {
        let mut p = project();
        set_text_pose(&mut p, 1, Scope::ThisScreen, TextPose { offset_x: 5.0, offset_y: 0.0, scale: 1.2 });
        assert_eq!(p.screens[1].text, Some(TextOverride { offset_x: Some(5.0), offset_y: None, scale: Some(1.2) }));
        assert_eq!(text_pose(&p, 0).scale, 1.0);
        set_text_pose(&mut p, 0, Scope::AllScreens, TextPose { offset_x: 0.0, offset_y: 9.0, scale: 1.0 });
        assert_eq!(p.template.text.offset_y, 9.0);
        assert_eq!(text_pose(&p, 1), TextPose { offset_x: 5.0, offset_y: 9.0, scale: 1.2 });

        let red = Background::Solid { color: crate::Color::rgb(255, 0, 0) };
        set_background(&mut p, 1, Scope::ThisScreen, red.clone());
        assert_eq!(p.screens[1].background, Some(red.clone()));
        set_background(&mut p, 1, Scope::AllScreens, red.clone());
        assert_eq!(p.template.background, red);
        assert!(p.screens[1].background.is_none());
        reset_overrides(&mut p, 1);
        assert!(p.screens[1].text.is_none());
    }

    #[test]
    fn screen_ids_are_sanitized_and_unique() {
        let p = project();
        assert_eq!(sanitize_id("Simulator Screenshot - iPhone 16 Pro"), "simulator-screenshot-iphone-16-pro");
        assert_eq!(sanitize_id("!!!"), "screen");
        assert_eq!(unique_screen_id(&p, "One"), "one-2");
        assert_eq!(unique_screen_id(&p, "three"), "three");
    }

    #[test]
    fn screens_can_be_added_duplicated_moved_and_removed() {
        let mut p = project();
        assert_eq!(add_screen(&mut p, "assets/Home Screen.png", Some(0)), 1);
        assert_eq!(p.screens[1].id, "home-screen");
        assert_eq!(duplicate_screen(&mut p, 1), Some(2));
        assert_eq!(p.screens[2].id, "home-screen-2");
        assert_eq!(move_screen(&mut p, 0, 99), Some(3));
        let ids: Vec<_> = p.screens.iter().map(|s| s.id.as_str()).collect();
        assert_eq!(ids, ["home-screen", "home-screen-2", "two", "one"]);
        assert_eq!(remove_screen(&mut p, 0).unwrap().id, "home-screen");
        assert!(remove_screen(&mut p, 9).is_none());
        assert!(p.validate(None).iter().all(|i| !i.message.contains("duplicate")));
    }

    #[test]
    fn localized_text_stays_plain_until_there_are_several_locales() {
        let en = vec!["en".to_string()];
        let mut l = Localized::All("Hi".into());
        set_localized(&mut l, "en", &en, "Hello");
        assert_eq!(l, Localized::All("Hello".into()));
        let both = vec!["en".to_string(), "de".to_string()];
        set_localized(&mut l, "de", &both, "Hallo");
        assert_eq!(l.get("en", "en"), Some("Hello"));
        assert_eq!(l.get("de", "en"), Some("Hallo"));
        set_localized(&mut l, "de", &both, "");
        assert!(!l.has("de"));
    }

    #[test]
    fn screenshots_can_be_set_per_class() {
        let mut s = Screen::new("a", "assets/a.png");
        set_screenshot(&mut s, Some("tablet"), "assets/a-tab.png");
        let tablet = crate::sizes::find("play-tablet-10").unwrap();
        let phone = crate::sizes::find("ios-iphone-6.9").unwrap();
        assert_eq!(s.screenshot.resolve(tablet), Some("assets/a-tab.png"));
        assert_eq!(s.screenshot.resolve(phone), Some("assets/a.png"));
        set_screenshot(&mut s, None, "assets/b.png");
        assert_eq!(s.screenshot, ScreenshotRef::Path("assets/b.png".into()));
    }

    #[test]
    fn locales_are_added_and_removed_with_their_strings() {
        let mut p = project();
        assert!(add_locale(&mut p, "de"));
        assert!(!add_locale(&mut p, "de"));
        assert_eq!(p.locales, ["en", "de"]);
        let locales = p.export_locales();
        set_localized(&mut p.screens[0].headline, "de", &locales, "Hallo");
        assert!(remove_locale(&mut p, "de"));
        assert!(p.locales.is_empty());
        assert!(!p.screens[0].headline.has("de"));
        assert!(!remove_locale(&mut p, "en"));
    }
}
