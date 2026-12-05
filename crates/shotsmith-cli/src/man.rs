//! Man pages, generated from the clap definitions (clap_mangen) plus hand-written sections.
//! Regenerate with `shotsmith man --out man`; a test fails when the committed pages are stale.

use clap::CommandFactory;

use crate::cli::Cli;

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('-', "\\-")
}

fn environment(cmd: &clap::Command) -> Vec<(String, String, String)> {
    let mut v: Vec<(String, String, String)> = cmd
        .get_arguments()
        .filter_map(|a| {
            a.get_env().map(|e| {
                (
                    e.to_string_lossy().into_owned(),
                    a.get_long().map(|l| format!("--{l}")).unwrap_or_default(),
                    a.get_help().map(|h| h.to_string()).unwrap_or_default(),
                )
            })
        })
        .collect();
    v.sort();
    v
}

fn examples(name: &str) -> &'static str {
    match name {
        "shotsmith" => "shotsmith new my\\-listing\nshotsmith render my\\-listing \\-\\-out out\nshotsmith sizes",
        "render" => {
            "shotsmith render my\\-listing\nshotsmith render my\\-listing/shotsmith.json \\-\\-size play\\-feature,ios\\-iphone\\-6.9 \\-\\-locale de\nshotsmith render my\\-listing \\-\\-dry\\-run\nshotsmith render my\\-listing \\-\\-layout fastlane \\-\\-out ~/src/myapp"
        }
        "new" => "shotsmith new my\\-listing\nshotsmith new blank \\-\\-empty \\-\\-name \"My App\"",
        "validate" => "shotsmith validate my\\-listing \\-\\-strict",
        "export-text" => {
            "shotsmith export\\-text my\\-listing \\-\\-out text.csv\nshotsmith export\\-text my\\-listing \\-\\-locale fr \\-\\-missing \\-\\-out fr.json"
        }
        "import-text" => {
            "shotsmith import\\-text my\\-listing text.csv\nshotsmith import\\-text my\\-listing fr.json \\-\\-locale fr \\-\\-dry\\-run\nshotsmith import\\-text my\\-listing ios/fr.lproj/Localizable.strings"
        }
        "fonts" => "shotsmith fonts\nshotsmith fonts my\\-listing",
        "completions" => {
            "shotsmith completions bash > ~/.local/share/bash\\-completion/completions/shotsmith\nshotsmith completions zsh \\-\\-out ~/.zfunc"
        }
        "add-font" => "shotsmith add\\-font my\\-listing arabic\nshotsmith add\\-font my\\-listing jp \\-\\-mirror ~/fonts",
        "check" => "shotsmith check out\nshotsmith check out \\-\\-strict",
        "sizes" => "shotsmith sizes \\-\\-store play\\-store\nshotsmith sizes \\-\\-json",
        _ => "",
    }
}

fn exit_status(name: &str) -> &'static str {
    match name {
        "validate" => "0 if the project has no errors (and no warnings with \\fB\\-\\-strict\\fR), 1 if it has, 2 on a usage error.",
        "check" => "0 if the images meet the limits (and no warnings with \\fB\\-\\-strict\\fR), 1 if not, 2 on a usage error.",
        _ => "0 on success, 1 if the command failed (the reason is printed to standard error), 2 on a usage error.",
    }
}

fn render_page(cmd: &clap::Command, display: &str, prefix: &str) -> String {
    let man = clap_mangen::Man::new(cmd.clone().name(display.to_string()).version(env!("CARGO_PKG_VERSION")));
    let mut buf: Vec<u8> = Vec::new();
    man.render_title(&mut buf).expect("title");
    man.render_name_section(&mut buf).expect("name");
    man.render_synopsis_section(&mut buf).expect("synopsis");
    man.render_description_section(&mut buf).expect("description");
    if cmd.get_arguments().any(|a| !a.is_hide_set() && a.get_id() != "help" && a.get_id() != "version") || cmd.get_positionals().next().is_some() {
        man.render_options_section(&mut buf).expect("options");
    }
    if cmd.get_subcommands().any(|s| !s.is_hide_set()) {
        man.render_subcommands_section(&mut buf).expect("subcommands");
    }
    let mut out = String::from_utf8(buf).expect("utf8");
    let env = environment(cmd);
    if !env.is_empty() {
        out.push_str(".SH ENVIRONMENT\n");
        for (var, flag, help) in env {
            out.push_str(&format!(".TP\n\\fB{}\\fR\nDefault for \\fB{}\\fR. {}\n", esc(&var), esc(&flag), esc(&help)));
        }
    }
    out.push_str(".SH EXIT STATUS\n");
    out.push_str(exit_status(prefix));
    out.push('\n');
    if prefix == "shotsmith" || prefix == "render" || prefix == "new" {
        out.push_str(".SH FILES\n.TP\n\\fBshotsmith.json\\fR\nThe project file (schema 1). Asset paths in it are relative to its directory.\n.TP\n\\fBassets/\\fR\nScreenshots, background images and fonts of the project.\n.TP\n\\fBSTORE/SIZE/LOCALE/NN\\-SCREEN.png\\fR\nRendered images, for example app\\-store/ios\\-iphone\\-6.9/en/01\\-today.png.\n");
    }
    let ex = examples(prefix);
    if !ex.is_empty() {
        out.push_str(".SH EXAMPLES\n.nf\n");
        out.push_str(ex);
        out.push_str("\n.fi\n");
    }
    out.push_str(".SH SEE ALSO\nhttps://github.com/WeirdBrains/shotsmith\n");
    out
}

/// Every man page as `(file name, contents)`.
pub fn pages() -> Vec<(String, String)> {
    let root = Cli::command();
    let mut v = vec![("shotsmith.1".to_string(), render_page(&root, "shotsmith", "shotsmith"))];
    for sub in root.get_subcommands().filter(|s| !s.is_hide_set()) {
        let name = format!("shotsmith-{}", sub.get_name());
        v.push((format!("{name}.1"), render_page(sub, &name, sub.get_name())));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_commands(cmd: &clap::Command, out: &mut Vec<clap::Command>) {
        out.push(cmd.clone());
        for s in cmd.get_subcommands() {
            all_commands(s, out);
        }
    }

    #[test]
    fn committed_man_pages_are_current() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../man");
        for (name, text) in pages() {
            let on_disk = std::fs::read_to_string(dir.join(&name)).unwrap_or_else(|_| panic!("man/{name} is missing; run `shotsmith man --out man`"));
            assert_eq!(on_disk, text, "man/{name} is stale; run `shotsmith man --out man`");
        }
    }

    #[test]
    fn man_pages_mention_every_flag_and_env_var() {
        let pages = pages();
        let mut cmds = Vec::new();
        all_commands(&Cli::command(), &mut cmds);
        for cmd in cmds.iter().filter(|c| !c.is_hide_set() && c.get_name() != "shotsmith") {
            let page = &pages
                .iter()
                .find(|(n, _)| n == &format!("shotsmith-{}.1", cmd.get_name()))
                .unwrap_or_else(|| panic!("no page for {}", cmd.get_name()))
                .1;
            for a in cmd.get_arguments().filter(|a| a.get_id() != "help" && a.get_id() != "version") {
                if let Some(long) = a.get_long() {
                    assert!(page.contains(&esc(&format!("--{long}"))), "{} page misses --{long}", cmd.get_name());
                }
                if let Some(env) = a.get_env() {
                    assert!(page.contains(env.to_string_lossy().as_ref()), "{} page misses {env:?}", cmd.get_name());
                }
            }
        }
    }
}
