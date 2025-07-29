use crate::models::OptimizationModel;
use crate::strategies::OptimizationStrategy;
use clap::Parser;

#[derive(Debug, Clone, Parser)]
#[command(
    name = "prompt-optimizer-hook",
    about = "AI-powered prompt optimization for Claude Code"
)]
pub struct Args {
    /// OpenAI API key for GPT models
    #[arg(long, env = "OPENAI_API_KEY")]
    pub openai_api_key: Option<String>,

    /// Anthropic API key for Claude models
    #[arg(long, env = "ANTHROPIC_API_KEY")]
    pub anthropic_api_key: Option<String>,

    /// xAI API key for Grok models
    #[arg(long, env = "XAI_API_KEY")]
    pub xai_api_key: Option<String>,

    /// Google Gemini API key
    #[arg(long, env = "GEMINI_API_KEY")]
    pub gemini_api_key: Option<String>,

    /// Model to use for optimization
    #[arg(long, default_value = "openai", env = "PROMPT_OPTIMIZER_MODEL")]
    pub model: OptimizationModel,

    /// Minimum prompt length to trigger optimization
    #[arg(long, default_value = "20", env = "PROMPT_OPTIMIZER_MIN_LENGTH")]
    pub min_prompt_length: usize,

    /// Enable/disable optimization
    #[arg(long, default_value = "true", env = "PROMPT_OPTIMIZER_ENABLED")]
    pub enabled: bool,

    /// Optimization strategies to apply (comma-separated)
    #[arg(long, value_delimiter = ',', default_value = "clarity,technical")]
    pub strategies: Vec<OptimizationStrategy>,

    /// Enable debug logging
    #[arg(long, env = "PROMPT_OPTIMIZER_DEBUG")]
    pub debug: bool,

    /// Fail open - if optimization fails, let original prompt through
    #[arg(long, default_value = "true", env = "PROMPT_OPTIMIZER_FAIL_OPEN")]
    pub fail_open: bool,

    /// Maximum prompt length to process (longer prompts pass through)
    #[arg(long, default_value = "1000", env = "PROMPT_OPTIMIZER_MAX_LENGTH")]
    pub max_prompt_length: usize,

    /// Test mode - skip API calls and use mock optimization
    #[arg(long, env = "PROMPT_OPTIMIZER_TEST")]
    pub test: bool,
}
