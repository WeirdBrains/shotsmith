//! Error type shared by the core.

use std::path::PathBuf;

/// Everything that can go wrong in the core.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// A file could not be read or written.
    #[error("{}: {source}", path.display())]
    Io {
        /// The file or directory involved.
        path: PathBuf,
        /// The underlying error.
        source: std::io::Error,
    },
    /// The project file is not valid JSON for the schema.
    #[error("invalid project file: {0}")]
    Json(String),
    /// The project file was written by a newer Shotsmith.
    #[error("project schema {found} is newer than this Shotsmith supports (schema {supported}); upgrade Shotsmith")]
    Schema {
        /// Schema number found in the file.
        found: u64,
        /// Highest schema this build understands.
        supported: u32,
    },
    /// The project is well-formed JSON but violates a rule.
    #[error("{0}")]
    Invalid(String),
    /// An asset (screenshot, font, background image) is missing or unusable.
    #[error("{0}")]
    Asset(String),
    /// Rendering failed.
    #[error("{0}")]
    Render(String),
}

impl Error {
    pub(crate) fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Error::Io { path: path.into(), source }
    }
}

/// Result alias for the core.
pub type Result<T> = std::result::Result<T, Error>;
