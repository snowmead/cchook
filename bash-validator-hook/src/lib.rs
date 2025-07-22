//! # Bash Validator Hook
//!
//! A Claude Code hook that validates bash commands before execution, enforcing
//! best practices and preventing the use of inefficient commands.
//!
//! ## Key Components
//! - [`validator::BashValidator`] - Core validation engine that checks commands against rules
//! - [`hook::BashValidatorHook`] - Hook implementation for Claude Code integration
//! - [`models::ValidationRule`] - Rule definitions with regex patterns and messages
//! - [`models::ValidationConfig`] - Configuration structure for custom rules
//!
//! ## Default Rules
//!
//! By default, the validator enforces:
//! 1. Use `rg` (ripgrep) instead of `grep` for better performance
//! 2. Use ripgrep alternatives instead of `find -name` for file searching
//!
//! ## Configuration
//!
//! The hook can be configured through environment variables:
//! - `BASH_VALIDATOR_ENABLED`: Enable/disable validation (default: true)
//! - `BASH_VALIDATOR_CONFIG`: Path to JSON config file with custom rules
//! - `BASH_VALIDATOR_DEBUG`: Enable debug logging (default: false)
//! - `BASH_VALIDATOR_FAIL_OPEN`: Allow commands on validation errors (default: false)
//!
//! ## Example Configuration File
//!
//! ```json
//! {
//!   "rules": [
//!     {
//!       "pattern": "\\bls\\b",
//!       "message": "Use 'exa' instead of 'ls' for better output",
//!       "suggestion": "Try 'exa' with similar flags"
//!     }
//!   ]
//! }
//! ```
//!
//! ## Usage with Claude Code
//!
//! ```bash
//! # Enable the hook
//! export cchook_PRE_TOOL_USE=/path/to/bash-validator-hook
//! export BASH_VALIDATOR_ENABLED=true
//!
//! # Use custom rules
//! export BASH_VALIDATOR_CONFIG=/path/to/rules.json
//!
//! # Run Claude Code
//! claude-code "help me search for files"
//! ```

pub mod error;
pub mod hook;
pub mod models;
pub mod validator;

pub use error::ValidatorError;
pub use hook::BashValidatorHook;
pub use models::{RuleConfig, ValidationConfig, ValidationRule};
pub use validator::BashValidator;
