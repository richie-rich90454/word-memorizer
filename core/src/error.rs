//! Error types for the `word-memorizer` core crate.
//!
//! [`CoreError`] is the unified error type returned by all core APIs.
use std::io;
use thiserror::Error;
/// The unified error type for all `word-memorizer` core operations.
///
/// Every public API that can fail returns `Result<T, CoreError>`.
/// Variants map to broad failure categories; `#[from]` on [`CoreError::Io`]
/// allows automatic conversion with the `?` operator.
#[derive(Debug, Error)]
pub enum CoreError {
    /// I/O failure (file system, network, etc.).
    #[error("io error: {0}")]
    Io(#[from] io::Error),
    /// (De)serialization failure (serde, JSON, etc.).
    #[error("serialization error: {0}")]
    Serialization(String),
    /// Database failure (SQLite, migrations, etc.).
    #[error("database error: {0}")]
    Database(String),
    /// Requested entity was not found.
    #[error("not found: {0}")]
    NotFound(String),
    /// Caller supplied invalid input.
    #[error("invalid input: {0}")]
    InvalidInput(String),
    /// Plugin failure (load, unload, ABI mismatch, etc.).
    #[error("plugin error: {0}")]
    Plugin(String),
    /// Text-to-speech engine failure.
    #[error("tts error: {0}")]
    Tts(String),
    /// Dictionary lookup or parsing failure.
    #[error("dictionary error: {0}")]
    Dictionary(String),
    /// Configuration error (missing key, invalid value, etc.).
    #[error("config error: {0}")]
    Config(String),
}
#[cfg(test)]
mod tests {
    use super::CoreError;
    use std::io;
    fn assert_error<T: std::error::Error>() {}
    #[test]
    fn io_error_converts_to_core_error() {
        let io_err=io::Error::new(io::ErrorKind::NotFound, "missing file");
        let core_err: CoreError=io_err.into();
        assert!(matches!(core_err, CoreError::Io(_)));
    }
    #[test]
    fn display_messages_are_descriptive() {
        let err=CoreError::NotFound("deck 42".to_string());
        assert_eq!(err.to_string(), "not found: deck 42");
        let err=CoreError::InvalidInput("empty name".to_string());
        assert_eq!(err.to_string(), "invalid input: empty name");
    }
    #[test]
    fn implements_std_error() {
        assert_error::<CoreError>();
    }
}
