//! # Debug Logging Hook Example
//!
//! This example demonstrates the enhanced debug logging capabilities
//! with per-session log files and structured logging.
//!
//! Run with: HOOK_DEBUG=1 cargo run --example debug_logging_hook
//!
//! View logs at: ~/.claude/hooks/debug/{session_id}.log

use async_trait::async_trait;
use cchook::{
    approve, block_policy, debug_error, log_context, DebugLogger, Event, EventKind, Hook,
    HookRunner, Metadata, Response,
};

/// A hook that demonstrates comprehensive debug logging
struct DebugDemoHook {
    /// Counter for demonstration
    call_count: std::sync::atomic::AtomicU32,
}

impl DebugDemoHook {
    fn new() -> Self {
        Self {
            call_count: std::sync::atomic::AtomicU32::new(0),
        }
    }
}

#[async_trait]
impl Hook for DebugDemoHook {
    async fn process(&self, event: Event, logger: Option<&DebugLogger>) -> Response {
        // Increment call counter
        let count = self
            .call_count
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
            + 1;

        // Log basic info if logger available
        if let Some(log) = logger {
            log.info(format!(
                "Processing event #{} for session {}",
                count, event.session.id
            ))
            .await
            .ok();

            // Log structured context
            log_context!(log, Debug, "Event details", {
                "event_type": format!("{:?}", event.kind),
                "tool_name": event.tool.as_ref().map(|t| format!("{:?}", t.name)).unwrap_or_else(|| "none".to_string()),
                "session_id": event.session.id.clone(),
                "call_count": count
            });
        }

        // Demonstrate different response types based on tool
        match event.tool.as_ref().map(|t| &t.name) {
            Some(cchook::ToolName::Other(name)) if name == "dangerous_tool" => {
                if let Some(log) = logger {
                    log.warn("Blocking dangerous tool!").await.ok();

                    log_context!(log, Warn, "Security policy violation", {
                        "tool": format!("{:?}", name),
                        "reason": "Tool is on blocklist",
                        "policy": "security-policy-v1"
                    });
                }

                block_policy!(
                    "Tool '{}' is not allowed by security policy",
                    name
                )
            }

            Some(cchook::ToolName::Other(name)) if name == "debug_test" => {
                if let Some(log) = logger {
                    log.error("Simulating internal error for testing")
                        .await
                        .ok();
                }

                debug_error!("Internal configuration issue - check settings")
            }

            _ => {
                // Log different levels based on event type
                if let Some(log) = logger {
                    match &event.kind {
                        EventKind::PreTool { params } => {
                            log.debug("Pre-tool validation passed").await.ok();

                            // Log tool parameters (be careful with sensitive data!)
                            if let Some(cmd) = params.get("command").and_then(|v| v.as_str()) {
                                log_context!(log, Info, "Tool execution", {
                                    "tool": event.tool.as_ref().map(|t| format!("{:?}", t.name)).unwrap_or_else(|| "none".to_string()),
                                    "command_preview": if cmd.len() > 50 {
                                        format!("{}...", &cmd[..50])
                                    } else {
                                        cmd.to_string()
                                    }
                                });
                            }
                        }

                        EventKind::PostTool { result } => {
                            log.info("Post-tool processing").await.ok();

                            // Log result summary
                            log_context!(log, Debug, "Tool result", {
                                "tool": event.tool.as_ref().map(|t| format!("{:?}", t.name)).unwrap_or_else(|| "none".to_string()),
                                "result_type": if result.is_object() { "object" }
                                              else if result.is_array() { "array" }
                                              else if result.is_string() { "string" }
                                              else { "other" },
                                "has_error": result.get("error").is_some()
                            });
                        }

                        EventKind::Notification { message } => {
                            log.info(format!("Notification: {}", message)).await.ok();
                        }

                        _ => {
                            log.debug(format!("Other event type: {:?}", event.kind))
                                .await
                                .ok();
                        }
                    }
                }

                // Approve with call count
                approve!(format!("Processed successfully (call #{})", count))
            }
        }
    }

    fn metadata(&self) -> Metadata {
        Metadata::new("debug-demo-hook")
            .with_version("0.1.0")
            .with_description("Demonstrates comprehensive debug logging features")
    }

    async fn initialize(&self) -> anyhow::Result<()> {
        eprintln!("🚀 Debug Demo Hook initialized");
        eprintln!(
            "📝 Debug logging is {}",
            if std::env::var("HOOK_DEBUG").is_ok() {
                "ENABLED"
            } else {
                "DISABLED"
            }
        );
        eprintln!("📂 Log directory: ~/.claude/hooks/debug/");
        eprintln!("💡 Tip: Set HOOK_DEBUG=1 to enable debug logging");
        Ok(())
    }

    async fn cleanup(&self) -> anyhow::Result<()> {
        let total_calls = self.call_count.load(std::sync::atomic::Ordering::SeqCst);
        eprintln!(
            "✅ Debug Demo Hook cleanup - processed {} calls",
            total_calls
        );
        Ok(())
    }
}

#[tokio::main]
async fn main() {
    // Create the debug demo hook
    let hook = DebugDemoHook::new();

    // Run the hook
    // Debug mode will be automatically enabled if HOOK_DEBUG env var is set
    HookRunner::new(hook).run().await;
}

// Example of viewing logs after execution:
//
// cat ~/.claude/hooks/debug/{session_id}.log
//
// Or for JSON format:
// cat ~/.claude/hooks/debug/{session_id}.jsonl | jq
//
// To enable debug logging:
// HOOK_DEBUG=1 cargo run --example debug_logging_hook
//
// To test different scenarios, create a test input JSON:
// echo '{"session_id":"test-123","hook_event_name":"PreToolUse","tool_name":"Bash","tool_input":{"command":"ls"},"transcript_path":"/tmp/test.txt"}' | HOOK_DEBUG=1 cargo run --example debug_logging_hook
