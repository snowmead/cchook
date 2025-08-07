//! System Context Hook - Monitor Claude Code context window usage
//!
//! This hook tracks token usage after each tool execution and provides
//! warnings when approaching context limits.

use anyhow::Result;
use cchook::HookRunner;
use clap::Parser;
use system_context_hook::{cli::Args, hook::SystemContextHook};

#[tokio::main]
async fn main() -> Result<()> {
    // Parse command line arguments
    let args = Args::parse();

    // Create the hook instance
    let hook = SystemContextHook::new(args);

    // Run the hook
    HookRunner::new(hook).run().await
}
