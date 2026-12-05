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
        long_about = "Renders every screen of a project at every selected store size and locale, and writes opaque RGB PNG files into OUT/STORE/SIZE/LOCALE/NN-SCREEN.png. Without --size the project's export sizes are used, or the default set (iPhone 6.9 and 6.5 inch, iPad 13 inch, Play phone, Play 7 and 10 inch tablets, Play feature graphic). With --layout fastlane the files go where fastlane's deliver and supply read them (OUT/fastlane/screenshots/LOCALE and OUT/fastlane/metadata/android/LOCALE/images). Output is deterministic: the same project and version give identical files."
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
    /// Write the project's text to a CSV, JSON or Apple .strings file for translators.
    #[command(
        name = "export-text",
        long_about = "Writes every headline, subtitle and badge text of the project to a file for translators, keyed SCREEN.FIELD (today.headline, today.badge-1). CSV has a header row (key, then the default locale and every other locale) and one row per string. JSON maps each key to an object of locale to text; with --locale it maps each key straight to that locale's text, the flat shape most translation tools read. An Apple .strings file holds one locale (the default, or --locale) as \"KEY\" = \"text\"; lines. The format follows the file extension, or --format. Without --out the text goes to standard output."
    )]
    ExportText(ExportTextArgs),
    /// Read translated text from a CSV, JSON or Apple .strings file into the project.
    #[command(
        name = "import-text",
        long_about = "Reads a file written by export-text (or edited by a translator) and sets each string it has. Empty cells are skipped, so a partial translation never removes text. Locales the project does not have yet are added. Keys that match no screen are listed and ignored. A flat JSON file (key to text) needs --locale, and so does a .strings file unless it sits in an Xcode LOCALE.lproj folder. .strings files may be UTF-8 or UTF-16. The project file is rewritten unless --dry-run is given."
    )]
    ImportText(ImportTextArgs),
    /// List the recommended fonts for scripts the bundled font does not cover.
    #[command(
        long_about = "Lists the font packs Shotsmith can download for Arabic, Hebrew, Devanagari, Bengali, Tamil, Thai, Japanese, Korean and Chinese text (Noto Sans, SIL Open Font License 1.1): the scripts each covers, its download size and license. With a PROJECT it also shows which packs are installed and which the project's text needs. Nothing is downloaded; see add-font."
    )]
    Fonts(FontsArgs),
    /// Download recommended fonts into a project (opt-in).
    #[command(
        name = "add-font",
        long_about = "Downloads the named font packs (see the fonts command) into PROJECT/assets/fonts, checks each file against the checksum pinned in Shotsmith, saves the font's license next to it, records the source and license in assets/fonts/NOTICE.md and adds the files to the project's fonts, so text in that script renders instead of showing missing glyphs. Nothing is saved unless every download matches. Downloads use curl; with --mirror DIR the files are read from a folder instead (offline machines), named as in assets/fonts."
    )]
    AddFont(AddFontArgs),
    /// Check rendered images against the stores' limits.
    #[command(
        long_about = "Checks a folder written by render (OUT/STORE/SIZE/LOCALE/*.png) against what App Store Connect and Google Play accept: the pixel size for each device, no alpha channel, file size (Play: 8 MB, feature graphic 15 MB) and how many images each device and locale has (App Store 1 to 10, Play phone 2 to 8, Play tablets 4 to 8, one feature graphic). Wrong sizes, alpha and oversize files are errors and make the command fail; a count outside the limits is a warning, which fails it too with --strict."
    )]
    Check(CheckArgs),
    /// Print a shell completion script.
    #[command(
        long_about = "Prints the completion script for SHELL (bash, zsh, fish, elvish or powershell) to standard output, or with --out writes it into DIR under the name that shell expects (shotsmith.bash, _shotsmith, shotsmith.fish). The Linux packages install them already."
    )]
    Completions(CompletionsArgs),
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
    /// Folder layout: folders (OUT/STORE/SIZE/LOCALE, the default) or fastlane (OUT/fastlane/screenshots for deliver, OUT/fastlane/metadata/android for supply).
    #[arg(long, value_name = "LAYOUT", default_value = "folders")]
    pub layout: String,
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

/// Arguments of `export-text`.
#[derive(Args, Debug)]
pub struct ExportTextArgs {
    /// The project file, or a directory containing shotsmith.json.
    pub project: PathBuf,
    /// File to write. Default: standard output.
    #[arg(short, long, value_name = "FILE")]
    pub out: Option<PathBuf>,
    /// csv, json or strings. Default: from the --out extension, else csv.
    #[arg(short, long, value_name = "FORMAT")]
    pub format: Option<String>,
    /// Only this locale: a flat JSON or .strings file, or a CSV with the default locale's text next to it for reference.
    #[arg(short, long, value_name = "LOCALE")]
    pub locale: Option<String>,
    /// Only strings that still need a translation (in --locale, or in any locale).
    #[arg(long)]
    pub missing: bool,
}

/// Arguments of `import-text`.
#[derive(Args, Debug)]
pub struct ImportTextArgs {
    /// The project file, or a directory containing shotsmith.json.
    pub project: PathBuf,
    /// The CSV, JSON or .strings file to read.
    pub file: PathBuf,
    /// csv, json or strings. Default: from the file extension.
    #[arg(short, long, value_name = "FORMAT")]
    pub format: Option<String>,
    /// The locale of a flat JSON or .strings file. Default for .strings: from a LOCALE.lproj folder.
    #[arg(short, long, value_name = "LOCALE")]
    pub locale: Option<String>,
    /// Report what would change without writing the project file.
    #[arg(long)]
    pub dry_run: bool,
}

/// Arguments of `completions`.
#[derive(Args, Debug)]
pub struct CompletionsArgs {
    /// The shell.
    #[arg(value_enum)]
    pub shell: clap_complete::Shell,
    /// Write the script into this directory instead of standard output.
    #[arg(long, value_name = "DIR")]
    pub out: Option<PathBuf>,
}

/// Arguments of `fonts`.
#[derive(Args, Debug)]
pub struct FontsArgs {
    /// A project file or directory, to show what it has and needs.
    pub project: Option<PathBuf>,
}

/// Arguments of `add-font`.
#[derive(Args, Debug)]
pub struct AddFontArgs {
    /// The project file, or a directory containing shotsmith.json.
    pub project: PathBuf,
    /// Pack ids (see `shotsmith fonts`), for example arabic or jp.
    #[arg(required = true, value_name = "PACK")]
    pub packs: Vec<String>,
    /// Read the files from this folder instead of downloading them.
    #[arg(long, value_name = "DIR")]
    pub mirror: Option<PathBuf>,
}

/// Arguments of `check`.
#[derive(Args, Debug)]
pub struct CheckArgs {
    /// The folder `render` wrote (it holds app-store and play-store folders).
    #[arg(default_value = "out")]
    pub dir: PathBuf,
    /// Treat warnings as errors.
    #[arg(long)]
    pub strict: bool,
}

/// Arguments of `man`.
#[derive(Args, Debug)]
pub struct ManArgs {
    /// Directory to write the man pages into.
    #[arg(long, default_value = "man", value_name = "DIR")]
    pub out: PathBuf,
}
