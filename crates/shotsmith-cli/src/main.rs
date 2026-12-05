//! The `shotsmith` command line. Thin front end over `shotsmith-core`.

mod cli;
mod man;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;
use shotsmith_core::export::{self, ExportOptions};
use shotsmith_core::fastlane::Layout;
use shotsmith_core::fonts;
use shotsmith_core::project::{PROJECT_FILE, Project, Severity};
use shotsmith_core::sizes::{self, SizeSpec, Store};
use shotsmith_core::strings::{self, ExportFilter, Format};
use shotsmith_core::{Error, scaffold};

use cli::{
    AddFontArgs, CheckArgs, Cli, Command, CompletionsArgs, ExportTextArgs, FontsArgs, ImportTextArgs, ManArgs, NewArgs, RenderArgs, SizesArgs,
    ValidateArgs,
};

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Render(a) => render(a),
        Command::New(a) => new(a),
        Command::Validate(a) => validate(a),
        Command::Sizes(a) => list_sizes(a),
        Command::ExportText(a) => export_text(a),
        Command::ImportText(a) => import_text(a),
        Command::Check(a) => check(a),
        Command::Fonts(a) => fonts(a),
        Command::AddFont(a) => add_font(a),
        Command::Completions(a) => completions(a),
        Command::Man(a) => write_man(a),
    };
    match result {
        Ok(code) => code,
        Err(e) => {
            eprintln!("shotsmith: error: {e}");
            ExitCode::from(1)
        }
    }
}

fn project_file(path: &Path) -> PathBuf {
    if path.is_dir() { path.join(PROJECT_FILE) } else { path.to_path_buf() }
}

fn render(a: RenderArgs) -> Result<ExitCode, Error> {
    let (project, base) = Project::load(&project_file(&a.project))?;
    let issues = project.validate(Some(&base));
    for i in &issues {
        eprintln!("shotsmith: {i}");
    }
    if Project::has_errors(&issues) {
        return Err(Error::Invalid("the project has errors; fix them or run `shotsmith validate` for details".into()));
    }
    let opts = ExportOptions {
        sizes: (!a.size.is_empty()).then(|| a.size.clone()),
        locales: (!a.locale.is_empty()).then(|| a.locale.clone()),
        screens: (!a.screen.is_empty()).then(|| a.screen.clone()),
        landscape: a.landscape.then_some(true),
        layout: Layout::parse(&a.layout).ok_or_else(|| Error::Invalid(format!("unknown layout {:?}; use folders or fastlane", a.layout)))?,
    };
    let jobs = export::plan(&project, &opts)?;
    if jobs.is_empty() {
        return Err(Error::Invalid("nothing to render: no screen applies to the selected sizes".into()));
    }
    if a.dry_run {
        for j in &jobs {
            println!("{}", a.out.join(&j.path).display());
        }
        eprintln!("shotsmith: {} images would be written to {}", jobs.len(), a.out.display());
        return Ok(ExitCode::SUCCESS);
    }
    let workers = a.jobs.unwrap_or_else(export::default_workers).max(1);
    let quiet = a.quiet;
    let progress = move |_: &export::Job, p: &Path| {
        if !quiet {
            println!("{}", p.display());
        }
    };
    let report = export::run_report(&project, &base, &jobs, &a.out, workers, &progress)?;
    for n in &report.notes {
        eprintln!("shotsmith: warning: {n}");
    }
    eprintln!("shotsmith: wrote {} images to {}", report.files.len(), a.out.display());
    Ok(ExitCode::SUCCESS)
}

fn new(a: NewArgs) -> Result<ExitCode, Error> {
    let name = a.name.clone().unwrap_or_else(|| {
        a.dir
            .canonicalize()
            .ok()
            .as_deref()
            .unwrap_or(&a.dir)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "My App".into())
    });
    scaffold::create_project(&a.dir, &name, !a.empty)?;
    println!("Created {}", a.dir.join(PROJECT_FILE).display());
    println!("Next: shotsmith render {} --out out", a.dir.display());
    Ok(ExitCode::SUCCESS)
}

fn validate(a: ValidateArgs) -> Result<ExitCode, Error> {
    let (project, base) = Project::load(&project_file(&a.project))?;
    let issues = project.validate(Some(&base));
    for i in &issues {
        println!("{i}");
    }
    let errors = issues.iter().filter(|i| i.severity == Severity::Error).count();
    let warnings = issues.len() - errors;
    if errors > 0 || (a.strict && warnings > 0) {
        println!("{errors} errors, {warnings} warnings");
        return Ok(ExitCode::from(1));
    }
    println!("ok: {} screens, {} locales ({warnings} warnings)", project.screens.len(), project.export_locales().len());
    Ok(ExitCode::SUCCESS)
}

fn fonts(a: FontsArgs) -> Result<ExitCode, Error> {
    let project = a.project.as_ref().map(|p| Project::load(&project_file(p))).transpose()?;
    let needed = project.as_ref().map(|(p, _)| fonts::scripts_needed(p)).unwrap_or_default();
    println!("{:<11} {:<22} {:<30} {:<9} INSTALLED", "ID", "FAMILY", "SCRIPTS", "DOWNLOAD");
    for p in fonts::PACKS {
        let names: Vec<&str> = p.scripts.iter().map(|s| s.name()).collect();
        let have = match &project {
            Some((_, base)) if p.installed(base) => "yes",
            Some(_) if p.scripts.iter().any(|s| needed.contains(s)) => "needed",
            _ => "",
        };
        println!("{:<11} {:<22} {:<30} {:<9} {have}", p.id, p.family, names.join(", "), format!("{:.1} MB", p.download_bytes() as f64 / 1e6));
    }
    let sources: std::collections::BTreeSet<&str> = fonts::PACKS.iter().map(|p| p.source).collect();
    println!("License: SIL Open Font License 1.1. Sources: {}", sources.into_iter().collect::<Vec<_>>().join(", "));
    println!("Add one with: shotsmith add-font PROJECT ID");
    Ok(ExitCode::SUCCESS)
}

fn add_font(a: AddFontArgs) -> Result<ExitCode, Error> {
    let file = project_file(&a.project);
    let (mut project, base) = Project::load(&file)?;
    let packs: Vec<&fonts::Pack> = a
        .packs
        .iter()
        .map(|id| fonts::find(id).ok_or_else(|| Error::Invalid(format!("no font pack {id:?}; run `shotsmith fonts` to list them"))))
        .collect::<Result<_, _>>()?;
    let curl = fonts::Curl;
    let mirror = a.mirror.clone().map(fonts::Mirror);
    let fetcher: &dyn fonts::Fetcher = match &mirror {
        Some(m) => m,
        None => &curl,
    };
    for p in packs {
        if !p.installed(&base) {
            eprintln!("shotsmith: downloading {} ({:.1} MB, {}) ...", p.label, p.download_bytes() as f64 / 1e6, p.license.name);
        }
        let done = fonts::install(&base, &mut project, p, fetcher)?;
        let verb = if done.already { "already installed" } else { "installed" };
        println!("{}: {verb}: {}", p.label, done.fonts.join(", "));
    }
    project.save(&file)?;
    println!("licenses and sources are recorded in {}/{}", fonts::FONT_DIR, fonts::NOTICE);
    Ok(ExitCode::SUCCESS)
}

fn check(a: CheckArgs) -> Result<ExitCode, Error> {
    let issues = shotsmith_core::store::check_output(&a.dir)?;
    for i in &issues {
        println!("{i}");
    }
    let errors = issues.iter().filter(|i| i.severity == Severity::Error).count();
    let warnings = issues.len() - errors;
    if errors > 0 || (a.strict && warnings > 0) {
        println!("{errors} errors, {warnings} warnings");
        return Ok(ExitCode::from(1));
    }
    println!("ok: the images in {} meet the store limits ({warnings} warnings)", a.dir.display());
    Ok(ExitCode::SUCCESS)
}

fn list_sizes(a: SizesArgs) -> Result<ExitCode, Error> {
    let store = match a.store.as_deref() {
        None => None,
        Some(s) => Some(Store::parse(s).ok_or_else(|| Error::Invalid(format!("unknown store {s:?}; use app-store or play-store")))?),
    };
    let list: Vec<&SizeSpec> = sizes::CATALOG.iter().filter(|s| store.is_none_or(|st| s.store == st)).collect();
    if a.json {
        let v = serde_json::json!({ "verified": sizes::VERIFIED, "sizes": list });
        println!("{}", serde_json::to_string_pretty(&v).expect("json"));
        return Ok(ExitCode::SUCCESS);
    }
    println!("{:<16} {:<11} {:<10} {:<6} {:<8} DEVICE", "ID", "STORE", "PIXELS", "CLASS", "DEFAULT");
    for s in &list {
        let note = if s.landscape_only { " (landscape)" } else { "" };
        println!(
            "{:<16} {:<11} {:<10} {:<6} {:<8} {}{}",
            s.id,
            s.store.dir(),
            format!("{}x{}", s.width, s.height),
            s.class.name(),
            if s.default { "yes" } else { "" },
            s.label,
            note
        );
    }
    println!();
    println!("Checked {} against:", sizes::VERIFIED);
    println!("  {}", sizes::APPLE_SOURCE);
    println!("  {}", sizes::GOOGLE_SOURCE);
    Ok(ExitCode::SUCCESS)
}

fn text_format(flag: Option<&str>, file: Option<&Path>) -> Result<Option<Format>, Error> {
    match flag {
        Some(f) => Format::parse(f).map(Some).ok_or_else(|| Error::Invalid(format!("unknown format {f:?}; use csv, json or strings"))),
        None => Ok(file.and_then(Format::from_path)),
    }
}

fn export_text(a: ExportTextArgs) -> Result<ExitCode, Error> {
    let (project, _) = Project::load(&project_file(&a.project))?;
    let format = text_format(a.format.as_deref(), a.out.as_deref())?.unwrap_or(Format::Csv);
    let text = strings::export(&project, format, &ExportFilter { locale: a.locale.clone(), missing: a.missing })?;
    match &a.out {
        Some(path) => {
            std::fs::write(path, text).map_err(|e| Error::Invalid(format!("{}: {e}", path.display())))?;
            eprintln!("shotsmith: wrote {}", path.display());
        }
        None => print!("{text}"),
    }
    Ok(ExitCode::SUCCESS)
}

fn import_text(a: ImportTextArgs) -> Result<ExitCode, Error> {
    let file = project_file(&a.project);
    let (mut project, _) = Project::load(&file)?;
    let format = text_format(a.format.as_deref(), Some(&a.file))?
        .ok_or_else(|| Error::Invalid(format!("{}: say --format csv, json or strings", a.file.display())))?;
    let bytes = std::fs::read(&a.file).map_err(|e| Error::Invalid(format!("{}: {e}", a.file.display())))?;
    let data = strings::decode(&bytes).map_err(|e| Error::Invalid(format!("{}: {e}", a.file.display())))?;
    // A .strings file in an Xcode folder (fr.lproj) names its locale.
    let locale = a.locale.clone().or_else(|| if format == Format::Strings { strings::locale_from_path(&a.file) } else { None });
    let report = strings::import(&mut project, &data, format, locale.as_deref())?;
    for k in &report.unknown_keys {
        eprintln!("shotsmith: warning: {k}: no such string in the project; ignored");
    }
    for l in &report.added_locales {
        println!("added locale {l}");
    }
    let verb = if a.dry_run { "would change" } else { "changed" };
    println!("{verb} {} strings", report.changed);
    if !a.dry_run && (report.changed > 0 || !report.added_locales.is_empty()) {
        project.save(&file)?;
    }
    for (loc, keys) in strings::missing(&project) {
        eprintln!("shotsmith: {loc}: {} strings still untranslated", keys.len());
    }
    Ok(ExitCode::SUCCESS)
}

fn completions(a: CompletionsArgs) -> Result<ExitCode, Error> {
    use clap::CommandFactory;
    let mut cmd = Cli::command();
    match &a.out {
        Some(dir) => {
            std::fs::create_dir_all(dir).map_err(|e| Error::Invalid(format!("{}: {e}", dir.display())))?;
            let path =
                clap_complete::generate_to(a.shell, &mut cmd, "shotsmith", dir).map_err(|e| Error::Invalid(format!("{}: {e}", dir.display())))?;
            eprintln!("shotsmith: wrote {}", path.display());
        }
        None => clap_complete::generate(a.shell, &mut cmd, "shotsmith", &mut std::io::stdout()),
    }
    Ok(ExitCode::SUCCESS)
}

fn write_man(a: ManArgs) -> Result<ExitCode, Error> {
    std::fs::create_dir_all(&a.out).map_err(|e| Error::Invalid(format!("{}: {e}", a.out.display())))?;
    for (name, text) in man::pages() {
        let path = a.out.join(&name);
        std::fs::write(&path, text).map_err(|e| Error::Invalid(format!("{}: {e}", path.display())))?;
    }
    Ok(ExitCode::SUCCESS)
}
