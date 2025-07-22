//! Helper macros for ergonomic hook implementation
//!
//! This module provides macros that reduce boilerplate and make
//! hook implementation more intuitive.

/// Quick approval with optional message
///
/// # Examples
///
/// ```rust
/// use cchook::approve;
///
/// // Simple approval
/// let response = approve!();
///
/// // Approval with reason
/// let response = approve!("All security checks passed");
/// ```
#[macro_export]
macro_rules! approve {
    () => {
        $crate::response::Response::approve()
    };
    ($msg:expr) => {
        $crate::response::Response::approve().with_reason($msg)
    };
}

/// Policy-based blocking with formatted message
///
/// # Examples
///
/// ```rust
/// use cchook::block_policy;
///
/// // Simple block
/// let response = block_policy!("Dangerous operation detected");
///
/// // Block with formatting
/// let path = "/etc/passwd";
/// let response = block_policy!("Cannot access {}: permission denied", path);
/// ```
#[macro_export]
macro_rules! block_policy {
    ($($arg:tt)*) => {
        $crate::response::Response::block(format!($($arg)*))
    };
}

/// Debug error with formatted message
///
/// # Examples
///
/// ```rust
/// use cchook::debug_error;
///
/// // Debug error that won't block execution
/// let msg = "missing optional field";
/// let response = debug_error!("Configuration warning: {}", msg);
/// ```
#[macro_export]
macro_rules! debug_error {
    ($($arg:tt)*) => {
        $crate::response::Response::debug_error(format!($($arg)*))
    };
}

/// Log and approve with optional message
///
/// # Examples
///
/// ```rust,ignore
/// use cchook::log_and_approve;
///
/// // Log info and approve
/// let tool_name = "Bash";
/// let response = log_and_approve!(logger, "Processing tool: {}", tool_name);
///
/// // Without logger (no-op)
/// let response = log_and_approve!(None, "Processing tool: {}", tool_name);
/// ```
#[macro_export]
macro_rules! log_and_approve {
    ($logger:expr, $($arg:tt)*) => {
        {
            if let Some(log) = $logger {
                log.info(format!($($arg)*)).await.ok();
            }
            $crate::response::Response::approve()
        }
    };
}

/// Log and block with formatted message
///
/// # Examples
///
/// ```rust,ignore
/// use cchook::log_and_block;
///
/// // Log warning and block
/// let violation = "unauthorized access";
/// let response = log_and_block!(logger, "Security violation: {}", violation);
/// ```
#[macro_export]
macro_rules! log_and_block {
    ($logger:expr, $($arg:tt)*) => {
        {
            let msg = format!($($arg)*);
            if let Some(log) = $logger {
                log.warn(&msg).await.ok();
            }
            $crate::response::Response::block(msg)
        }
    };
}

/// Quick hook implementation macro
///
/// Creates a simple hook struct with a process function.
///
/// # Examples
///
/// ```rust,ignore
/// use cchook::{hook, EventKind, approve, block_policy};
///
/// // Define a simple hook
/// hook!(MyHook, |event, logger| async move {
///     match event.kind {
///         EventKind::PreTool { .. } if event.tool.name == "rm" => {
///             block_policy!("Deletion not allowed")
///         }
///         _ => approve!()
///     }
/// });
///
/// // Use the hook
/// let hook = MyHook;
/// ```
#[macro_export]
macro_rules! hook {
    ($name:ident, $process:expr) => {
        struct $name;

        #[async_trait::async_trait]
        impl $crate::Hook for $name {
            async fn process(
                &self,
                event: $crate::Event,
                logger: Option<&$crate::DebugLogger>,
            ) -> $crate::Response {
                $process(event, logger).await
            }

            fn metadata(&self) -> $crate::Metadata {
                $crate::Metadata::new(stringify!($name))
            }
        }
    };

    // Version with metadata
    ($name:ident, $metadata:expr, $process:expr) => {
        struct $name;

        #[async_trait::async_trait]
        impl $crate::Hook for $name {
            async fn process(
                &self,
                event: $crate::Event,
                logger: Option<&$crate::DebugLogger>,
            ) -> $crate::Response {
                $process(event, logger).await
            }

            fn metadata(&self) -> $crate::Metadata {
                $metadata
            }
        }
    };
}

/// Log with context macro
///
/// Logs a message with structured context data.
///
/// # Examples
///
/// ```rust,ignore
/// use cchook::{log_context, LogLevel};
///
/// # async fn example(logger: &cchook::DebugLogger, event: cchook::Event) {
/// # let elapsed = std::time::Duration::from_millis(100);
/// log_context!(logger, Info, "Tool executed", {
///     "tool": event.tool.name,
///     "duration_ms": elapsed.as_millis(),
///     "success": true
/// });
/// # }
/// ```
#[macro_export]
macro_rules! log_context {
    ($logger:expr, $level:ident, $msg:expr, { $($key:literal : $value:expr),* $(,)? }) => {
        {
            let context = serde_json::json!({
                $($key: $value,)*
            });
            $logger.log_with_context(
                $crate::LogLevel::$level,
                $msg,
                Some(context)
            ).await.ok();
        }
    };
}

/// Pattern matching helper for events
///
/// Simplifies matching on event kinds with destructuring.
///
/// # Examples
///
/// ```rust,ignore
/// use cchook::{match_event, approve};
///
/// # fn example(event: cchook::Event) -> cchook::Response {
/// match_event!(event, {
///     PreTool { params } => {
///         // Handle pre-tool event
///         approve!()
///     },
///     PostTool { result } => {
///         // Handle post-tool event
///         approve!()
///     },
///     _ => approve!()
/// })
/// # }
/// ```
#[macro_export]
macro_rules! match_event {
    ($event:expr, { $($pattern:pat => $body:expr),* $(,)? }) => {
        match &$event.kind {
            $($crate::EventKind::$pattern => $body,)*
        }
    };
}

#[cfg(test)]
mod tests {
    use crate::response::ExitCode;

    #[test]
    fn test_approve_macro() {
        let response = approve!();
        assert_eq!(response.exit_code, ExitCode::SUCCESS);
        assert!(response.agent_message.is_none());

        let response = approve!("Test reason");
        assert_eq!(response.exit_code, ExitCode::SUCCESS);
        assert_eq!(response.agent_message.as_deref(), Some("Test reason"));
    }

    #[test]
    fn test_block_policy_macro() {
        let response = block_policy!("Not allowed");
        assert_eq!(response.exit_code, ExitCode::BLOCKING);
        assert_eq!(response.agent_message.as_deref(), Some("Not allowed"));

        let path = "/etc/passwd";
        let response = block_policy!("Cannot access {}", path);
        assert_eq!(
            response.agent_message.as_deref(),
            Some("Cannot access /etc/passwd")
        );
    }

    #[test]
    fn test_debug_error_macro() {
        let response = debug_error!("Internal issue");
        assert_eq!(response.exit_code, ExitCode::ERROR);
        assert!(response.agent_message.is_none());
        assert_eq!(response.user_message.as_deref(), Some("Internal issue"));
    }
}
