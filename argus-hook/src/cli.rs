use crate::models::AnalysisModel;
use clap::Parser;
use zeroize::Zeroizing;

#[derive(Parser, Debug, Clone)]
#[command(
    name = "argus",
    about = "Anthropic Task Monitor for Claude Code",
    version,
    author
)]
pub struct Args {
    /// Anthropic API key for authentication
    #[arg(long, env = "ANTHROPIC_API_KEY", hide_env_values = true, value_parser = parse_api_key, required_if_eq("model", "anthropic"))]
    pub api_key: Option<Zeroizing<String>>,

    /// OpenAI API key for extraction
    #[arg(long, env = "OPENAI_API_KEY", hide_env_values = true, value_parser = parse_api_key, required_if_eq("model", "openai"))]
    pub openai_api_key: Option<Zeroizing<String>>,

    /// xAI API key for Grok model
    #[arg(long, env = "XAI_API_KEY", hide_env_values = true, value_parser = parse_api_key, required_if_eq("model", "grok"))]
    pub xai_api_key: Option<Zeroizing<String>>,

    /// Gemini API key for Google Gemini model
    #[arg(long, env = "GEMINI_API_KEY", hide_env_values = true, value_parser = parse_api_key, required_if_eq("model", "gemini"))]
    pub gemini_api_key: Option<Zeroizing<String>>,

    /// Enable or disable monitoring
    #[arg(long, env = "ARGUS_MONITORING_ENABLED", default_value = "true", value_parser = parse_bool)]
    pub monitoring_enabled: bool,

    /// Adherence score threshold for warnings (0-10)
    #[arg(long, env = "ADHERENCE_THRESHOLD", default_value = "6", value_parser = parse_threshold)]
    pub adherence_threshold: i32,

    /// Pre-tool adherence threshold for blocking (0-10)
    #[arg(long, env = "PRE_TOOL_ADHERENCE_THRESHOLD", default_value = "4", value_parser = parse_threshold)]
    pub pre_tool_threshold: i32,

    /// Minimum tool calls before analysis is triggered
    #[arg(long, env = "MIN_TOOL_CALLS_THRESHOLD", default_value = "10")]
    pub min_tool_calls_threshold: u32,

    /// Maximum transcript size in bytes (default: 1MB)
    #[arg(long, env = "MAX_TRANSCRIPT_SIZE", default_value = "1048576")]
    pub max_transcript_size: usize,

    /// Test mode - bypass API calls with mock data
    #[arg(long, default_value = "false", value_parser = parse_bool)]
    pub test: bool,

    /// Fallback mode - use fallback analysis when API fails
    #[arg(long, env = "ARGUS_FALLBACK_MODE", default_value = "false", value_parser = parse_bool)]
    pub fallback_mode: bool,

    /// Debug mode - enable verbose logging
    #[arg(long, env = "ARGUS_DEBUG", default_value = "false", value_parser = parse_bool)]
    pub debug: bool,

    /// Model to use for analysis
    #[arg(
        long,
        env = "ARGUS_ANALYSIS_MODEL",
        default_value = "openai",
        value_enum
    )]
    pub model: AnalysisModel,
}

fn parse_bool(s: &str) -> Result<bool, String> {
    s.parse::<bool>()
        .or_else(|_| match s.to_lowercase().as_str() {
            "1" | "yes" | "on" => Ok(true),
            "0" | "no" | "off" => Ok(false),
            _ => Err(format!("Invalid boolean value: {}", s)),
        })
}

fn parse_api_key(s: &str) -> Result<Zeroizing<String>, String> {
    if s.trim().is_empty() {
        Err("API key cannot be empty".to_string())
    } else {
        Ok(Zeroizing::new(s.to_string()))
    }
}

fn parse_threshold(s: &str) -> Result<i32, String> {
    let value = s
        .parse::<i32>()
        .map_err(|_| format!("Invalid threshold value: {}", s))?;

    if value < 0 || value > 10 {
        Err(format!(
            "Threshold must be between 0 and 10, got: {}",
            value
        ))
    } else {
        Ok(value)
    }
}
