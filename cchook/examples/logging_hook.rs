//! # Logging Hook Example
//!
//! This example demonstrates a simple hook that logs all tool calls.
//!
//! Run with: cargo run --example logging_hook

use async_trait::async_trait;
use cchook::{approve, DebugLogger, Event, EventKind, Hook, HookRunner, Metadata, Response};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

/// A hook that logs all tool calls to a file
struct LoggingHook {
    log_file: PathBuf,
}

impl LoggingHook {
    fn new() -> Self {
        Self {
            log_file: std::env::temp_dir().join("claude_code_tools.log"),
        }
    }

    fn log_tool_call(&self, event: &Event) -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_file)?;

        let timestamp = chrono::Utc::now().to_rfc3339();
        let tool_name = event
            .tool
            .as_ref()
            .map(|t| format!("{:?}", t.name))
            .unwrap_or_else(|| "none".to_string());
        let log_entry = format!(
            "[{}] Session: {}, Tool: {}, Event: {:?}\n",
            timestamp, event.session.id, tool_name, event.kind
        );

        file.write_all(log_entry.as_bytes())?;
        file.flush()?;

        // Also log to stderr for visibility
        eprintln!("📝 {}", log_entry.trim());

        Ok(())
    }
}

#[async_trait]
impl Hook for LoggingHook {
    async fn process(&self, event: Event, logger: Option<&DebugLogger>) -> Response {
        // Use the debug logger if available
        if let Some(log) = logger {
            let tool_name = event
                .tool
                .as_ref()
                .map(|t| format!("{:?}", t.name))
                .unwrap_or_else(|| "none".to_string());
            log.info(format!(
                "Processing {} event for tool: {}",
                match &event.kind {
                    EventKind::PreTool { .. } => "PreTool",
                    EventKind::PostTool { .. } => "PostTool",
                    _ => "Other",
                },
                tool_name
            ))
            .await
            .ok();
        }

        // Log the tool call to our file
        if let Err(e) = self.log_tool_call(&event) {
            eprintln!("⚠️  Failed to log tool call: {}", e);
        }

        // Always approve - this is just for logging
        approve!(format!("Logged to {}", self.log_file.display()))
    }

    fn metadata(&self) -> Metadata {
        Metadata::new("logging-hook").with_description("Logs all tool calls to a file")
    }

    async fn initialize(&self) -> anyhow::Result<()> {
        eprintln!("🚀 Logging hook initialized");
        eprintln!("📄 Log file: {}", self.log_file.display());
        Ok(())
    }

    async fn cleanup(&self) -> anyhow::Result<()> {
        eprintln!("✅ Logging hook cleanup complete");
        Ok(())
    }
}

#[tokio::main]
async fn main() {
    // Enable chrono for timestamps
    let hook = LoggingHook::new();

    // Run the hook
    HookRunner::new(hook).run().await;
}
