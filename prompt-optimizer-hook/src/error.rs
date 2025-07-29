use thiserror::Error;

pub type Result<T> = std::result::Result<T, PromptOptimizerError>;

#[derive(Error, Debug)]
pub enum PromptOptimizerError {
    #[error("Configuration error: {0}")]
    Config(#[from] ConfigError),

    #[error("Optimization error: {0}")]
    Optimization(#[from] OptimizationError),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Other error: {0}")]
    Other(#[from] anyhow::Error),
}

#[derive(Error, Debug)]
pub enum ConfigError {
    #[error("Missing API key for {provider}")]
    MissingApiKey { provider: String },
}

#[derive(Error, Debug)]
pub enum OptimizationError {
    #[error("AI extraction failed: {0}")]
    Extraction(Box<dyn std::error::Error + Send + Sync>),
}
