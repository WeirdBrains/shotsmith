//! The editor's command line and its man page.

use std::path::{Path, PathBuf};

use clap::{CommandFactory, Parser};

/// Command line of `shotsmith-editor`.
#[derive(Parser, Debug)]
#[command(
    name = "shotsmith-editor",
    version,
    about = "Compose App Store and Google Play screenshots with a live preview",
    long_about = "The Shotsmith editor opens a Shotsmith project (shotsmith.json) and shows each screen as it will be exported: the preview is drawn by the same renderer as `shotsmith render`. Drag the screenshot and text on the canvas, resize and tilt them with the handles, edit every property in the inspector, reorder screens in the strip at the bottom, drop screenshots onto the window to add screens, and export with the same planner as the command line. Changes can be undone, and unsaved work is autosaved next to the project file for recovery after a crash."
)]
pub struct Args {
    /// Project file or directory to open.
    #[arg(value_name = "PROJECT")]
    pub project: Option<PathBuf>,

    /// Write the man page into DIR and exit.
    #[arg(long, hide = true, value_name = "DIR")]
    pub man_out: Option<PathBuf>,
}

/// Writes `shotsmith-editor.1` into `dir`.
pub fn write(dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let cmd = Args::command();
    let man = clap_mangen::Man::new(cmd.clone()).date("").source(format!("shotsmith {}", env!("CARGO_PKG_VERSION")));
    let mut out = Vec::new();
    man.render_title(&mut out)?;
    man.render_name_section(&mut out)?;
    man.render_synopsis_section(&mut out)?;
    man.render_description_section(&mut out)?;
    man.render_options_section(&mut out)?;
    out.extend_from_slice(EXTRA.as_bytes());
    man.render_version_section(&mut out)?;
    man.render_authors_section(&mut out)?;
    std::fs::write(dir.join("shotsmith-editor.1"), out)
}

const EXTRA: &str = r#".SH "KEYBOARD SHORTCUTS"
Ctrl (Cmd on macOS) with: N new project, O open, S save, Shift+S save as, E export, Z undo,
Shift+Z or Y redo, 0 fit the canvas to the window. Ctrl or Cmd with the mouse wheel zooms the canvas;
the wheel or a middle or right drag pans it. Delete or Backspace removes the picked row, as its Remove
button does: click a row (a screen in the thumbnail strip, a gradient stop, a screenshot, a group
screenshot, a badge, a locale or a font), then press the key. Not while typing in a text field.
.SH FILES
.TP
\fIPROJECT/.shotsmith.json.autosave\fR
Unsaved changes, written every 30 seconds and when the editor exits without saving. The editor offers
to restore them when the project is opened again and removes the file on save.
.TP
Recent projects are kept in the editor's settings in the user's configuration directory.
.SH ENVIRONMENT
.TP
\fBXDG_CURRENT_DESKTOP\fR, \fBXDG_SESSION_DESKTOP\fR, \fBDESKTOP_SESSION\fR, \fBSWAYSOCK\fR, \fBI3SOCK\fR, \fBHYPRLAND_INSTANCE_SIGNATURE\fR, \fBNIRI_SOCKET\fR
Read on Linux and the BSDs to detect a tiling window manager, under which the window shows only a
close button and is not resized from its edges.
.SH "EXIT STATUS"
0 on a normal exit; 1 if the window could not be created or the man page could not be written.
.SH EXAMPLES
.TP
shotsmith\-editor examples/trailmix
Open the example project.
.TP
shotsmith\-editor
Start with the welcome screen to create or open a project.
.SH "SEE ALSO"
\fBshotsmith\fR(1)
"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_committed_man_page_is_current() {
        let dir = tempfile::tempdir().unwrap();
        write(dir.path()).unwrap();
        let fresh = std::fs::read_to_string(dir.path().join("shotsmith-editor.1")).unwrap();
        let committed = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../man/shotsmith-editor.1")).unwrap_or_default();
        assert!(fresh == committed, "man/shotsmith-editor.1 is stale; run `cargo run -p shotsmith-editor -- --man-out man`");
    }
}
