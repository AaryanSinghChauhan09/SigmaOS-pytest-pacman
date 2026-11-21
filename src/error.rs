//! Error types for the pytest-pacman component.

/// Errors that can occur generating pacman fixture databases.
#[derive(Debug, thiserror::Error)]
pub enum PytestPacmanError {
    /// Package spec JSON could not be parsed.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    /// A required package field was missing.
    #[error("missing field: {0}")]
    MissingField(&'static str),

    /// I/O error.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    /// Tar archive error.
    #[error("tar error: {0}")]
    Tar(String),
}
