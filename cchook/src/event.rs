//! Event types for the ergonomic hook API
//!
//! This module provides simplified event structures that make it easier
//! to work with different hook event types.
//!
//! ## Purpose
//!
//! This module contains the **developer-friendly API** - simplified types that
//! provide an ergonomic interface for hook implementations. These types abstract
//! away the complexity of the wire protocol and provide convenient helper methods.
//!
//! ## Key Differences from models.rs
//!
//! | models.rs (Wire Protocol) | event.rs (Ergonomic API) |
//! |---------------------------|--------------------------|
//! | `HookEvent::PreToolUse`   | `EventKind::PreTool`     |
//! | `HookEvent::PostToolUse`  | `EventKind::PostTool`    |
//! | Complex nested JSON       | Flattened structures     |
//! | Direct serialization      | Helper methods           |
//!
//! ## Key Types
//!
//! - `Event` - Simplified event structure with helper methods
//! - `EventKind` - Cleaner event type names (PreTool vs PreToolUse)
//! - `ToolInfo` - Extracted tool information
//! - `SessionInfo` - Session details
//! - `Metadata` - Hook metadata builder
//!
//! ## Usage Example
//!
//! ```ignore
//! use cchook::{Hook, Event, Response, approve, block};
//!
//! async fn process(&self, event: Event, logger: Option<&DebugLogger>) -> Response {
//!     // Use helper methods instead of pattern matching
//!     if event.is_pre_tool() && event.is_tool(ToolName::Bash) {
//!         if let Some(params) = event.tool_params() {
//!             // Process bash command
//!         }
//!     }
//!     
//!     // Check event types with convenient methods
//!     if event.is_user_prompt_submit() {
//!         if let Some(prompt) = event.prompt_text() {
//!             // Process user prompt
//!         }
//!     }
//!     
//!     approve!()
//! }
//! ```

use crate::error::Error;
use crate::models::{HookInput, ToolName};
use crate::params::ExtractParams;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// Information about the tool being called
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolInfo {
    /// Name of the tool
    pub name: ToolName,
    /// Tool parameters
    pub params: Value,
}

/// Session information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionInfo {
    /// Unique session identifier
    pub id: String,
    /// Path to conversation transcript
    pub transcript_path: String,
}

/// Additional context for the event
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Context {
    /// Extra fields from the hook input
    #[serde(flatten)]
    pub extra: HashMap<String, Value>,
}

/// Types of hook events
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum EventKind {
    /// Before a tool is executed
    PreTool {
        /// Tool parameters
        params: Value,
    },
    /// After a tool completes
    PostTool {
        /// Tool execution result
        result: Value,
    },
    /// Notification event
    Notification {
        /// Notification message
        message: String,
    },
    /// Main agent stopping
    Stop {
        /// Reason for stopping
        reason: String,
    },
    /// Subagent stopping
    SubagentStop {
        /// Subagent identifier
        agent_id: String,
        /// Stop reason
        reason: String,
    },
    /// Before context compaction
    PreCompact {
        /// Current context size
        context_size: usize,
        /// Target size after compaction
        target_size: usize,
    },
    /// User submits a prompt
    UserPromptSubmit {
        /// The prompt text
        prompt: String,
        /// Current working directory
        cwd: String,
        /// Additional context provided with the prompt
        additional_context: Option<HashMap<String, Value>>,
    },
    /// Session start event
    SessionStart {
        /// Source of the session start
        source: String,
    },
}

/// Simplified event structure for hooks
#[derive(Debug, Clone)]
pub struct Event {
    /// Type of event
    pub kind: EventKind,
    /// Tool information (if applicable)
    pub tool: Option<ToolInfo>,
    /// Session information
    pub session: SessionInfo,
    /// Additional context
    pub context: Context,
}

impl Event {
    /// Create from raw hook input
    pub fn from_hook_input(input: HookInput) -> Self {
        match input {
            HookInput::PreToolUse {
                common,
                tool_name,
                tool_input,
            } => Self {
                kind: EventKind::PreTool {
                    params: tool_input.clone(),
                },
                tool: Some(ToolInfo {
                    name: tool_name,
                    params: tool_input,
                }),
                session: SessionInfo {
                    id: common.session_id,
                    transcript_path: common.transcript_path,
                },
                context: Context::default(),
            },
            HookInput::PostToolUse {
                common,
                tool_name,
                tool_input,
                extra,
            } => {
                let result = extra.get("tool_response").cloned().unwrap_or(Value::Null);
                Self {
                    kind: EventKind::PostTool { result },
                    tool: Some(ToolInfo {
                        name: tool_name,
                        params: tool_input,
                    }),
                    session: SessionInfo {
                        id: common.session_id,
                        transcript_path: common.transcript_path,
                    },
                    context: Context { extra },
                }
            }
            HookInput::Notification { common, extra } => {
                let message = extra
                    .get("message")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                Self {
                    kind: EventKind::Notification { message },
                    tool: None,
                    session: SessionInfo {
                        id: common.session_id,
                        transcript_path: common.transcript_path,
                    },
                    context: Context { extra },
                }
            }
            HookInput::UserPromptSubmit {
                common,
                prompt,
                cwd,
                additional_context,
            } => Self {
                kind: EventKind::UserPromptSubmit {
                    prompt: prompt.clone(),
                    cwd: cwd.clone(),
                    additional_context: additional_context.clone(),
                },
                tool: None,
                session: SessionInfo {
                    id: common.session_id,
                    transcript_path: common.transcript_path,
                },
                context: Context::default(),
            },
            HookInput::Stop { common, extra } => {
                let reason = extra
                    .get("reason")
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown")
                    .to_string();
                Self {
                    kind: EventKind::Stop { reason },
                    tool: None,
                    session: SessionInfo {
                        id: common.session_id,
                        transcript_path: common.transcript_path,
                    },
                    context: Context { extra },
                }
            }
            HookInput::SubagentStop { common, extra } => {
                let agent_id = extra
                    .get("agent_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown")
                    .to_string();
                let reason = extra
                    .get("reason")
                    .and_then(|v| v.as_str())
                    .unwrap_or("unknown")
                    .to_string();
                Self {
                    kind: EventKind::SubagentStop { agent_id, reason },
                    tool: None,
                    session: SessionInfo {
                        id: common.session_id,
                        transcript_path: common.transcript_path,
                    },
                    context: Context { extra },
                }
            }
            HookInput::PreCompact {
                common,
                trigger: _,
                extra,
            } => {
                let context_size = extra
                    .get("context_size")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as usize;
                let target_size = extra
                    .get("target_size")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) as usize;
                Self {
                    kind: EventKind::PreCompact {
                        context_size,
                        target_size,
                    },
                    tool: None,
                    session: SessionInfo {
                        id: common.session_id,
                        transcript_path: common.transcript_path,
                    },
                    context: Context { extra },
                }
            }
            HookInput::SessionStart { common, source } => Self {
                kind: EventKind::SessionStart {
                    source: source.to_string(),
                },
                tool: None,
                session: SessionInfo {
                    id: common.session_id,
                    transcript_path: common.transcript_path,
                },
                context: Context::default(),
            },
        }
    }

    /// Check if this is a PreTool event
    pub fn is_pre_tool(&self) -> bool {
        matches!(self.kind, EventKind::PreTool { .. })
    }

    /// Check if this is a PostTool event
    pub fn is_post_tool(&self) -> bool {
        matches!(self.kind, EventKind::PostTool { .. })
    }

    /// Get tool parameters if this is a PreTool event
    pub fn tool_params(&self) -> Option<&Value> {
        match &self.kind {
            EventKind::PreTool { params } => Some(params),
            _ => None,
        }
    }

    /// Get tool result if this is a PostTool event
    pub fn tool_result(&self) -> Option<&Value> {
        match &self.kind {
            EventKind::PostTool { result } => Some(result),
            _ => None,
        }
    }

    /// Check if this is a UserPromptSubmit event
    pub fn is_user_prompt_submit(&self) -> bool {
        matches!(self.kind, EventKind::UserPromptSubmit { .. })
    }

    /// Check if this is a SessionStart event
    pub fn is_session_start(&self) -> bool {
        matches!(self.kind, EventKind::SessionStart { .. })
    }

    /// Get prompt text if this is a UserPromptSubmit event
    pub fn prompt_text(&self) -> Option<&str> {
        match &self.kind {
            EventKind::UserPromptSubmit { prompt, .. } => Some(prompt),
            _ => None,
        }
    }

    /// Get additional context if this is a UserPromptSubmit event
    pub fn additional_context(&self) -> Option<&HashMap<String, Value>> {
        match &self.kind {
            EventKind::UserPromptSubmit {
                additional_context, ..
            } => additional_context.as_ref(),
            _ => None,
        }
    }

    /// Get session start source if this is a SessionStart event
    pub fn session_start_source(&self) -> Option<&str> {
        match &self.kind {
            EventKind::SessionStart { source } => Some(source),
            _ => None,
        }
    }

    /// Check if this event is for a specific tool
    pub fn is_tool(&self, tool_name: ToolName) -> bool {
        self.tool.as_ref().is_some_and(|t| t.name == tool_name)
    }

    /// Get the tool name if this is a tool event
    pub fn tool_name(&self) -> Option<&ToolName> {
        self.tool.as_ref().map(|t| &t.name)
    }

    /// Check if this is any tool event
    pub fn is_tool_event(&self) -> bool {
        matches!(
            self.kind,
            EventKind::PreTool { .. } | EventKind::PostTool { .. }
        )
    }

    /// Extract typed parameters from the event
    ///
    /// This method works for PreTool events and extracts the tool parameters
    /// into a strongly typed struct.
    ///
    /// # Example
    /// ```ignore
    /// use cchook::{Event, params::BashParams};
    ///
    /// // In your hook implementation
    /// if event.is_pre_tool() {
    ///     if let Ok(params) = event.extract_params::<BashParams>() {
    ///         println!("Command: {}", params.command);
    ///     }
    /// }
    /// ```
    pub fn extract_params<T: ExtractParams>(&self) -> Result<T, Error> {
        match &self.kind {
            EventKind::PreTool { params } => T::extract_from(params),
            _ => Err(Error::InvalidParameters("Not a PreTool event".to_string())),
        }
    }
}

/// Hook metadata
#[derive(Debug, Clone, Default)]
pub struct Metadata {
    /// Hook name
    pub name: String,
    /// Hook version
    pub version: String,
    /// Hook description
    pub description: String,
    /// Whether debug logging is supported
    pub supports_debug: bool,
}

impl Metadata {
    /// Create new metadata with name
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            description: String::new(),
            supports_debug: true,
        }
    }

    /// Set version
    pub fn with_version(mut self, version: impl Into<String>) -> Self {
        self.version = version.into();
        self
    }

    /// Set description
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::CommonHookData;

    #[test]
    fn test_event_from_hook_input() {
        // Test PreToolUse
        let input = HookInput::PreToolUse {
            common: CommonHookData {
                session_id: "test-session".to_string(),
                transcript_path: "/tmp/transcript.txt".to_string(),
            },
            tool_name: ToolName::Bash,
            tool_input: serde_json::json!({"command": "ls"}),
        };

        let event = Event::from_hook_input(input);
        assert!(event.is_pre_tool());
        assert!(event.tool.is_some());
        assert_eq!(event.tool.as_ref().unwrap().name, ToolName::Bash);
        assert_eq!(event.session.id, "test-session");

        let params = event.tool_params().unwrap();
        assert_eq!(params["command"], "ls");
    }

    #[test]
    fn test_user_prompt_submit_event() {
        let input = HookInput::UserPromptSubmit {
            common: CommonHookData {
                session_id: "test-session".to_string(),
                transcript_path: "/tmp/transcript.txt".to_string(),
            },
            prompt: "Hello world".to_string(),
            cwd: "/home/user".to_string(),
            additional_context: None,
        };

        let event = Event::from_hook_input(input);
        assert!(event.is_user_prompt_submit());
        assert_eq!(event.prompt_text(), Some("Hello world"));
        assert!(event.tool.is_none());
        assert!(event.additional_context().is_none());
    }

    #[test]
    fn test_user_prompt_submit_with_additional_context() {
        let mut context = HashMap::new();
        context.insert("key1".to_string(), serde_json::json!("value1"));
        context.insert("key2".to_string(), serde_json::json!(42));

        let input = HookInput::UserPromptSubmit {
            common: CommonHookData {
                session_id: "test-session".to_string(),
                transcript_path: "/tmp/transcript.txt".to_string(),
            },
            prompt: "Hello world".to_string(),
            cwd: "/home/user".to_string(),
            additional_context: Some(context.clone()),
        };

        let event = Event::from_hook_input(input);
        assert!(event.is_user_prompt_submit());
        assert_eq!(event.prompt_text(), Some("Hello world"));
        let event_context = event
            .additional_context()
            .expect("Expected additional context");
        assert_eq!(event_context["key1"], serde_json::json!("value1"));
        assert_eq!(event_context["key2"], serde_json::json!(42));
    }

    #[test]
    fn test_session_start_event() {
        let input = HookInput::SessionStart {
            common: CommonHookData {
                session_id: "test-session".to_string(),
                transcript_path: "/tmp/transcript.txt".to_string(),
            },
            source: crate::models::SessionStartSource::Startup,
        };

        let event = Event::from_hook_input(input);
        assert!(event.is_session_start());
        assert_eq!(event.session_start_source(), Some("startup"));
        assert!(event.tool.is_none());
        assert_eq!(event.session.id, "test-session");
    }

    #[test]
    fn test_metadata_builder() {
        let metadata = Metadata::new("test-hook")
            .with_version("1.0.0")
            .with_description("A test hook");

        assert_eq!(metadata.name, "test-hook");
        assert_eq!(metadata.version, "1.0.0");
        assert_eq!(metadata.description, "A test hook");
        assert!(metadata.supports_debug);
    }
}
