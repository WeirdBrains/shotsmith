//! The `shotsmith` command line. Thin front end over `shotsmith-core`.

mod cli;
mod man;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::Parser;
use shotsmith_core::export::{self, ExportOptions};
use shotsmith_core::project::{PROJECT_FILE, Project, Severity};
use shotsmith_core::sizes::{self, SizeSpec, Store};
use shotsmith_core::{Error, scaffold};

use cli::{Cli, Command, ManArgs, NewArgs, RenderArgs, SizesArgs, ValidateArgs};

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        Command::Render(a) => render(a),
        Command::New(a) => new(a),
        Command::Validate(a) => validate(a),
        Command::Sizes(a) => list_sizes(a),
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
    let workers = a.jobs.unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get().min(8)).unwrap_or(2)).max(1);
    let quiet = a.quiet;
    let progress = move |_: &export::Job, p: &Path| {
        if !quiet {
            println!("{}", p.display());
        }
    };
    let written = export::run(&project, &base, &jobs, &a.out, workers, &progress)?;
    eprintln!("shotsmith: wrote {} images to {}", written.len(), a.out.display());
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

fn write_man(a: ManArgs) -> Result<ExitCode, Error> {
    std::fs::create_dir_all(&a.out).map_err(|e| Error::Invalid(format!("{}: {e}", a.out.display())))?;
    for (name, text) in man::pages() {
        let path = a.out.join(&name);
        std::fs::write(&path, text).map_err(|e| Error::Invalid(format!("{}: {e}", path.display())))?;
    }
    Ok(ExitCode::SUCCESS)
}
