//! `shotsmith-editor`: the Shotsmith desktop editor.

use std::process::ExitCode;

use clap::Parser;
use shotsmith_editor::chrome::Chrome;
use shotsmith_editor::dialogs::NativeDialogs;
use shotsmith_editor::man::{self, Args};
use shotsmith_editor::{Editor, Options};

fn main() -> ExitCode {
    let args = Args::parse();
    if let Some(dir) = &args.man_out {
        return match man::write(dir) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("shotsmith-editor: {}: {e}", dir.display());
                ExitCode::from(1)
            }
        };
    }
    let viewport = egui::ViewportBuilder::default()
        .with_title("Shotsmith")
        .with_app_id("shotsmith-editor")
        .with_inner_size([1440.0, 900.0])
        .with_min_inner_size([960.0, 600.0])
        .with_decorations(false)
        .with_drag_and_drop(true);
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    let project = args.project.clone();
    let result = eframe::run_native(
        "shotsmith-editor",
        options,
        Box::new(move |cc| {
            let recent: Vec<String> = cc.storage.and_then(|s| eframe::get_value(s, "recent")).unwrap_or_default();
            let mut editor = Editor::new(
                &cc.egui_ctx,
                Options {
                    inline_render: false,
                    dialogs: Box::new(NativeDialogs),
                    chrome: Chrome::detect(),
                    recent: recent.into_iter().map(Into::into).collect(),
                },
            );
            if let Some(p) = &project {
                editor.open(p);
            }
            Ok(Box::new(editor))
        }),
    );
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("shotsmith-editor: {e}");
            ExitCode::from(1)
        }
    }
}
