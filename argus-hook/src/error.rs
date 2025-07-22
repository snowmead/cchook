//! Error types for the argus-hook application
//!
//! This module provides a comprehensive error hierarchy for all failure modes
//! in the argus-hook application, ensuring proper error context and handling.

use thiserror::Error;

/// Main error type for argus-hook
#[derive(Error, Debug)]
pub enum ArgusError {
    /// Analysis-related errors
    #[error("Analysis error: {0}")]
    Analysis(#[from] AnalysisError),

    /// Configuration errors
    #[error("Configuration error: {0}")]
    Config(#[from] ConfigError),

    /// Hook framework errors
    #[error("Hook framework error: {0}")]
    Hook(#[from] cchook::error::HookError),

    /// Other unexpected errors
    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

/// Analysis errors
#[derive(Error, Debug)]
pub enum AnalysisError {
    /// Failed to extract analysis from response
    #[error("Failed to extract analysis from response")]
    Extraction(#[source] Box<dyn std::error::Error + Send + Sync>),
}

/// Configuration errors
#[derive(Error, Debug)]
pub enum ConfigError {
    /// Missing API key
    #[error("Missing API key")]
    MissingApiKey,

    /// Missing OpenAI API key
    #[error("Missing OpenAI API key")]
    MissingOpenAIApiKey,

    /// Missing xAI API key
    #[error("Missing xAI API key")]
    MissingXAIApiKey,

    /// Missing Gemini API key
    #[error("Missing Gemini API key")]
    MissingGeminiApiKey,
}

/// Result type alias for operations that can fail with ArgusError
pub type Result<T> = std::result::Result<T, ArgusError>;
