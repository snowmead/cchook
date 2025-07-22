use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "bash-validator-hook",
    about = "A Claude Code hook that validates bash commands before execution",
    long_about = "This hook intercepts Bash tool calls and validates them against configurable rules.\n\
                  By default, it enforces the use of ripgrep over traditional grep and find commands."
)]
pub struct Args {
    /// Enable or disable the validator
    #[arg(long, env = "BASH_VALIDATOR_ENABLED", default_value = "true", value_parser = parse_bool)]
    pub enabled: bool,

    /// Path to JSON configuration file with custom validation rules
    #[arg(long, env = "BASH_VALIDATOR_CONFIG")]
    pub config_path: Option<String>,

    /// Enable debug mode for verbose output
    #[arg(long, env = "BASH_VALIDATOR_DEBUG", default_value = "false", value_parser = parse_bool)]
    pub debug: bool,

    /// Fail open mode - if validation errors occur, allow commands to proceed
    #[arg(long, env = "BASH_VALIDATOR_FAIL_OPEN", default_value = "false", value_parser = parse_bool)]
    pub fail_open: bool,
}

fn parse_bool(s: &str) -> Result<bool, String> {
    match s.to_lowercase().as_str() {
        "true" | "1" | "yes" | "on" | "enabled" => Ok(true),
        "false" | "0" | "no" | "off" | "disabled" => Ok(false),
        _ => Err(format!("Invalid boolean value: {}", s)),
    }
}
