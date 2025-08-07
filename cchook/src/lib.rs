//! # Claude Code Hook Framework
#![allow(clippy::result_large_err)]
//!
//! A framework for building hooks that integrate with Claude Code's tool execution lifecycle.
//!
//! ## Overview
//!
//! This framework provides a simple way to create hooks that can:
//! - Intercept tool calls before execution (PreToolUse)
//! - Process results after execution (PostToolUse)  
//! - Handle notifications and lifecycle events
//! - Ask users for permission with the new "ask" decision type
//! - Access additional context in UserPromptSubmit events
//! - Read environment variables including CLAUDE_PROJECT_DIR
//! - Log debug information to per-session files
//!
//! ## Example
//!
//! ```rust,no_run
//! use cchook::{Hook, Event, EventKind, Response, HookRunner, Metadata, DebugLogger, ToolName, approve, block_policy};
//! use async_trait::async_trait;
//!
//! struct MyHook;
//!
//! #[async_trait]
//! impl Hook for MyHook {
//!     async fn process(&self, event: Event, logger: Option<&DebugLogger>) -> Response {
//!         if let Some(log) = logger {
//!             log.info("Processing event").await.ok();
//!         }
//!         
//!         match event.kind {
//!             EventKind::PreTool { .. } => match event.tool.as_ref().map(|t| &t.name) {
//!                 Some(ToolName::Other(name)) if name == "dangerous_tool" => {
//!                     block_policy!("This tool is not allowed")
//!                 }
//!                 _ => approve!()
//!             }
//!             _ => approve!()
//!         }
//!     }
//!
//!     fn metadata(&self) -> Metadata {
//!         Metadata::new("my-safety-hook")
//!             .with_description("Blocks dangerous tools")
//!     }
//! }
//!
//! #[tokio::main]
//! async fn main() {
//!     let hook = MyHook;
//!     HookRunner::new(hook).run().await;
//! }
//! ```
//!
//! ## Exit Code Behavior
//!
//! - **Exit 0**: Success - tool proceeds normally
//! - **Exit 2**: Block - stderr shown to agent, tool blocked (also used for "ask" decision)
//! - **Exit 1**: Debug - stderr shown to user only
//!
//! ## Debug Logging
//!
//! When debug mode is enabled (via `HOOK_DEBUG` env var or config), hooks can log
//! to per-session files for troubleshooting without affecting the agent.

pub mod debug;
pub mod env;
pub mod error;
pub mod event;
pub mod macros;
pub mod models;
pub mod params;
pub mod response;
pub mod runner;
pub mod state;
pub mod transcript;

// Public exports
pub use debug::{DebugConfig, DebugFormat, DebugLogger, LogLevel};
pub use env::Environment;
pub use error::{ErrorExt, ErrorKind, HookError};
pub use event::{Event, EventKind, Metadata, SessionInfo, ToolInfo};
pub use models::{
    Decision, ExtraFields, HookEvent, HookInput, HookResponse, PreCompactTrigger, ToolName,
};
pub use params::{BashParams, EditParams, ExtractParams, ReadParams, WriteParams};
pub use response::{ExitCode, Response};
pub use runner::{HookConfig, HookRunner, HookRunnerBuilder};
pub use state::{
    DynamicStore, FileStore, MemoryStore, StateStore, StateStoreBuilder, StoreMetadata,
};
pub use transcript::{
    extract_messages, extract_text_content, filter_by_type, get_summary, parse_messages,
    parse_messages_from_string, parse_transcript, parse_transcript_from_string, Message,
    TranscriptEntry, TranscriptMessage,
};

use async_trait::async_trait;

/// Core trait that all hooks must implement
///
/// This trait defines the interface for processing hook events from Claude Code.
#[async_trait]
pub trait Hook: Send + Sync {
    /// Process a hook event with optional debug logging
    ///
    /// The logger is only provided when debug mode is enabled.
    /// Hooks should check if the logger exists before using it.
    ///
    /// # Arguments
    /// * `event` - The simplified event structure
    /// * `logger` - Optional debug logger for this session
    ///
    /// # Returns
    /// A `Response` indicating how to proceed
    async fn process(&self, event: Event, logger: Option<&DebugLogger>) -> Response;

    /// Hook metadata
    ///
    /// Override this to provide custom metadata about your hook.
    fn metadata(&self) -> Metadata {
        Metadata::default()
    }

    /// Optional initialization
    ///
    /// Called once before processing any events.
    async fn initialize(&self) -> anyhow::Result<()> {
        Ok(())
    }

    /// Optional cleanup
    ///
    /// Called once after all processing is complete.
    async fn cleanup(&self) -> anyhow::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestHook;

    #[async_trait]
    impl Hook for TestHook {
        async fn process(&self, _event: Event, _logger: Option<&DebugLogger>) -> Response {
            Response::approve().with_reason("Test approval")
        }

        fn metadata(&self) -> Metadata {
            Metadata::new("test-hook")
        }
    }

    #[tokio::test]
    async fn test_hook_trait() {
        let hook = TestHook;
        assert_eq!(hook.metadata().name, "test-hook");
    }
}
