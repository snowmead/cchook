mod cli;
mod error;
mod hook;
mod models;
mod validator;

use cchook::HookRunnerBuilder;
use clap::Parser;
use hook::BashValidatorHook;
use tracing::{error, info};
use validator::BashValidator;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let args = cli::Args::parse();

    // Initialize tracing if debug mode is enabled
    if args.debug {
        tracing_subscriber::fmt()
            .with_env_filter("bash_validator_hook=debug,cchook=debug")
            .init();
    }

    info!(
        "Starting bash-validator-hook with settings: enabled={}, debug={}, fail_open={}",
        args.enabled, args.debug, args.fail_open
    );

    // Create validator with config file or default rules
    let validator = match &args.config_path {
        Some(path) => {
            info!("Loading validation rules from: {}", path);
            match BashValidator::from_file(path) {
                Ok(v) => v,
                Err(e) => {
                    error!("Failed to load config file: {}", e);
                    if args.fail_open {
                        info!("Fail-open mode: using default rules");
                        BashValidator::with_default_rules()?
                    } else {
                        return Err(e.into());
                    }
                }
            }
        }
        None => {
            info!("Using default validation rules");
            BashValidator::with_default_rules()?
        }
    };

    // Create hook instance
    let hook = BashValidatorHook::new(validator, args.enabled, args.fail_open);

    // Build and run the hook with debug mode from args
    HookRunnerBuilder::new(hook)
        .with_debug(args.debug)
        .build()
        .run()
        .await
}
