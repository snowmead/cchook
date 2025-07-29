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
    let hook = match hook::ArgusHook::new(args.clone()) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("Error creating Argus hook: {:#}", e);
            std::process::exit(1);
        }
    };

    // Build and run the hook (this never returns)
    HookRunnerBuilder::new(hook)
        .with_debug(args.debug)
        .build()
        .run()
        .await;
}
