//! Shotsmith render core: the project model, store size catalog, layout and deterministic renderer
//! behind the `shotsmith` command line and the editor.

pub mod assets;
pub mod color;
pub mod document;
pub mod edit;
pub mod error;
pub mod export;
pub mod fastlane;
pub mod fonts;
pub mod fonts_catalog;
pub mod frame;
pub mod history;
pub mod layout;
pub mod project;
pub mod raster;
pub mod render;
pub mod samples;
pub mod scaffold;
pub mod scripts;
pub mod sizes;
pub mod store;
pub mod strings;
pub mod text;

pub use assets::Assets;
pub use color::Color;
pub use error::{Error, Result};
pub use project::Project;
pub use render::{Renderer, encode_png};
