//! # Argus Task Monitor
//!
//! A Claude Code hook that monitors task adherence and blocks tool execution
//! when significant deviation is detected.

mod analyzer;
mod cli;
mod error;
mod hook;
mod logger;
mod models;

use cchook::HookRunnerBuilder;
use clap::Parser;

#[tokio::main]
async fn main() {
    // Parse command-line arguments
    let args = cli::Args::parse();

    // Create the Argus hook
    let hook = hook::ArgusHook::new(args.clone());

    // Build and run the hook
    HookRunnerBuilder::new(hook)
        .with_debug(args.debug)
        .build()
        .run()
        .await;
}
