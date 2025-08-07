//! CLI argument parsing for system context hook

use clap::{Parser, ValueEnum};
use serde::Deserialize;
use std::path::PathBuf;

/// Output format for context usage information
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    /// Progress bar display (default)
    #[serde(rename = "progress-bar")]
    ProgressBar,
    /// JSON format for machine processing
    Json,
}

/// Event types to monitor
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum MonitorEvent {
    /// Monitor UserPromptSubmit events
    UserPrompt,
    /// Monitor PreToolUse events
    PreTool,
    /// Monitor all supported events
    All,
}

/// System Context Hook - Monitor Claude Code context window usage
#[derive(Parser, Debug, Clone)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// Anthropic API key for token counting
    #[arg(long, env = "ANTHROPIC_API_KEY", hide_env_values = true)]
    pub anthropic_api_key: Option<String>,

    /// Model to count tokens for
    #[arg(
        long,
        env = "SYSTEM_CONTEXT_MODEL",
        default_value = "claude-opus-4-20250514"
    )]
    pub model: String,

    /// Override context window size (uses model default if not specified)
    #[arg(long, env = "SYSTEM_CONTEXT_WINDOW_SIZE")]
    pub context_window_size: Option<usize>,

    /// Warning threshold percentage (0-100)
    #[arg(long, env = "SYSTEM_CONTEXT_WARNING_THRESHOLD", default_value = "80")]
    pub warning_threshold: u8,

    /// Critical threshold percentage (0-100)
    #[arg(long, env = "SYSTEM_CONTEXT_CRITICAL_THRESHOLD", default_value = "90")]
    pub critical_threshold: u8,

    /// Output format
    #[arg(
        long,
        env = "SYSTEM_CONTEXT_FORMAT",
        default_value = "progress-bar",
        value_enum
    )]
    pub format: OutputFormat,

    /// Cache duration in seconds
    #[arg(long, env = "SYSTEM_CONTEXT_CACHE_DURATION", default_value = "60")]
    pub cache_duration: u64,

    /// Which events to monitor
    #[arg(
        long,
        env = "SYSTEM_CONTEXT_MONITOR_EVENTS",
        default_value = "all",
        value_enum
    )]
    pub monitor_events: MonitorEvent,

    /// Path to file containing context text for UserPromptSubmit events
    #[arg(long, env = "SYSTEM_CONTEXT_USER_PROMPT_FILE")]
    pub user_prompt_context_file: Option<PathBuf>,

    /// Path to file containing context text for PreToolUse events
    #[arg(long, env = "SYSTEM_CONTEXT_PRE_TOOL_FILE")]
    pub pre_tool_context_file: Option<PathBuf>,

    /// Enable debug output
    #[clap(long, default_value_t = false)]
    pub debug: bool,

    /// Enable diagnostic mode for troubleshooting output delivery
    #[clap(long, default_value_t = false)]
    pub diagnostic: bool,

    /// Disable the hook (useful for testing)
    #[clap(long, default_value_t = false)]
    pub disabled: bool,
}

impl Default for Args {
    fn default() -> Self {
        Self {
            anthropic_api_key: None,
            model: "claude-opus-4-20250514".to_string(),
            context_window_size: None,
            warning_threshold: 80,
            critical_threshold: 90,
            format: OutputFormat::ProgressBar,
            cache_duration: 60,
            monitor_events: MonitorEvent::All,
            user_prompt_context_file: None,
            pre_tool_context_file: None,
            disabled: false,
            debug: false,
            diagnostic: false,
        }
    }
}
