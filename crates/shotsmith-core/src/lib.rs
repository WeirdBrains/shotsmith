//! Shotsmith render core: the project model, store size catalog, layout and deterministic renderer
//! behind the `shotsmith` command line and the editor.

pub mod color;
pub mod error;
pub mod project;
pub mod sizes;

pub use color::Color;
pub use error::{Error, Result};
pub use project::Project;
