//! System Context Hook library
//!
//! Provides context window monitoring for Claude Code sessions

pub mod cli;
pub mod error;
pub mod hook;
pub mod logger;

// Re-export main types
pub use cli::MonitorEvent;
pub use error::{Error, Result};
pub use hook::SystemContextHook;
