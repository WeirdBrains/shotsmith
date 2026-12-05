//! `shotsmith-editor`: the Shotsmith desktop editor.
// No console window behind the editor on Windows (release builds; `--version` still prints when redirected).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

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
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Shotsmith")
        .with_app_id("shotsmith-editor")
        .with_inner_size([1440.0, 900.0])
        .with_min_inner_size([960.0, 600.0])
        .with_decorations(false)
        .with_drag_and_drop(true);
    // The window icon (brand/png/hicolor/256x256, copied by brand/tool/build.py).
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../assets/shotsmith-256.png")) {
        viewport = viewport.with_icon(icon);
    }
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
            if let Some(t) = cc.storage.and_then(|s| eframe::get_value::<String>(s, "theme")) {
                editor.set_theme(&cc.egui_ctx, shotsmith_editor::theme::parse_preference(&t));
            }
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
