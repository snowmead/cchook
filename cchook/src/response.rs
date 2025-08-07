//! Fluent response API for hook decisions
//!
//! This module provides an ergonomic way to build hook responses with clear
//! exit code semantics and agent visibility control.

use crate::debug::{DebugLogger, LogLevel};
use serde::Serialize;
use std::fmt;

/// Standard exit codes for hooks
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExitCode(pub i32);

impl ExitCode {
    /// Successful execution
    pub const SUCCESS: Self = Self(0);

    /// General error
    pub const ERROR: Self = Self(1);

    /// Blocking error (for PreToolUse hooks)
    pub const BLOCKING: Self = Self(2);
}

impl From<ExitCode> for i32 {
    fn from(code: ExitCode) -> i32 {
        code.0
    }
}

/// Decision type for hook responses
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decision {
    /// Approve the tool execution
    Approve,
    /// Block the tool execution
    Block,
    /// Ask the user for permission
    Ask,
    /// Continue normal execution (for non-PreToolUse hooks)
    Continue,
    /// Stop execution
    Stop,
    /// Suppress tool output
    SuppressOutput,
}

/// Fluent builder for hook responses
///
/// # Exit Code Behavior
///
/// - **Exit 0**: Tool proceeds normally (approve/continue)
/// - **Exit 2**: Tool blocked, stderr shown to agent
/// - **Exit 1**: Debug error, stderr shown to user only
///
/// # Examples
///
/// ```rust
/// use cchook::Response;
///
/// // Simple approval
/// let r1 = Response::approve();
///
/// // Block with message for agent
/// let r2 = Response::block("Security policy violation");
///
/// // Debug error (user sees, agent doesn't)
/// let r3 = Response::debug_error("Internal configuration error");
///
/// // Approval with reason
/// let r4 = Response::approve().with_reason("All checks passed");
/// ```
#[derive(Debug, Clone)]
pub struct Response {
    pub(crate) exit_code: ExitCode,
    pub(crate) decision: Decision,
    pub(crate) agent_message: Option<String>,
    pub(crate) user_message: Option<String>,
    pub(crate) suppress_output: bool,
}

impl Response {
    /// Approve the tool execution (exit code 0)
    ///
    /// The tool will proceed normally.
    pub fn approve() -> Self {
        Self {
            exit_code: ExitCode::SUCCESS,
            decision: Decision::Approve,
            agent_message: None,
            user_message: None,
            suppress_output: false,
        }
    }

    /// Block the tool execution with an agent-visible message (exit code 2)
    ///
    /// The provided message will be shown to Claude via stderr, allowing
    /// the agent to understand why the action was blocked and adjust accordingly.
    pub fn block(message: impl Into<String>) -> Self {
        let msg = message.into();
        Self {
            exit_code: ExitCode::BLOCKING,
            decision: Decision::Block,
            agent_message: Some(msg.clone()),
            user_message: Some(msg),
            suppress_output: false,
        }
    }

    /// Ask the user for permission (exit code 2 with ask decision)
    ///
    /// The provided message will be shown to the user, prompting them to
    /// approve or deny the action.
    pub fn ask(reason: impl Into<String>) -> Self {
        let msg = reason.into();
        Self {
            exit_code: ExitCode::BLOCKING,
            decision: Decision::Ask,
            agent_message: Some(msg.clone()),
            user_message: Some(msg),
            suppress_output: false,
        }
    }

    /// Continue execution (for non-PreToolUse hooks)
    pub fn continue_execution() -> Self {
        Self {
            exit_code: ExitCode::SUCCESS,
            decision: Decision::Continue,
            agent_message: None,
            user_message: None,
            suppress_output: false,
        }
    }

    /// Stop execution with a reason
    pub fn stop(reason: impl Into<String>) -> Self {
        let msg = reason.into();
        Self {
            exit_code: ExitCode::BLOCKING,
            decision: Decision::Stop,
            agent_message: Some(msg.clone()),
            user_message: Some(msg),
            suppress_output: false,
        }
    }

    /// Create a debug-only error response (exit code 1)
    ///
    /// The message will only be shown to the user via stderr, not to Claude.
    /// This is useful for internal errors that shouldn't affect the agent's behavior.
    pub fn debug_error(message: impl Into<String>) -> Self {
        Self {
            exit_code: ExitCode::ERROR,
            decision: Decision::Continue,
            agent_message: None,
            user_message: Some(message.into()),
            suppress_output: false,
        }
    }

    /// Add or update the reason for the decision
    ///
    /// For approvals, this adds an optional explanation.
    /// For blocks, this updates the blocking message.
    pub fn with_reason(mut self, reason: impl Into<String>) -> Self {
        let msg = reason.into();
        match self.decision {
            Decision::Approve | Decision::Continue => {
                // For approvals, just set as agent message
                self.agent_message = Some(msg);
            }
            Decision::Block | Decision::Stop | Decision::Ask => {
                // For blocks and asks, update both messages
                self.agent_message = Some(msg.clone());
                self.user_message = Some(msg);
            }
            Decision::SuppressOutput => {}
        }
        self
    }

    /// Set a user-only message (for debugging)
    ///
    /// This message will be logged but not shown to the agent.
    pub fn with_user_message(mut self, message: impl Into<String>) -> Self {
        self.user_message = Some(message.into());
        self
    }

    /// Suppress the tool's output
    pub fn with_suppressed_output(mut self) -> Self {
        self.suppress_output = true;
        self
    }

    /// Log this response to the debug logger
    pub async fn log_to(&self, logger: &DebugLogger) -> std::io::Result<()> {
        let level = match self.exit_code {
            ExitCode::SUCCESS => LogLevel::Info,
            ExitCode::BLOCKING => LogLevel::Warn,
            ExitCode::ERROR => LogLevel::Error,
            _ => LogLevel::Error, // Catch any other exit codes
        };

        let message = format!(
            "Response: {:?} (exit {})",
            self.decision,
            i32::from(self.exit_code)
        );

        #[derive(Serialize)]
        struct ResponseContext {
            decision: String,
            exit_code: i32,
            agent_message: Option<String>,
            user_message: Option<String>,
            suppress_output: bool,
        }

        let context = ResponseContext {
            decision: format!("{:?}", self.decision),
            exit_code: self.exit_code.into(),
            agent_message: self.agent_message.clone(),
            user_message: self.user_message.clone(),
            suppress_output: self.suppress_output,
        };

        logger.log_with_context(level, message, Some(context)).await
    }

    /// Convert to JSON for output
    pub fn to_json(&self) -> serde_json::Value {
        let mut obj = serde_json::Map::new();

        match &self.decision {
            Decision::Approve => {
                obj.insert("decision".to_string(), "approve".into());
                if let Some(reason) = &self.agent_message {
                    obj.insert("reason".to_string(), reason.clone().into());
                }
                if self.suppress_output {
                    obj.insert("suppressOutput".to_string(), true.into());
                }
            }
            Decision::Block => {
                obj.insert("decision".to_string(), "block".into());
                if let Some(reason) = &self.agent_message {
                    obj.insert("reason".to_string(), reason.clone().into());
                }
                if self.suppress_output {
                    obj.insert("suppressOutput".to_string(), true.into());
                }
            }
            Decision::Ask => {
                obj.insert("decision".to_string(), "ask".into());
                if let Some(reason) = &self.agent_message {
                    obj.insert("reason".to_string(), reason.clone().into());
                }
                if self.suppress_output {
                    obj.insert("suppressOutput".to_string(), true.into());
                }
            }
            Decision::Continue => {
                obj.insert("continue".to_string(), true.into());
                if self.suppress_output {
                    obj.insert("suppressOutput".to_string(), true.into());
                }
            }
            Decision::Stop => {
                obj.insert("continue".to_string(), false.into());
                if let Some(reason) = &self.agent_message {
                    obj.insert("stopReason".to_string(), reason.clone().into());
                }
                if self.suppress_output {
                    obj.insert("suppressOutput".to_string(), true.into());
                }
            }
            Decision::SuppressOutput => {
                obj.insert("suppressOutput".to_string(), true.into());
            }
        }

        serde_json::Value::Object(obj)
    }
}

impl Default for Response {
    fn default() -> Self {
        Self::approve()
    }
}

impl fmt::Display for Response {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}", self.decision)?;
        if let Some(msg) = &self.agent_message {
            write!(f, ": {msg}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_response_builders() {
        let approve = Response::approve();
        assert_eq!(approve.exit_code, ExitCode::SUCCESS);
        assert_eq!(approve.decision, Decision::Approve);
        assert!(approve.agent_message.is_none());

        let block = Response::block("Not allowed");
        assert_eq!(block.exit_code, ExitCode::BLOCKING);
        assert_eq!(block.decision, Decision::Block);
        assert_eq!(block.agent_message.as_deref(), Some("Not allowed"));

        let debug = Response::debug_error("Internal error");
        assert_eq!(debug.exit_code, ExitCode::ERROR);
        assert_eq!(debug.decision, Decision::Continue);
        assert!(debug.agent_message.is_none());
        assert_eq!(debug.user_message.as_deref(), Some("Internal error"));
    }

    #[test]
    fn test_fluent_api() {
        let response = Response::approve()
            .with_reason("All checks passed")
            .with_user_message("Debug: validated 3 policies");

        assert_eq!(response.agent_message.as_deref(), Some("All checks passed"));
        assert_eq!(
            response.user_message.as_deref(),
            Some("Debug: validated 3 policies")
        );
    }

    #[test]
    fn test_json_conversion() {
        let approve = Response::approve().with_reason("OK");
        let json = approve.to_json();
        assert_eq!(json["decision"], "approve");
        assert_eq!(json["reason"], "OK");

        let block = Response::block("Denied");
        let json = block.to_json();
        assert_eq!(json["decision"], "block");
        assert_eq!(json["reason"], "Denied");
    }

    #[test]
    fn test_ask_decision() {
        let response = Response::ask("Need user confirmation");
        assert_eq!(response.exit_code, ExitCode::BLOCKING);
        assert_eq!(response.decision, Decision::Ask);
        assert_eq!(
            response.agent_message.as_deref(),
            Some("Need user confirmation")
        );
        assert_eq!(
            response.user_message.as_deref(),
            Some("Need user confirmation")
        );

        let json = response.to_json();
        assert_eq!(json["decision"], "ask");
        assert_eq!(json["reason"], "Need user confirmation");
    }

    #[test]
    fn test_suppress_output_flag() {
        // Test approve with suppressOutput
        let response = Response::approve()
            .with_reason("Auto-approved")
            .with_suppressed_output();
        let json = response.to_json();
        assert_eq!(json["decision"], "approve");
        assert_eq!(json["reason"], "Auto-approved");
        assert_eq!(json["suppressOutput"], true);

        // Test without suppressOutput
        let response = Response::approve().with_reason("Approved");
        let json = response.to_json();
        assert_eq!(json["decision"], "approve");
        assert_eq!(json["reason"], "Approved");
        assert!(json.get("suppressOutput").is_none());
    }
}
