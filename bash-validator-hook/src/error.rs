use thiserror::Error;

#[derive(Debug, Error)]
pub enum ValidatorError {
    #[error("Command validation failed: {message}")]
    ValidationFailed {
        message: String,
        suggestion: Option<String>,
    },

    #[error("Invalid regex pattern: {0}")]
    InvalidPattern(#[from] regex::Error),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

impl ValidatorError {
    pub fn validation_failed(message: impl Into<String>, suggestion: Option<String>) -> Self {
        Self::ValidationFailed {
            message: message.into(),
            suggestion,
        }
    }
}
