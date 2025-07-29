mod cli;
mod error;
mod hook;
mod logger;
mod models;
mod optimizer;
mod strategies;

use cchook::HookRunnerBuilder;
use clap::Parser;

#[tokio::main]
async fn main() {
    // Parse command-line arguments
    let args = cli::Args::parse();

    // Create the prompt optimizer hook
    let hook = hook::PromptOptimizerHook::new(args.clone());

    // Build and run the hook
    HookRunnerBuilder::new(hook)
        .with_debug(args.debug)
        .build()
        .run()
        .await;
}
