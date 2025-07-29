//! Command-line interface for hook-stream

use clap::Parser;
use std::path::PathBuf;

/// Command-line arguments for hook-stream
#[derive(Parser, Clone, Debug)]
#[command(
    author,
    version,
    about = "Logs all Claude Code hook events to JSONL format"
)]
pub struct Args {
    /// Directory to store JSONL log files
    #[arg(long, default_value = "/tmp/claude-hooks")]
    #[arg(env = "HOOK_STREAM_OUTPUT_DIR")]
    pub output_dir: PathBuf,

    /// Enable debug logging
    #[arg(long)]
    #[arg(env = "HOOK_STREAM_DEBUG")]
    pub debug: bool,

    /// Pretty print JSON output (adds newlines and indentation)
    #[arg(long)]
    #[arg(env = "HOOK_STREAM_PRETTY")]
    pub pretty: bool,
}
