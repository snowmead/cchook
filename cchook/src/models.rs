//! Core data models for the hook framework
//!
//! This module defines the fundamental types used throughout cchook,
//! including hook events, tool names, and I/O structures.
//!
//! ## Purpose
//!
//! This module contains the **wire protocol** types - the exact structures that
//! Claude Code sends to and expects from hooks. These types handle the direct
//! JSON serialization/deserialization with Claude Code's hook system.
//!
//! ## Key Types
//!
//! - `HookEvent` - The official hook event names as defined by Claude Code
//! - `HookInput` - The JSON structure Claude Code sends to hooks (with variants for each event)
//! - `HookResponse` - The JSON structure hooks must return to Claude Code
//! - `ToolName` - Enumeration of available Claude Code tools
//!
//! ## Usage
//!
//! These types are typically not used directly by hook implementations. Instead,
//! they are used internally by the framework to:
//!
//! 1. Deserialize incoming JSON from stdin into `HookInput`
//! 2. Convert to the simpler `Event` type (from event.rs) for hook processing
//! 3. Serialize `HookResponse` back to stdout
//!
//! For writing hooks, prefer using the ergonomic API in `event.rs` which provides
//! a cleaner interface with helper methods.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use std::str::FromStr;

/// Hook event types that can trigger execution
///
/// These map directly to the Claude Code hook event names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HookEvent {
    /// Triggered before a tool is executed
    PreToolUse,
    /// Triggered after a tool completes execution
    PostToolUse,
    /// General notification event
    Notification,
    /// Triggered when the main agent is stopping
    Stop,
    /// Triggered when a subagent is stopping
    SubagentStop,
    /// Triggered before context is compacted
    PreCompact,
    /// Triggered when user submits a prompt
    UserPromptSubmit,
    /// Triggered when a session starts or resumes
    SessionStart,
}

/// Available tool names in Claude Code
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToolName {
    /// Task execution tool
    Task,
    /// Bash command execution
    Bash,
    /// File pattern matching
    Glob,
    /// Content search with ripgrep
    Grep,
    /// File reading
    Read,
    /// Single file editing
    Edit,
    /// Multiple edits in one file
    MultiEdit,
    /// File writing
    Write,
    /// Web content fetching
    WebFetch,
    /// Web search
    WebSearch,
    /// Todo list management
    TodoWrite,
    /// Jupyter notebook reading
    NotebookRead,
    /// Jupyter notebook editing
    NotebookEdit,
    /// Exit plan mode
    #[serde(rename = "exit_plan_mode")]
    ExitPlanMode,
    /// List files and directories
    #[serde(rename = "LS")]
    LS,
    /// Other tools
    #[serde(untagged)]
    Other(String),
}

/// Common fields shared by all hook event types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommonHookData {
    /// Unique identifier for the Claude Code session
    pub session_id: String,
    /// Path to the conversation transcript file
    pub transcript_path: String,
}

/// Hook input variants for different event types
///
/// Each variant contains only the fields relevant to that specific event type,
/// providing type safety and clarity about what data is available for each hook.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "hook_event_name")]
pub enum HookInput {
    /// Triggered before a tool is executed
    PreToolUse {
        #[serde(flatten)]
        common: CommonHookData,
        /// Name of the tool being invoked
        tool_name: ToolName,
        /// Input parameters for the tool
        tool_input: serde_json::Value,
    },
    /// Triggered after a tool completes execution
    PostToolUse {
        #[serde(flatten)]
        common: CommonHookData,
        /// Name of the tool that was invoked
        tool_name: ToolName,
        /// Input parameters that were sent to the tool
        tool_input: serde_json::Value,
        /// Additional fields including tool response
        #[serde(flatten)]
        extra: HashMap<String, serde_json::Value>,
    },
    /// Triggered for notifications
    Notification {
        #[serde(flatten)]
        common: CommonHookData,
        /// Additional fields including message
        #[serde(flatten)]
        extra: HashMap<String, serde_json::Value>,
    },
    /// Triggered when user submits a prompt
    UserPromptSubmit {
        #[serde(flatten)]
        common: CommonHookData,
        /// The prompt text submitted by the user
        prompt: String,
        /// Current working directory
        cwd: String,
        /// Additional context provided with the prompt
        #[serde(skip_serializing_if = "Option::is_none")]
        additional_context: Option<HashMap<String, serde_json::Value>>,
    },
    /// Triggered when the main agent is stopping
    Stop {
        #[serde(flatten)]
        common: CommonHookData,
        /// Additional fields including reason
        #[serde(flatten)]
        extra: HashMap<String, serde_json::Value>,
    },
    /// Triggered when a subagent is stopping
    SubagentStop {
        #[serde(flatten)]
        common: CommonHookData,
        /// Additional fields including agent_id and reason
        #[serde(flatten)]
        extra: HashMap<String, serde_json::Value>,
    },
    /// Triggered before context is compacted
    PreCompact {
        #[serde(flatten)]
        common: CommonHookData,
        /// Trigger condition for compaction
        trigger: PreCompactTrigger,
        /// Additional fields
        #[serde(flatten)]
        extra: HashMap<String, serde_json::Value>,
    },
    /// Triggered when a session starts or resumes
    SessionStart {
        #[serde(flatten)]
        common: CommonHookData,
        /// Source of the session start event
        source: SessionStartSource,
    },
}

impl HookInput {
    /// Get the common data fields
    pub fn common(&self) -> &CommonHookData {
        match self {
            HookInput::PreToolUse { common, .. } => common,
            HookInput::PostToolUse { common, .. } => common,
            HookInput::Notification { common, .. } => common,
            HookInput::UserPromptSubmit { common, .. } => common,
            HookInput::Stop { common, .. } => common,
            HookInput::SubagentStop { common, .. } => common,
            HookInput::PreCompact { common, .. } => common,
            HookInput::SessionStart { common, .. } => common,
        }
    }

    /// Get the session ID
    pub fn session_id(&self) -> &str {
        &self.common().session_id
    }

    /// Get the transcript path
    pub fn transcript_path(&self) -> &str {
        &self.common().transcript_path
    }

    /// Get the event type
    pub fn event_type(&self) -> HookEvent {
        match self {
            HookInput::PreToolUse { .. } => HookEvent::PreToolUse,
            HookInput::PostToolUse { .. } => HookEvent::PostToolUse,
            HookInput::Notification { .. } => HookEvent::Notification,
            HookInput::UserPromptSubmit { .. } => HookEvent::UserPromptSubmit,
            HookInput::Stop { .. } => HookEvent::Stop,
            HookInput::SubagentStop { .. } => HookEvent::SubagentStop,
            HookInput::PreCompact { .. } => HookEvent::PreCompact,
            HookInput::SessionStart { .. } => HookEvent::SessionStart,
        }
    }
}

/// Decision types for PreToolUse hooks
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Decision {
    /// Approve the tool execution
    Approve,
    /// Block the tool execution
    Block,
    /// Ask the user for permission
    Ask,
}

/// Hook response structure sent back to Claude Code
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookResponse {
    /// The decision (approve/block)
    pub decision: Decision,
    /// Optional reason for the decision (shown to Claude)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Optional message for the user (shown in UI)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_message: Option<String>,
    /// Whether to suppress the tool output from being shown
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suppress_tool_output: Option<bool>,
}

/// Additional fields that may be present in hook input
pub type ExtraFields = HashMap<String, serde_json::Value>;

/// Trigger conditions for context compaction
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PreCompactTrigger {
    /// User-initiated compaction
    User,
    /// Automatic compaction due to context size
    Auto,
}

/// Source of session start event
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SessionStartSource {
    /// Initial startup of Claude Code
    Startup,
    /// Resuming an existing session
    Resume,
    /// Clearing a session
    Clear,
}

impl FromStr for HookEvent {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "PreToolUse" => Ok(Self::PreToolUse),
            "PostToolUse" => Ok(Self::PostToolUse),
            "Notification" => Ok(Self::Notification),
            "Stop" => Ok(Self::Stop),
            "SubagentStop" => Ok(Self::SubagentStop),
            "PreCompact" => Ok(Self::PreCompact),
            "UserPromptSubmit" => Ok(Self::UserPromptSubmit),
            "SessionStart" => Ok(Self::SessionStart),
            _ => Err(()),
        }
    }
}

impl fmt::Display for HookEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::PreToolUse => write!(f, "PreToolUse"),
            Self::PostToolUse => write!(f, "PostToolUse"),
            Self::Notification => write!(f, "Notification"),
            Self::Stop => write!(f, "Stop"),
            Self::SubagentStop => write!(f, "SubagentStop"),
            Self::PreCompact => write!(f, "PreCompact"),
            Self::UserPromptSubmit => write!(f, "UserPromptSubmit"),
            Self::SessionStart => write!(f, "SessionStart"),
        }
    }
}

impl fmt::Display for ToolName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ToolName::Task => write!(f, "Task"),
            ToolName::Bash => write!(f, "Bash"),
            ToolName::Glob => write!(f, "Glob"),
            ToolName::Grep => write!(f, "Grep"),
            ToolName::Read => write!(f, "Read"),
            ToolName::Edit => write!(f, "Edit"),
            ToolName::MultiEdit => write!(f, "MultiEdit"),
            ToolName::Write => write!(f, "Write"),
            ToolName::WebFetch => write!(f, "WebFetch"),
            ToolName::WebSearch => write!(f, "WebSearch"),
            ToolName::TodoWrite => write!(f, "TodoWrite"),
            ToolName::NotebookRead => write!(f, "NotebookRead"),
            ToolName::NotebookEdit => write!(f, "NotebookEdit"),
            ToolName::ExitPlanMode => write!(f, "exit_plan_mode"),
            ToolName::LS => write!(f, "LS"),
            ToolName::Other(name) => write!(f, "{name}"),
        }
    }
}

impl fmt::Display for SessionStartSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SessionStartSource::Startup => write!(f, "startup"),
            SessionStartSource::Resume => write!(f, "resume"),
            SessionStartSource::Clear => write!(f, "clear"),
        }
    }
}

impl HookResponse {
    /// Create an approve response
    pub fn approve() -> Self {
        Self {
            decision: Decision::Approve,
            reason: None,
            user_message: None,
            suppress_tool_output: None,
        }
    }

    /// Create a block response with a reason
    pub fn block(reason: impl Into<String>) -> Self {
        Self {
            decision: Decision::Block,
            reason: Some(reason.into()),
            user_message: None,
            suppress_tool_output: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_hook_event_parsing() {
        assert_eq!(
            HookEvent::from_str("PreToolUse").unwrap(),
            HookEvent::PreToolUse
        );
        assert_eq!(
            HookEvent::from_str("UserPromptSubmit").unwrap(),
            HookEvent::UserPromptSubmit
        );
        assert!(HookEvent::from_str("InvalidEvent").is_err());
    }

    #[test]
    fn test_hook_response_serialization() {
        let response = HookResponse::block("Not allowed");
        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("\"decision\":\"block\""));
        assert!(json.contains("\"reason\":\"Not allowed\""));
    }

    #[test]
    fn test_decision_serialization() {
        // Test that Decision enum serializes correctly
        assert_eq!(
            serde_json::to_string(&Decision::Approve).unwrap(),
            "\"approve\""
        );
        assert_eq!(
            serde_json::to_string(&Decision::Block).unwrap(),
            "\"block\""
        );
        assert_eq!(serde_json::to_string(&Decision::Ask).unwrap(), "\"ask\"");

        // Test deserialization
        assert_eq!(
            serde_json::from_str::<Decision>("\"approve\"").unwrap(),
            Decision::Approve
        );
        assert_eq!(
            serde_json::from_str::<Decision>("\"block\"").unwrap(),
            Decision::Block
        );
        assert_eq!(
            serde_json::from_str::<Decision>("\"ask\"").unwrap(),
            Decision::Ask
        );
    }

    #[test]
    fn test_minimal_response() {
        let response = HookResponse::approve();
        let json = serde_json::to_string(&response).unwrap();
        // Should only contain decision field
        assert_eq!(json, r#"{"decision":"approve"}"#);
    }

    #[test]
    fn test_hook_input_deserialization() {
        // Test PreToolUse
        let json = r#"{
            "hook_event_name": "PreToolUse",
            "session_id": "test-123",
            "transcript_path": "/tmp/test.txt",
            "tool_name": "Bash",
            "tool_input": {"command": "ls"}
        }"#;
        let input: HookInput = serde_json::from_str(json).unwrap();
        match input {
            HookInput::PreToolUse {
                common,
                tool_name,
                tool_input,
            } => {
                assert_eq!(common.session_id, "test-123");
                assert_eq!(tool_name, ToolName::Bash);
                assert_eq!(tool_input["command"], "ls");
            }
            _ => panic!("Wrong variant"),
        }

        // Test UserPromptSubmit
        let json = r#"{
            "hook_event_name": "UserPromptSubmit",
            "session_id": "test-456",
            "transcript_path": "/tmp/test2.txt",
            "prompt": "Hello world",
            "cwd": "/home/user"
        }"#;
        let input: HookInput = serde_json::from_str(json).unwrap();
        match input {
            HookInput::UserPromptSubmit {
                common,
                prompt,
                cwd,
                additional_context,
            } => {
                assert_eq!(common.session_id, "test-456");
                assert_eq!(prompt, "Hello world");
                assert_eq!(cwd, "/home/user");
                assert!(additional_context.is_none());
            }
            _ => panic!("Wrong variant"),
        }

        // Test UserPromptSubmit with additionalContext
        let json_with_context = r#"{
            "hook_event_name": "UserPromptSubmit",
            "session_id": "test-789",
            "transcript_path": "/tmp/test3.txt",
            "prompt": "Hello world",
            "cwd": "/home/user",
            "additional_context": {
                "key1": "value1",
                "key2": 42,
                "key3": {"nested": "object"}
            }
        }"#;
        let input: HookInput = serde_json::from_str(json_with_context).unwrap();
        match input {
            HookInput::UserPromptSubmit {
                common,
                prompt,
                cwd,
                additional_context,
            } => {
                assert_eq!(common.session_id, "test-789");
                assert_eq!(prompt, "Hello world");
                assert_eq!(cwd, "/home/user");
                let context = additional_context.expect("Expected additionalContext");
                assert_eq!(context["key1"], serde_json::json!("value1"));
                assert_eq!(context["key2"], serde_json::json!(42));
                assert_eq!(context["key3"]["nested"], serde_json::json!("object"));
            }
            _ => panic!("Wrong variant"),
        }
    }

    #[test]
    fn test_hook_input_methods() {
        let input = HookInput::UserPromptSubmit {
            common: CommonHookData {
                session_id: "test-789".to_string(),
                transcript_path: "/tmp/test3.txt".to_string(),
            },
            prompt: "Test prompt".to_string(),
            cwd: "/tmp".to_string(),
            additional_context: None,
        };

        assert_eq!(input.session_id(), "test-789");
        assert_eq!(input.transcript_path(), "/tmp/test3.txt");
        assert_eq!(input.event_type(), HookEvent::UserPromptSubmit);
    }

    #[test]
    fn test_session_start_serialization() {
        let json = r#"{
            "hook_event_name": "SessionStart",
            "session_id": "test-session",
            "transcript_path": "/tmp/transcript.txt",
            "source": "startup"
        }"#;
        let input: HookInput = serde_json::from_str(json).unwrap();
        match &input {
            HookInput::SessionStart { common, source } => {
                assert_eq!(common.session_id, "test-session");
                assert_eq!(common.transcript_path, "/tmp/transcript.txt");
                assert_eq!(*source, SessionStartSource::Startup);
            }
            _ => panic!("Wrong variant"),
        }

        assert_eq!(input.event_type(), HookEvent::SessionStart);
    }

    #[test]
    fn test_session_start_source_serialization() {
        assert_eq!(
            serde_json::to_string(&SessionStartSource::Startup).unwrap(),
            "\"startup\""
        );
        assert_eq!(
            serde_json::to_string(&SessionStartSource::Resume).unwrap(),
            "\"resume\""
        );
        assert_eq!(
            serde_json::to_string(&SessionStartSource::Clear).unwrap(),
            "\"clear\""
        );

        // Test deserialization
        assert_eq!(
            serde_json::from_str::<SessionStartSource>("\"startup\"").unwrap(),
            SessionStartSource::Startup
        );
        assert_eq!(
            serde_json::from_str::<SessionStartSource>("\"resume\"").unwrap(),
            SessionStartSource::Resume
        );
        assert_eq!(
            serde_json::from_str::<SessionStartSource>("\"clear\"").unwrap(),
            SessionStartSource::Clear
        );
    }
}
