//! Hook implementation for logging all events to JSONL

use crate::logger::JsonlLogger;
use async_trait::async_trait;
use cchook::{DebugLogger, Event, EventKind, Hook, Metadata, Response};
use serde::Serialize;
use serde_json::Value;
use std::path::PathBuf;

/// Serializable representation of an event
#[derive(Serialize)]
struct SerializableEvent {
    kind: Value,
    tool: Option<SerializableTool>,
    session: SerializableSession,
    context: Value,
}

#[derive(Serialize)]
struct SerializableTool {
    name: String,
    params: Value,
}

#[derive(Serialize)]
struct SerializableSession {
    id: String,
    transcript_path: String,
}

/// Hook that logs all events to JSONL format
pub struct HookStream {
    output_dir: PathBuf,
    pretty: bool,
}

impl HookStream {
    /// Create a new hook stream instance
    pub fn new(output_dir: PathBuf, pretty: bool) -> Self {
        Self { output_dir, pretty }
    }
}

#[async_trait]
impl Hook for HookStream {
    async fn process(&self, event: Event, logger: Option<&DebugLogger>) -> Response {
        let session_id = &event.session.id;

        // Log debug info if available
        if let Some(debug) = logger {
            debug
                .info(&format!("Processing event for session: {session_id}"))
                .await
                .ok();
        }

        // Create logger for this session
        let jsonl_logger = match JsonlLogger::new(session_id, &self.output_dir, self.pretty) {
            Ok(logger) => logger,
            Err(e) => {
                if let Some(debug) = logger {
                    debug
                        .error(&format!("Failed to create JSONL logger: {e}"))
                        .await
                        .ok();
                }
                // Don't block on logging errors
                return Response::approve();
            }
        };

        // Determine event type name for logging
        let event_type = match &event.kind {
            EventKind::PreTool { .. } => "PreToolUse",
            EventKind::PostTool { .. } => "PostToolUse",
            EventKind::UserPromptSubmit { .. } => "UserPromptSubmit",
            EventKind::Notification { .. } => "Notification",
            EventKind::Stop { .. } => "Stop",
            EventKind::SubagentStop { .. } => "SubagentStop",
            EventKind::PreCompact { .. } => "PreCompact",
            EventKind::SessionStart { .. } => "SessionStart",
        };

        // Convert event to serializable format
        let serializable_event = SerializableEvent {
            kind: serde_json::to_value(&event.kind).unwrap_or(Value::Null),
            tool: event.tool.as_ref().map(|t| SerializableTool {
                name: format!("{:?}", t.name),
                params: t.params.clone(),
            }),
            session: SerializableSession {
                id: event.session.id.clone(),
                transcript_path: event.session.transcript_path.clone(),
            },
            context: serde_json::to_value(&event.context).unwrap_or(Value::Null),
        };

        // Log the event
        if let Err(e) = jsonl_logger.log_event(session_id, event_type, &serializable_event) {
            if let Some(debug) = logger {
                debug.error(&format!("Failed to log event: {e}")).await.ok();
            }
        } else if let Some(debug) = logger {
            debug
                .info(&format!(
                    "Logged {} event to {}",
                    event_type,
                    jsonl_logger.file_path().display()
                ))
                .await
                .ok();
        }

        // Always approve - this is just a logging hook
        Response::approve()
    }

    fn metadata(&self) -> Metadata {
        Metadata::new("hook-stream")
            .with_description("Logs all Claude Code hook events to JSONL format")
            .with_version(env!("CARGO_PKG_VERSION"))
    }

    async fn initialize(&self) -> anyhow::Result<()> {
        // Create output directory if it doesn't exist
        std::fs::create_dir_all(&self.output_dir)?;
        Ok(())
    }
}
