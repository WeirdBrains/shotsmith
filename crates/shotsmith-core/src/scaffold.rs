//! `shotsmith new`: creates a project directory with a template, sample screenshots and German strings.

use std::collections::BTreeMap;
use std::path::Path;

use crate::error::{Error, Result};
use crate::project::{
    Arrangement, Background, Badge, Cutout, Frame, FrameKind, Localized, PROJECT_FILE, Project, Screen, ScreenshotRef, ShotOverride, Stop,
};
use crate::render::encode_png;
use crate::samples::{self, SampleKind};
use crate::text::TextEngine;

/// Sample screenshot size for phones (a 6.1-inch-class portrait capture).
pub const PHONE_SAMPLE: (u32, u32) = (1170, 2532);
/// Sample screenshot size for tablets.
pub const TABLET_SAMPLE: (u32, u32) = (1668, 2388);

fn lin(angle: f32, a: &str, b: &str) -> Background {
    Background::Linear { angle, stops: vec![Stop { at: 0.0, color: a.parse().expect("color") }, Stop { at: 1.0, color: b.parse().expect("color") }] }
}

fn loc(en: &str, de: &str) -> Localized {
    Localized::ByLocale(BTreeMap::from([("en".to_string(), en.to_string()), ("de".to_string(), de.to_string())]))
}

/// The example project: four screens, English and German, with sample screenshots under `assets/`.
/// It shows the main features: generic device frames picked by screenshot shape, a hero group on the
/// first screen, a tilted screenshot, and a panorama across the last two screens.
pub fn example_project(name: &str) -> Project {
    let mut p = Project::new(name);
    p.locales = vec!["en".into(), "de".into()];
    p.template.shot.frame = Frame { kind: FrameKind::Auto, cutout: Cutout::Pill, ..Frame::default() };
    // ==accent== spans in the headlines use this color.
    p.template.headline.accent = Some("#ffd60a".parse().expect("color"));
    let shot = |k: SampleKind| {
        ScreenshotRef::ByClass(BTreeMap::from([
            ("phone".to_string(), format!("assets/phone-{}.png", k.name())),
            ("tablet".to_string(), format!("assets/tablet-{}.png", k.name())),
            ("default".to_string(), format!("assets/phone-{}.png", k.name())),
        ]))
    };
    let screens = [
        (
            SampleKind::Today,
            "today",
            loc("Your day at a glance", "Dein Tag auf einen Blick"),
            loc("Steps, sleep and goals in one place", "Schritte, Schlaf und Ziele an einem Ort"),
            None,
            None,
        ),
        (
            SampleKind::Activity,
            "activity",
            loc("Every ==move== counts", "Jede ==Bewegung== zählt"),
            loc("Runs, rides, swims and more", "Laufen, Radfahren, Schwimmen und mehr"),
            Some(lin(160.0, "#0f3d3e", "#14b8a6")),
            Some(ShotOverride { rotation: Some(-5.0), offset_x: Some(10.0), ..Default::default() }),
        ),
        (
            SampleKind::Insights,
            "insights",
            loc("See what works", "Erkenne, was wirkt"),
            loc("Weekly trends that keep you going", "Wöchentliche Trends, die motivieren"),
            // The panorama's background runs across this screen and the next.
            Some(Background::Linear {
                angle: 115.0,
                stops: vec![
                    Stop { at: 0.0, color: "#7a2e12".parse().expect("color") },
                    Stop { at: 0.4, color: "#e4572e".parse().expect("color") },
                    Stop { at: 0.75, color: "#6d28d9".parse().expect("color") },
                    Stop { at: 1.0, color: "#161b2e".parse().expect("color") },
                ],
            }),
            None,
        ),
        (
            SampleKind::Profile,
            "profile",
            loc("Make it yours", "Mach es zu deinem"),
            loc("Reminders and privacy, your way", "Erinnerungen und Datenschutz nach Wunsch"),
            None,
            None,
        ),
    ];
    for (i, (kind, id, headline, subtitle, background, shot_override)) in screens.into_iter().enumerate() {
        p.screens.push(Screen {
            id: id.into(),
            screenshot: shot(kind),
            group: Vec::new(),
            headline,
            subtitle,
            background,
            shot: shot_override,
            text: None,
            // The first screen is also the Play feature graphic.
            sizes: (i == 0).then(|| vec!["app-store".into(), "play-store".into()]),
            panorama: 1,
            by_locale: BTreeMap::new(),
            badges: Vec::new(),
        });
    }
    // A hero image of three screens fanned out on the first screen.
    p.screens[0].group = vec![shot(SampleKind::Activity), shot(SampleKind::Insights)];
    p.screens[0].shot = Some(ShotOverride { arrangement: Some(Arrangement::Fan), scale: Some(1.18), offset_y: Some(110.0), ..Default::default() });
    p.screens[2].panorama = 2;
    // A "New" badge on the second screen's Month tab, with its own German text.
    let mut new = Badge::new("New", 0.80, 0.30);
    new.text = loc("New", "Neu");
    p.screens[1].badges = vec![new];
    p
}

/// Creates a project in `dir`. With `with_samples`, also draws the sample screenshots into `assets/`.
/// Refuses to overwrite an existing project file.
pub fn create_project(dir: &Path, name: &str, with_samples: bool) -> Result<Project> {
    let file = dir.join(PROJECT_FILE);
    if file.exists() {
        return Err(Error::Invalid(format!("{} already exists", file.display())));
    }
    let assets = dir.join("assets");
    std::fs::create_dir_all(&assets).map_err(|e| Error::io(&assets, e))?;
    let mut project;
    if with_samples {
        project = example_project(name);
        let mut engine = TextEngine::new(vec![]);
        for kind in SampleKind::ALL {
            for (prefix, (w, h)) in [("phone", PHONE_SAMPLE), ("tablet", TABLET_SAMPLE)] {
                let img = samples::generate(kind, w, h, &mut engine);
                let path = assets.join(format!("{prefix}-{}.png", kind.name()));
                std::fs::write(&path, encode_png(&img)?).map_err(|e| Error::io(&path, e))?;
            }
        }
    } else {
        project = Project::new(name);
        project.locales = Vec::new();
    }
    project.save(&file)?;
    Ok(project)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example_project_is_valid_and_complete() {
        let dir = tempfile::tempdir().unwrap();
        let p = create_project(dir.path(), "Trailmix", true).unwrap();
        let issues = p.validate(Some(dir.path()));
        assert!(issues.is_empty(), "{issues:?}");
        assert_eq!(p.screens.len(), 4);
        assert!(dir.path().join("assets/phone-today.png").is_file());
        assert!(dir.path().join("assets/tablet-profile.png").is_file());
        let (loaded, _) = Project::load(&dir.path().join(PROJECT_FILE)).unwrap();
        assert_eq!(loaded, p);
    }

    #[test]
    fn refuses_to_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        create_project(dir.path(), "A", false).unwrap();
        let e = create_project(dir.path(), "B", true).unwrap_err();
        assert!(e.to_string().contains("already exists"), "{e}");
    }

    #[test]
    fn empty_project_has_no_screens_yet() {
        let dir = tempfile::tempdir().unwrap();
        let p = create_project(dir.path(), "Blank", false).unwrap();
        assert!(p.screens.is_empty());
        assert!(dir.path().join("assets").is_dir());
    }
}
