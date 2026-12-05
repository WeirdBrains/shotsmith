//! Export: plans which images to render and writes them as PNGs in store/device/locale folders.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use crate::assets::Assets;
use crate::error::{Error, Result};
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
    /// Output path relative to the output directory: `store/size/locale/NN-screen.png`.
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
    let mut jobs = Vec::new();
    for size in specs {
        // Numbering counts the screens that apply to this size, so file order matches upload order.
        let applicable: Vec<usize> = project.screens.iter().enumerate().filter(|(_, s)| s.applies_to(size)).map(|(i, _)| i).collect();
        for (n, &i) in applicable.iter().enumerate() {
            let screen = &project.screens[i];
            if opts.screens.as_ref().is_some_and(|w| !w.contains(&screen.id)) {
                continue;
            }
            for locale in &locales {
                let path = PathBuf::from(size.store.dir()).join(size.id).join(locale).join(format!("{:02}-{}.png", n + 1, screen.id));
                jobs.push(Job { screen: i, size, locale: locale.clone(), landscape, path });
            }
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
    let assets = Arc::new(Assets::new(base_dir));
    let next = AtomicUsize::new(0);
    let results: Mutex<Vec<Option<Result<PathBuf>>>> = Mutex::new((0..jobs.len()).map(|_| None).collect());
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
                    if let Ok(p) = &r {
                        on_done(job, p);
                    }
                    results.lock().expect("results")[i] = Some(r);
                }
            });
        }
    });
    let mut written = Vec::new();
    for r in results.into_inner().expect("results") {
        match r {
            Some(Ok(p)) => written.push(p),
            Some(Err(e)) => return Err(e),
            None => return Err(Error::Render("export stopped before every image was rendered".into())),
        }
    }
    Ok(written)
}

fn render_job(project: &Project, renderer: &mut Renderer<'_>, job: &Job, out_dir: &Path) -> Result<PathBuf> {
    let screen = &project.screens[job.screen];
    let img = renderer.render(screen, job.size, &job.locale, job.landscape).map_err(|e| match e {
        Error::Render(m) => Error::Render(format!("{} / {} / {}: {m}", screen.id, job.size.id, job.locale)),
        Error::Asset(m) => Error::Asset(format!("{} / {} / {}: {m}", screen.id, job.size.id, job.locale)),
        other => other,
    })?;
    let bytes = encode_png(&img)?;
    let path = out_dir.join(&job.path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| Error::io(parent, e))?;
    }
    std::fs::write(&path, bytes).map_err(|e| Error::io(&path, e))?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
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
    fn filters_narrow_the_plan() {
        let p = example_project("T");
        let jobs = plan(
            &p,
            &ExportOptions {
                sizes: Some(vec!["play-phone".into()]),
                locales: Some(vec!["de".into()]),
                screens: Some(vec!["insights".into()]),
                landscape: None,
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
