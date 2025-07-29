//! # Hook Stream
//!
//! A Claude Code hook that logs all hook events to JSONL format for auditing
//! and debugging purposes.

mod cli;
mod hook;
mod logger;

use cchook::HookRunnerBuilder;
use clap::Parser;

#[tokio::main]
async fn main() {
    // Parse command-line arguments
    let args = cli::Args::parse();

    // Create the hook stream instance
    let hook = hook::HookStream::new(args.output_dir, args.pretty);

    // Build and run the hook
    HookRunnerBuilder::new(hook)
        .with_debug(args.debug)
        .build()
        .run()
        .await;
}
