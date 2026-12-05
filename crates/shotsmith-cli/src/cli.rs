//! Command-line definition. Thin: parsing only. Everything that does work lives in `shotsmith-core`.

use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

/// Make App Store and Google Play screenshots from raw app screenshots.
#[derive(Parser, Debug)]
#[command(
    name = "shotsmith",
    version,
    about = "Make App Store and Google Play screenshots from raw app screenshots",
    long_about = "Shotsmith turns raw app screenshots into finished store listing images: padding, background, \
rounded corners, shadow and headline text, rendered at every App Store and Google Play size in one run. \
A project is a shotsmith.json file plus an assets folder, so it lives in git and renders the same on every machine."
)]
pub struct Cli {
    /// What to do.
    #[command(subcommand)]
    pub command: Command,
}

/// The subcommands.
#[derive(Subcommand, Debug)]
pub enum Command {
    /// Render every screen at every store size into PNG files.
    #[command(
        long_about = "Renders every screen of a project at every selected store size and locale, and writes opaque RGB PNG files into OUT/STORE/SIZE/LOCALE/NN-SCREEN.png. Without --size the project's export sizes are used, or the default set (iPhone 6.9 and 6.5 inch, iPad 13 inch, Play phone, Play 7 and 10 inch tablets, Play feature graphic). Output is deterministic: the same project and version give identical files."
    )]
    Render(RenderArgs),
    /// Create a new project with sample screenshots.
    #[command(
        long_about = "Creates DIR/shotsmith.json and DIR/assets. By default the project is a working example: four screens of a fictional app (sample screenshots drawn by Shotsmith), English and German text, and a feature graphic. With --empty it has no screens. An existing project file is never overwritten."
    )]
    New(NewArgs),
    /// Check a project file and its assets.
    #[command(
        long_about = "Checks the schema, screen ids, locales, value ranges, asset paths and that every asset file exists, that each screen has a screenshot for every size it renders at, and that no translation is missing. Errors make the command fail; warnings do too with --strict."
    )]
    Validate(ValidateArgs),
    /// List the store sizes and where each one was checked.
    #[command(
        long_about = "Lists every size Shotsmith can export with its store, pixel size, device class and whether it is in the default set, followed by the official pages the sizes were checked against and the date."
    )]
    Sizes(SizesArgs),
    /// Write the man pages (maintainers).
    #[command(hide = true)]
    Man(ManArgs),
}

/// Arguments of `render`.
#[derive(Args, Debug)]
pub struct RenderArgs {
    /// The project file, or a directory containing shotsmith.json.
    pub project: PathBuf,
    /// Directory to write the images into (store/size/locale folders are created inside it).
    #[arg(short, long, env = "SHOTSMITH_OUT", default_value = "out", value_name = "DIR")]
    pub out: PathBuf,
    /// Only these size ids (repeat or comma-separate). Default: the project's sizes, or the default set. See `shotsmith sizes`.
    #[arg(short, long, value_delimiter = ',', value_name = "ID")]
    pub size: Vec<String>,
    /// Only these locales (repeat or comma-separate). Default: every locale in the project.
    #[arg(short, long, value_delimiter = ',', value_name = "LOCALE")]
    pub locale: Vec<String>,
    /// Only these screen ids (repeat or comma-separate). Default: every screen.
    #[arg(long, value_delimiter = ',', value_name = "ID")]
    pub screen: Vec<String>,
    /// Render portrait sizes in landscape (the Play feature graphic and Mac sizes are always landscape).
    #[arg(long)]
    pub landscape: bool,
    /// Number of images to render at once. Default: the number of CPU cores, at most 8.
    #[arg(short, long, env = "SHOTSMITH_JOBS", value_name = "N")]
    pub jobs: Option<usize>,
    /// List the files that would be written without rendering anything.
    #[arg(long)]
    pub dry_run: bool,
    /// Do not print one line per image.
    #[arg(short, long)]
    pub quiet: bool,
}

/// Arguments of `new`.
#[derive(Args, Debug)]
pub struct NewArgs {
    /// Directory to create the project in (created if missing).
    pub dir: PathBuf,
    /// Project name. Default: the directory name.
    #[arg(long)]
    pub name: Option<String>,
    /// Create an empty project: no screens and no sample screenshots.
    #[arg(long)]
    pub empty: bool,
}

/// Arguments of `validate`.
#[derive(Args, Debug)]
pub struct ValidateArgs {
    /// The project file, or a directory containing shotsmith.json.
    pub project: PathBuf,
    /// Treat warnings as errors.
    #[arg(long)]
    pub strict: bool,
}

/// Arguments of `sizes`.
#[derive(Args, Debug)]
pub struct SizesArgs {
    /// Only sizes for one store: app-store or play-store.
    #[arg(long, value_name = "STORE")]
    pub store: Option<String>,
    /// Print JSON instead of a table.
    #[arg(long)]
    pub json: bool,
}

/// Arguments of `man`.
#[derive(Args, Debug)]
pub struct ManArgs {
    /// Directory to write the man pages into.
    #[arg(long, default_value = "man", value_name = "DIR")]
    pub out: PathBuf,
}
