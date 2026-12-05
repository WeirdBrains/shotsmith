//! Export: plans which images to render and writes them as PNGs in store/device/locale folders.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use crate::assets::Assets;
use crate::error::{Error, Result};
use crate::fastlane::{self, Layout};
use crate::project::Project;
use crate::render::{Renderer, encode_png};
use crate::sizes::{self, SizeSpec};

/// Which images to render. Empty or `None` fields mean "everything the project says".
#[derive(Clone, Debug, Default)]
pub struct ExportOptions {
    /// Size ids. `None` uses the project's `export.sizes`, or the default set.
    pub sizes: Option<Vec<String>>,
    /// Locales. `None` uses the project's locales.
    pub locales: Option<Vec<String>>,
    /// Screen ids. `None` renders every screen.
    pub screens: Option<Vec<String>>,
    /// Landscape for portrait sizes. `None` uses the project's setting.
    pub landscape: Option<bool>,
    /// How the folders are laid out.
    pub layout: Layout,
}

/// One image to render.
#[derive(Clone, Debug)]
pub struct Job {
    /// Index of the screen in the project.
    pub screen: usize,
    /// The size.
    pub size: &'static SizeSpec,
    /// The locale.
    pub locale: String,
    /// Landscape orientation.
    pub landscape: bool,
    /// Output path relative to the output directory: `store/size/locale/NN-screen.png`, or a fastlane path.
    pub path: PathBuf,
}

/// Works out the jobs for `opts`. Errors on unknown size, locale or screen ids.
pub fn plan(project: &Project, opts: &ExportOptions) -> Result<Vec<Job>> {
    let size_ids: Vec<String> = match (&opts.sizes, project.export.sizes.is_empty()) {
        (Some(s), _) => s.clone(),
        (None, false) => project.export.sizes.clone(),
        (None, true) => sizes::defaults().map(|s| s.id.to_string()).collect(),
    };
    let mut specs = Vec::new();
    for id in &size_ids {
        let s = sizes::find(id).ok_or_else(|| Error::Invalid(format!("unknown size {id:?}; run `shotsmith sizes` to list them")))?;
        if !specs.iter().any(|x: &&SizeSpec| x.id == s.id) {
            specs.push(s);
        }
    }
    let locales = opts.locales.clone().unwrap_or_else(|| project.export_locales());
    let known = project.export_locales();
    for l in &locales {
        if !known.contains(l) {
            return Err(Error::Invalid(format!("locale {l:?} is not in the project (locales: {})", known.join(", "))));
        }
    }
    if let Some(wanted) = &opts.screens {
        for id in wanted {
            if !project.screens.iter().any(|s| &s.id == id) {
                return Err(Error::Invalid(format!("no screen with id {id:?}")));
            }
        }
    }
    let landscape = opts.landscape.unwrap_or(project.export.landscape);
    let store_locale = |size: &SizeSpec, locale: &str| -> Result<String> {
        match opts.layout {
            Layout::Folders => Ok(locale.to_string()),
            Layout::Fastlane => fastlane::locale_name(locale, size.store, &project.export.locale_map).map_err(Error::Invalid),
        }
    };
    let mut jobs = Vec::new();
    for size in specs {
        // Numbering counts the screens that apply to this size, so file order matches upload order.
        let applicable: Vec<usize> = project.screens.iter().enumerate().filter(|(_, s)| s.applies_to(size)).map(|(i, _)| i).collect();
        for (n, &i) in applicable.iter().enumerate() {
            let screen = &project.screens[i];
            if opts.screens.as_ref().is_some_and(|w| !w.contains(&screen.id)) {
                continue;
            }
            // supply takes one feature graphic file per locale: the first screen's.
            if opts.layout == Layout::Fastlane && size.id == "play-feature" && n > 0 {
                continue;
            }
            for locale in &locales {
                let path = match opts.layout {
                    Layout::Folders => PathBuf::from(size.store.dir()).join(size.id).join(locale).join(format!("{:02}-{}.png", n + 1, screen.id)),
                    Layout::Fastlane => fastlane::path(size, &store_locale(size, locale)?, n + 1, &screen.id),
                };
                jobs.push(Job { screen: i, size, locale: locale.clone(), landscape, path });
            }
        }
    }
    // Two images in one file would silently lose one: two locales with one fastlane name, or two sizes
    // that share a supply folder.
    let mut seen: std::collections::HashMap<&Path, &Job> = std::collections::HashMap::new();
    for j in &jobs {
        if let Some(other) = seen.insert(j.path.as_path(), j) {
            return Err(Error::Invalid(format!(
                "{} ({} / {}) and {} ({} / {}) would both be written to {}; pick one size, or give the locales different fastlane names in export.locale_map",
                project.screens[other.screen].id,
                other.size.id,
                other.locale,
                project.screens[j.screen].id,
                j.size.id,
                j.locale,
                j.path.to_string_lossy().replace('\\', "/")
            )));
        }
    }
    Ok(jobs)
}

/// A sensible number of render threads: the available parallelism, at most 8.
pub fn default_workers() -> usize {
    std::thread::available_parallelism().map(|n| n.get().min(8)).unwrap_or(2)
}

/// Renders every job into `out_dir` using `workers` threads. Returns the files written, in job order.
/// `on_done` is called after each file is written (from worker threads).
pub fn run(
    project: &Project,
    base_dir: &Path,
    jobs: &[Job],
    out_dir: &Path,
    workers: usize,
    on_done: &(dyn Fn(&Job, &Path) + Sync),
) -> Result<Vec<PathBuf>> {
    run_report(project, base_dir, jobs, out_dir, workers, on_done).map(|r| r.files)
}

/// What an export wrote and noticed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Report {
    /// The files written, in job order.
    pub files: Vec<PathBuf>,
    /// Problems seen while rendering (see [`crate::layout::Scene::notes`]), one line each:
    /// `SCREEN (LOCALE): NOTE (SIZES)`, in job order without duplicates.
    pub notes: Vec<String>,
}

/// [`run`], also returning the notes made while rendering.
pub fn run_report(
    project: &Project,
    base_dir: &Path,
    jobs: &[Job],
    out_dir: &Path,
    workers: usize,
    on_done: &(dyn Fn(&Job, &Path) + Sync),
) -> Result<Report> {
    let assets = Arc::new(Assets::new(base_dir));
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<Option<Result<Rendered>>>> = Mutex::new((0..jobs.len()).map(|_| None).collect());
    let workers = workers.clamp(1, jobs.len().max(1));
    std::thread::scope(|scope| {
        for _ in 0..workers {
            scope.spawn(|| {
                let mut renderer = match Renderer::new(project, Arc::clone(&assets)) {
                    Ok(r) => r,
                    Err(e) => {
                        // Fail the first unclaimed job with the setup error; others will do the same.
                        let i = next.fetch_add(1, Ordering::SeqCst);
                        if i < jobs.len() {
                            results.lock().expect("results")[i] = Some(Err(e));
                        }
                        return;
                    }
                };
                loop {
                    let i = next.fetch_add(1, Ordering::SeqCst);
                    let Some(job) = jobs.get(i) else { break };
                    let r = render_job(project, &mut renderer, job, out_dir);
                    if let Ok((p, _)) = &r {
                        on_done(job, p);
                    }
                    results.lock().expect("results")[i] = Some(r);
                }
            });
        }
    });
    let mut report = Report::default();
    // (screen, locale, note) -> sizes, in first-seen order.
    let mut grouped: Vec<(NoteKey, Vec<&str>)> = Vec::new();
    for (job, r) in jobs.iter().zip(results.into_inner().expect("results")) {
        match r {
            Some(Ok((p, notes))) => {
                report.files.push(p);
                for n in notes {
                    let key = (job.screen, job.locale.clone(), n);
                    match grouped.iter_mut().find(|(k, _)| *k == key) {
                        Some((_, sizes)) => sizes.push(job.size.id),
                        None => grouped.push((key, vec![job.size.id])),
                    }
                }
            }
            Some(Err(e)) => return Err(e),
            None => return Err(Error::Render("export stopped before every image was rendered".into())),
        }
    }
    for ((screen, locale, note), mut sizes) in grouped {
        sizes.dedup();
        report.notes.push(format!("{} ({locale}): {note} ({})", project.screens[screen].id, sizes.join(", ")));
    }
    Ok(report)
}

/// A written file and the notes made rendering it.
type Rendered = (PathBuf, Vec<String>);

/// Screen index, locale and note text.
type NoteKey = (usize, String, String);

fn render_job(project: &Project, renderer: &mut Renderer<'_>, job: &Job, out_dir: &Path) -> Result<Rendered> {
    let screen = &project.screens[job.screen];
    let context = |e: Error| match e {
        Error::Render(m) => Error::Render(format!("{} / {} / {}: {m}", screen.id, job.size.id, job.locale)),
        Error::Asset(m) => Error::Asset(format!("{} / {} / {}: {m}", screen.id, job.size.id, job.locale)),
        other => other,
    };
    let mut scene = renderer.scene(screen, job.size, &job.locale, job.landscape).map_err(context)?;
    let img = renderer.draw(&mut scene).map_err(context)?;
    let bytes = encode_png(&img)?;
    let mut notes = scene.notes;
    notes.extend(crate::store::check_image(job.size, img.width(), img.height(), false, bytes.len() as u64));
    let path = out_dir.join(&job.path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| Error::io(parent, e))?;
    }
    std::fs::write(&path, bytes).map_err(|e| Error::io(&path, e))?;
    Ok((path, notes))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fastlane::LocaleNames;
    use crate::scaffold::example_project;

    fn paths(jobs: &[Job]) -> Vec<String> {
        jobs.iter().map(|j| j.path.to_string_lossy().replace('\\', "/")).collect()
    }

    #[test]
    fn default_plan_covers_default_sizes_screens_and_locales() {
        let p = example_project("T");
        let jobs = plan(&p, &ExportOptions::default()).unwrap();
        // 4 screens x (iphone 6.9, 6.5, ipad 13, play phone, tablet 7, tablet 10) x 2 locales,
        // plus one feature graphic per locale for the first screen.
        assert_eq!(jobs.len(), 4 * 6 * 2 + 2);
        let names = paths(&jobs);
        assert!(names.contains(&"app-store/ios-iphone-6.9/en/01-today.png".to_string()));
        assert!(names.contains(&"app-store/ios-ipad-13/de/04-profile.png".to_string()));
        assert!(names.contains(&"play-store/play-feature/en/01-today.png".to_string()));
        assert!(!names.iter().any(|n| n.starts_with("play-store/play-feature") && !n.contains("today")));
    }

    #[test]
    fn the_fastlane_layout_uses_deliver_and_supply_folders() {
        let p = example_project("T");
        let opts = ExportOptions { layout: Layout::Fastlane, ..Default::default() };
        let jobs = plan(&p, &opts).unwrap();
        assert_eq!(jobs.len(), 4 * 6 * 2 + 2);
        let names = paths(&jobs);
        for expected in [
            "fastlane/screenshots/en-US/ios-iphone-6.9-01-today.png",
            "fastlane/screenshots/de-DE/ios-ipad-13-04-profile.png",
            "fastlane/metadata/android/en-US/images/phoneScreenshots/01-today.png",
            "fastlane/metadata/android/de-DE/images/sevenInchScreenshots/03-insights.png",
            "fastlane/metadata/android/de-DE/images/tenInchScreenshots/02-activity.png",
            "fastlane/metadata/android/en-US/images/featureGraphic.png",
        ] {
            assert!(names.contains(&expected.to_string()), "{expected} in {names:#?}");
        }
        assert!(names.iter().all(|n| n.starts_with("fastlane/")));
    }

    #[test]
    fn the_fastlane_layout_needs_distinct_files_and_known_locales() {
        let mut p = example_project("T");
        let opts = ExportOptions { layout: Layout::Fastlane, ..Default::default() };
        let e = plan(&p, &ExportOptions { sizes: Some(vec!["play-phone".into(), "play-phone-hd".into()]), ..opts.clone() }).unwrap_err().to_string();
        assert!(e.contains("would both be written to fastlane/metadata/android/en-US/images/phoneScreenshots/"), "{e}");
        p.locales = vec!["en".into(), "en-NZ".into()];
        let e = plan(&p, &opts).unwrap_err().to_string();
        assert!(e.contains("no deliver language folder for locale \"en-NZ\""), "{e}");
        p.export.locale_map.insert("en-NZ".into(), LocaleNames { app_store: Some("en-AU".into()), play: Some("en-AU".into()) });
        let names = paths(&plan(&p, &ExportOptions { sizes: Some(vec!["ios-iphone-6.9".into(), "play-feature".into()]), ..opts.clone() }).unwrap());
        assert!(names.contains(&"fastlane/screenshots/en-AU/ios-iphone-6.9-01-today.png".to_string()), "{names:?}");
        // Two locales that land in one folder would overwrite each other.
        p.export.locale_map.insert("en-NZ".into(), LocaleNames { app_store: Some("en-US".into()), play: Some("en-US".into()) });
        let e = plan(&p, &opts).unwrap_err().to_string();
        assert!(e.contains("would both be written to"), "{e}");
        // The default layout is untouched by names.
        assert!(plan(&p, &ExportOptions::default()).unwrap().iter().all(|j| !j.path.starts_with("fastlane")));
    }

    #[test]
    fn filters_narrow_the_plan() {
        let p = example_project("T");
        let jobs = plan(
            &p,
            &ExportOptions {
                sizes: Some(vec!["play-phone".into()]),
                locales: Some(vec!["de".into()]),
                screens: Some(vec!["insights".into()]),
                landscape: None,
                layout: Layout::Folders,
            },
        )
        .unwrap();
        assert_eq!(paths(&jobs), ["play-store/play-phone/de/03-insights.png"]);
    }

    #[test]
    fn unknown_ids_are_errors() {
        let p = example_project("T");
        for opts in [
            ExportOptions { sizes: Some(vec!["nope".into()]), ..Default::default() },
            ExportOptions { locales: Some(vec!["fr".into()]), ..Default::default() },
            ExportOptions { screens: Some(vec!["nope".into()]), ..Default::default() },
        ] {
            assert!(plan(&p, &opts).is_err());
        }
    }

    #[test]
    fn project_export_sizes_are_used_when_no_flag_is_given() {
        let mut p = example_project("T");
        p.export.sizes = vec!["ios-iphone-6.5".into()];
        let jobs = plan(&p, &ExportOptions::default()).unwrap();
        assert!(jobs.iter().all(|j| j.size.id == "ios-iphone-6.5"));
    }
}
