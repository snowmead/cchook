//! Environment variable utilities for hooks
//!
//! This module provides centralized access to environment variables
//! commonly used by Claude Code hooks.

use std::env;

/// Environment variable utilities
pub struct Environment;

impl Environment {
    /// Get the Claude project directory
    ///
    /// This is the directory where Claude Code is operating,
    /// which may be different from the current working directory.
    pub fn claude_project_dir() -> Option<String> {
        env::var("CLAUDE_PROJECT_DIR").ok()
    }

    /// Get the Claude session ID
    ///
    /// Unique identifier for the current Claude Code session.
    pub fn claude_session_id() -> Option<String> {
        env::var("CLAUDE_SESSION_ID").ok()
    }

    /// Check if debug logging is enabled
    ///
    /// Returns true if either HOOK_DEBUG or ARGUS_DEBUG is set.
    pub fn debug_enabled() -> bool {
        env::var("HOOK_DEBUG").is_ok() || env::var("ARGUS_DEBUG").is_ok()
    }

    /// Get the home directory
    pub fn home_dir() -> Option<String> {
        env::var("HOME").ok()
    }

    /// Get the hook debug log directory
    ///
    /// Returns the directory where debug logs should be written.
    /// Defaults to ~/.claude/hooks/debug if HOME is set.
    pub fn debug_log_dir() -> Option<String> {
        Self::home_dir().map(|home| format!("{home}/.claude/hooks/debug"))
    }

    /// Get a custom environment variable
    ///
    /// Convenience method for accessing any environment variable.
    pub fn get(key: &str) -> Option<String> {
        env::var(key).ok()
    }

    /// Get an environment variable with a default value
    ///
    /// Returns the environment variable value if set, otherwise returns the default.
    pub fn get_or(key: &str, default: &str) -> String {
        env::var(key).unwrap_or_else(|_| default.to_string())
    }

    /// Check if an environment variable is set
    ///
    /// Returns true if the variable exists, regardless of its value.
    pub fn has(key: &str) -> bool {
        env::var(key).is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;

    #[test]
    fn test_claude_project_dir() {
        // Test when not set
        env::remove_var("CLAUDE_PROJECT_DIR");
        assert!(Environment::claude_project_dir().is_none());

        // Test when set
        env::set_var("CLAUDE_PROJECT_DIR", "/test/project");
        assert_eq!(
            Environment::claude_project_dir(),
            Some("/test/project".to_string())
        );
        env::remove_var("CLAUDE_PROJECT_DIR");
    }

    #[test]
    fn test_debug_enabled() {
        // Clean state
        env::remove_var("HOOK_DEBUG");
        env::remove_var("ARGUS_DEBUG");
        assert!(!Environment::debug_enabled());

        // Test HOOK_DEBUG
        env::set_var("HOOK_DEBUG", "1");
        assert!(Environment::debug_enabled());
        env::remove_var("HOOK_DEBUG");

        // Test ARGUS_DEBUG
        env::set_var("ARGUS_DEBUG", "1");
        assert!(Environment::debug_enabled());
        env::remove_var("ARGUS_DEBUG");
    }

    #[test]
    fn test_get_methods() {
        env::set_var("TEST_VAR", "test_value");

        // Test get
        assert_eq!(Environment::get("TEST_VAR"), Some("test_value".to_string()));
        assert_eq!(Environment::get("NONEXISTENT_VAR"), None);

        // Test get_or
        assert_eq!(Environment::get_or("TEST_VAR", "default"), "test_value");
        assert_eq!(Environment::get_or("NONEXISTENT_VAR", "default"), "default");

        // Test has
        assert!(Environment::has("TEST_VAR"));
        assert!(!Environment::has("NONEXISTENT_VAR"));

        env::remove_var("TEST_VAR");
    }

    #[test]
    fn test_debug_log_dir() {
        // Test when HOME is not set
        env::remove_var("HOME");
        assert!(Environment::debug_log_dir().is_none());

        // Test when HOME is set
        env::set_var("HOME", "/home/testuser");
        assert_eq!(
            Environment::debug_log_dir(),
            Some("/home/testuser/.claude/hooks/debug".to_string())
        );
        env::remove_var("HOME");
    }
}
