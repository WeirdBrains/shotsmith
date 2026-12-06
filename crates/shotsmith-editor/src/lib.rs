//! The Shotsmith desktop editor, an egui front end over `shotsmith-core`. The binary is
//! `shotsmith-editor`; the library exists so the UI can be tested headlessly.

pub mod app;
pub mod canvas;
pub mod chrome;
pub mod dialogs;
pub mod export_dialog;
pub mod fonts_window;
pub mod frame_window;
pub mod inspector;
pub mod man;
pub mod panels;
pub mod pick;
pub mod preview;
pub mod text_window;
pub mod theme;
pub mod widgets;

pub use app::{Editor, Options};
