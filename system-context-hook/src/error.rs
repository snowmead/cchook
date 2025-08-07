//! Error types for system context hook

use std::path::PathBuf;
use thiserror::Error;

/// Hook error types
#[derive(Debug, Error)]
pub enum Error {
    /// Invalid configuration
    #[error("Invalid configuration: {0}")]
    Configuration(String),

    /// API key not found
    #[error("ANTHROPIC_API_KEY environment variable not set")]
    MissingApiKey,

    /// Failed to count tokens
    #[error("Failed to count tokens: {0}")]
    TokenCounting(String),

    /// Invalid transcript format
    #[error("Invalid transcript format")]
    InvalidTranscript,

    /// Transcript file not found
    #[error("Transcript file not found: {0}")]
    TranscriptNotFound(PathBuf),

    /// Context file not found or unreadable
    #[error("Context file not found or unreadable: {path}")]
    ContextFileError { 
        path: PathBuf, 
        #[source] 
        source: std::io::Error 
    },

    /// I/O error
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// JSON error
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    /// HTTP request error
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
}

/// Result type alias
pub type Result<T> = std::result::Result<T, Error>;
