//! Context-aware error handling for hooks
//!
//! This module provides error types that automatically map to appropriate
//! exit codes and responses based on the error context.

use crate::debug::{DebugLogger, LogLevel};
use crate::response::Response;
use std::fmt;
use thiserror::Error;

/// Error kinds that determine how the error is handled
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    /// Policy violation - blocks execution with agent visibility
    PolicyViolation,
    /// Configuration error - blocks with helpful message
    Configuration,
    /// Internal error - debug only, doesn't block
    Internal,
    /// Temporary/transient error - could retry
    Transient,
    /// Permission error - blocks with security message
    Permission,
    /// Validation error - blocks with details
    Validation,
    /// State storage error - blocks with details
    StateError,
    /// Invalid parameters - blocks with details
    InvalidParameters,
}

/// Context information for errors
#[derive(Debug, Clone)]
pub struct ErrorContext {
    /// Additional details about the error
    pub details: Option<String>,
    /// Suggested action for the user
    pub suggestion: Option<String>,
    /// Whether this error is recoverable
    pub recoverable: bool,
    /// Stack trace or technical details
    pub technical_details: Option<String>,
}

impl Default for ErrorContext {
    fn default() -> Self {
        Self {
            details: None,
            suggestion: None,
            recoverable: false,
            technical_details: None,
        }
    }
}

/// Hook error with automatic response mapping
#[derive(Debug, Error)]
pub struct HookError {
    /// The kind of error
    pub kind: ErrorKind,
    /// Error message
    pub message: String,
    /// Additional context
    pub context: ErrorContext,
    /// Source error if any
    #[source]
    pub source: Option<Box<dyn std::error::Error + Send + Sync>>,
}

impl HookError {
    /// Create a policy violation error
    pub fn policy(message: impl Into<String>) -> Self {
        Self {
            kind: ErrorKind::PolicyViolation,
            message: message.into(),
            context: ErrorContext::default(),
            source: None,
        }
    }

    /// Create a configuration error
    pub fn config(message: impl Into<String>) -> Self {
        Self {
            kind: ErrorKind::Configuration,
            message: message.into(),
            context: ErrorContext {
                suggestion: Some("Check your hook configuration".to_string()),
                ..Default::default()
            },
            source: None,
        }
    }

    /// Create an internal error
    pub fn internal(message: impl Into<String>) -> Self {
        Self {
            kind: ErrorKind::Internal,
            message: message.into(),
            context: ErrorContext {
                recoverable: true,
                ..Default::default()
            },
            source: None,
        }
    }

    /// Create a transient error
    pub fn transient(message: impl Into<String>) -> Self {
        Self {
            kind: ErrorKind::Transient,
            message: message.into(),
            context: ErrorContext {
                recoverable: true,
                suggestion: Some("This is a temporary issue, please try again".to_string()),
                ..Default::default()
            },
            source: None,
        }
    }

    /// Create a permission error
    pub fn permission(message: impl Into<String>) -> Self {
        Self {
            kind: ErrorKind::Permission,
            message: message.into(),
            context: ErrorContext::default(),
            source: None,
        }
    }

    /// Create a validation error
    pub fn validation(message: impl Into<String>) -> Self {
        Self {
            kind: ErrorKind::Validation,
            message: message.into(),
            context: ErrorContext::default(),
            source: None,
        }
    }
    
    /// Create a state error
    pub fn state(message: impl Into<String>) -> Self {
        Self {
            kind: ErrorKind::StateError,
            message: message.into(),
            context: ErrorContext {
                suggestion: Some("Check state storage permissions and configuration".to_string()),
                ..Default::default()
            },
            source: None,
        }
    }
    
    /// Create an invalid parameters error
    pub fn invalid_params(message: impl Into<String>) -> Self {
        Self {
            kind: ErrorKind::InvalidParameters,
            message: message.into(),
            context: ErrorContext::default(),
            source: None,
        }
    }

    /// Add details to the error
    pub fn with_details(mut self, details: impl Into<String>) -> Self {
        self.context.details = Some(details.into());
        self
    }

    /// Add a suggestion
    pub fn with_suggestion(mut self, suggestion: impl Into<String>) -> Self {
        self.context.suggestion = Some(suggestion.into());
        self
    }

    /// Add technical details
    pub fn with_technical(mut self, details: impl Into<String>) -> Self {
        self.context.technical_details = Some(details.into());
        self
    }

    /// Set the source error
    pub fn with_source(mut self, source: impl std::error::Error + Send + Sync + 'static) -> Self {
        self.source = Some(Box::new(source));
        self
    }

    /// Convert to a hook response
    pub fn to_response(&self) -> Response {
        match self.kind {
            ErrorKind::PolicyViolation => {
                let mut msg = self.message.clone();
                if let Some(details) = &self.context.details {
                    msg.push_str(&format!(" - {}", details));
                }
                Response::block(msg)
            }
            ErrorKind::Configuration => {
                let mut msg = format!("Configuration error: {}", self.message);
                if let Some(suggestion) = &self.context.suggestion {
                    msg.push_str(&format!(". {}", suggestion));
                }
                Response::block(msg)
            }
            ErrorKind::Permission => {
                Response::block(format!("Permission denied: {}", self.message))
            }
            ErrorKind::Validation => {
                let mut msg = format!("Validation failed: {}", self.message);
                if let Some(details) = &self.context.details {
                    msg.push_str(&format!(". {}", details));
                }
                Response::block(msg)
            }
            ErrorKind::Internal => {
                // Internal errors show to user only
                let mut msg = format!("Internal error: {}", self.message);
                if let Some(tech) = &self.context.technical_details {
                    msg.push_str(&format!("\nTechnical details: {}", tech));
                }
                Response::debug_error(msg)
            }
            ErrorKind::Transient => {
                // Transient errors don't block but log debug info
                Response::approve()
                    .with_user_message(format!("Transient error (continuing): {}", self.message))
            }
            ErrorKind::StateError => {
                let mut msg = format!("State storage error: {}", self.message);
                if let Some(suggestion) = &self.context.suggestion {
                    msg.push_str(&format!(". {}", suggestion));
                }
                Response::block(msg)
            }
            ErrorKind::InvalidParameters => {
                let mut msg = format!("Invalid parameters: {}", self.message);
                if let Some(details) = &self.context.details {
                    msg.push_str(&format!(". {}", details));
                }
                Response::block(msg)
            }
        }
    }

    /// Log this error to the debug logger
    pub async fn log_to(&self, logger: &DebugLogger) -> std::io::Result<()> {
        let level = match self.kind {
            ErrorKind::PolicyViolation | ErrorKind::Permission => LogLevel::Error,
            ErrorKind::Configuration | ErrorKind::Validation => LogLevel::Warn,
            ErrorKind::Internal => LogLevel::Error,
            ErrorKind::Transient => LogLevel::Warn,
            ErrorKind::StateError => LogLevel::Error,
            ErrorKind::InvalidParameters => LogLevel::Warn,
        };

        let mut message = format!("{:?}: {}", self.kind, self.message);

        if let Some(details) = &self.context.details {
            message.push_str(&format!("\nDetails: {}", details));
        }

        if let Some(suggestion) = &self.context.suggestion {
            message.push_str(&format!("\nSuggestion: {}", suggestion));
        }

        if let Some(tech) = &self.context.technical_details {
            message.push_str(&format!("\nTechnical: {}", tech));
        }

        if let Some(source) = &self.source {
            message.push_str(&format!("\nCaused by: {}", source));
        }

        logger.log(level, message).await
    }
}

impl fmt::Display for HookError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.message)
    }
}

/// Result type for hook operations
pub type Result<T> = std::result::Result<T, HookError>;

/// Extension trait for converting standard errors to HookError
pub trait ErrorExt {
    /// Convert to an internal HookError
    fn into_internal(self) -> HookError;

    /// Convert to a configuration HookError
    fn into_config(self) -> HookError;
}

impl<E: std::error::Error + Send + Sync + 'static> ErrorExt for E {
    fn into_internal(self) -> HookError {
        HookError::internal(self.to_string()).with_source(self)
    }

    fn into_config(self) -> HookError {
        HookError::config(self.to_string()).with_source(self)
    }
}

/// Helper macro for policy violations
#[macro_export]
macro_rules! policy_error {
    ($($arg:tt)*) => {
        $crate::error::HookError::policy(format!($($arg)*))
    };
}

/// Helper macro for configuration errors
#[macro_export]
macro_rules! config_error {
    ($($arg:tt)*) => {
        $crate::error::HookError::config(format!($($arg)*))
    };
}

/// Helper macro for internal errors
#[macro_export]
macro_rules! internal_error {
    ($($arg:tt)*) => {
        $crate::error::HookError::internal(format!($($arg)*))
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_to_response_mapping() {
        // Policy violation blocks with agent visibility
        let err = HookError::policy("Cannot access protected resource");
        let response = err.to_response();
        assert_eq!(response.exit_code, crate::response::ExitCode::BLOCKING);
        assert!(response.agent_message.is_some());

        // Internal error is debug-only
        let err = HookError::internal("Database connection failed");
        let response = err.to_response();
        assert_eq!(response.exit_code, crate::response::ExitCode::ERROR);
        assert!(response.agent_message.is_none());
        assert!(response.user_message.is_some());

        // Transient error approves but logs
        let err = HookError::transient("Network timeout");
        let response = err.to_response();
        assert_eq!(response.exit_code, crate::response::ExitCode::SUCCESS);
        assert!(response.user_message.is_some());
    }

    #[test]
    fn test_error_builder() {
        let err = HookError::config("Missing API key")
            .with_details("The ANTHROPIC_API_KEY environment variable is not set")
            .with_suggestion("Set the API key using: export ANTHROPIC_API_KEY=your-key");

        assert_eq!(err.kind, ErrorKind::Configuration);
        assert!(err.context.details.is_some());
        assert!(err.context.suggestion.is_some());
    }
}

/// Simplified error type for library use
#[derive(Debug, Error)]
pub enum Error {
    /// State storage error
    #[error("State error: {0}")]
    StateError(String),
    
    /// Configuration error
    #[error("Configuration error: {0}")]
    ConfigError(String),
    
    /// Invalid parameters
    #[error("Invalid parameters: {0}")]
    InvalidParameters(String),
    
    /// IO error
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    /// JSON error
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    
    /// Other error
    #[error("{0}")]
    Other(String),
}

impl From<Error> for HookError {
    fn from(err: Error) -> Self {
        match err {
            Error::StateError(msg) => HookError::state(msg),
            Error::ConfigError(msg) => HookError::config(msg),
            Error::InvalidParameters(msg) => HookError::invalid_params(msg),
            Error::Io(e) => HookError::internal(e.to_string()).with_source(e),
            Error::Json(e) => HookError::internal(e.to_string()).with_source(e),
            Error::Other(msg) => HookError::internal(msg),
        }
    }
}

impl From<std::io::Error> for HookError {
    fn from(err: std::io::Error) -> Self {
        HookError::internal(err.to_string()).with_source(err)
    }
}

impl From<serde_json::Error> for HookError {
    fn from(err: serde_json::Error) -> Self {
        HookError::internal(err.to_string()).with_source(err)
    }
}
