//! Debug infrastructure for per-session logging
//!
//! This module provides a logger that writes debug information to session-specific
//! log files, allowing hook developers to trace execution and debug issues.

use crate::env::Environment;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::Mutex;

/// Log levels for debug messages
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum LogLevel {
    Debug,
    Info,
    Warn,
    Error,
}

impl std::fmt::Display for LogLevel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LogLevel::Debug => write!(f, "DEBUG"),
            LogLevel::Info => write!(f, "INFO"),
            LogLevel::Warn => write!(f, "WARN"),
            LogLevel::Error => write!(f, "ERROR"),
        }
    }
}

/// Format for debug logs
#[derive(Debug, Clone, Copy)]
pub enum DebugFormat {
    /// Human-readable text format
    Text,
    /// JSON Lines format for structured logging
    JsonLines,
    /// Both formats simultaneously
    Both,
}

/// Configuration for debug logging
#[derive(Debug, Clone)]
pub struct DebugConfig {
    /// Base directory for log files
    pub log_dir: PathBuf,
    /// Maximum size per log file before rotation (in bytes)
    pub max_size: u64,
    /// Log format to use
    pub format: DebugFormat,
    /// Number of old log files to keep
    pub max_files: usize,
}

impl Default for DebugConfig {
    fn default() -> Self {
        let log_dir = Environment::debug_log_dir()
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("/tmp/.claude/hooks/debug"));

        Self {
            log_dir,
            max_size: 10 * 1024 * 1024, // 10MB
            format: DebugFormat::Both,
            max_files: 5,
        }
    }
}

/// Structured log entry
#[derive(Debug, Serialize, Deserialize)]
pub struct LogEntry {
    pub timestamp: DateTime<Utc>,
    pub level: LogLevel,
    pub hook_name: String,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<serde_json::Value>,
}

/// Debug logger for hooks
pub struct DebugLogger {
    session_id: String,
    hook_name: String,
    config: DebugConfig,
    text_file: Arc<Mutex<Option<fs::File>>>,
    json_file: Arc<Mutex<Option<fs::File>>>,
}

impl DebugLogger {
    /// Create a new logger for a session
    pub fn new(session_id: String, hook_name: String, config: DebugConfig) -> io::Result<Self> {
        // Ensure log directory exists
        fs::create_dir_all(&config.log_dir)?;

        let logger = Self {
            session_id,
            hook_name,
            config,
            text_file: Arc::new(Mutex::new(None)),
            json_file: Arc::new(Mutex::new(None)),
        };

        Ok(logger)
    }

    /// Initialize log files (lazy initialization)
    async fn ensure_files(&self) -> io::Result<()> {
        let needs_text = matches!(self.config.format, DebugFormat::Text | DebugFormat::Both);
        let needs_json = matches!(
            self.config.format,
            DebugFormat::JsonLines | DebugFormat::Both
        );

        if needs_text {
            let mut text_guard = self.text_file.lock().await;
            if text_guard.is_none() {
                let path = self.config.log_dir.join(format!("{}.log", self.session_id));
                let file = OpenOptions::new().create(true).append(true).open(&path)?;
                *text_guard = Some(file);
            }
        }

        if needs_json {
            let mut json_guard = self.json_file.lock().await;
            if json_guard.is_none() {
                let path = self
                    .config
                    .log_dir
                    .join(format!("{}.jsonl", self.session_id));
                let file = OpenOptions::new().create(true).append(true).open(&path)?;
                *json_guard = Some(file);
            }
        }

        Ok(())
    }

    /// Log a message at the specified level
    pub async fn log(&self, level: LogLevel, message: impl Into<String>) -> io::Result<()> {
        self.log_with_context(level, message, None::<serde_json::Value>)
            .await
    }

    /// Log a message with structured context
    pub async fn log_with_context<T: Serialize>(
        &self,
        level: LogLevel,
        message: impl Into<String>,
        context: Option<T>,
    ) -> io::Result<()> {
        self.ensure_files().await?;

        let entry = LogEntry {
            timestamp: Utc::now(),
            level,
            hook_name: self.hook_name.clone(),
            message: message.into(),
            context: context.and_then(|c| serde_json::to_value(c).ok()),
        };

        // Write text format
        if matches!(self.config.format, DebugFormat::Text | DebugFormat::Both) {
            if let Some(file) = &mut *self.text_file.lock().await {
                writeln!(
                    file,
                    "[{}] {} [{}] {}",
                    entry.timestamp.format("%Y-%m-%d %H:%M:%S%.3f"),
                    entry.level,
                    entry.hook_name,
                    entry.message
                )?;
                if let Some(ctx) = &entry.context {
                    writeln!(file, "  Context: {}", serde_json::to_string_pretty(ctx)?)?;
                }
                file.flush()?;
            }
        }

        // Write JSON format
        if matches!(
            self.config.format,
            DebugFormat::JsonLines | DebugFormat::Both
        ) {
            if let Some(file) = &mut *self.json_file.lock().await {
                writeln!(file, "{}", serde_json::to_string(&entry)?)?;
                file.flush()?;
            }
        }

        // Check for rotation
        self.rotate_if_needed().await?;

        Ok(())
    }

    /// Convenience methods for different log levels
    pub async fn debug(&self, message: impl Into<String>) -> io::Result<()> {
        self.log(LogLevel::Debug, message).await
    }

    pub async fn info(&self, message: impl Into<String>) -> io::Result<()> {
        self.log(LogLevel::Info, message).await
    }

    pub async fn warn(&self, message: impl Into<String>) -> io::Result<()> {
        self.log(LogLevel::Warn, message).await
    }

    pub async fn error(&self, message: impl Into<String>) -> io::Result<()> {
        self.log(LogLevel::Error, message).await
    }

    /// Rotate log files if they exceed max size
    async fn rotate_if_needed(&self) -> io::Result<()> {
        let text_path = self.config.log_dir.join(format!("{}.log", self.session_id));
        let json_path = self
            .config
            .log_dir
            .join(format!("{}.jsonl", self.session_id));

        // Check text file
        if text_path.exists() {
            let metadata = fs::metadata(&text_path)?;
            if metadata.len() > self.config.max_size {
                self.rotate_file(&text_path).await?;
            }
        }

        // Check JSON file
        if json_path.exists() {
            let metadata = fs::metadata(&json_path)?;
            if metadata.len() > self.config.max_size {
                self.rotate_file(&json_path).await?;
            }
        }

        Ok(())
    }

    /// Rotate a single log file
    async fn rotate_file(&self, path: &Path) -> io::Result<()> {
        // Close current file
        let is_text = path.extension().is_some_and(|ext| ext == "log");
        if is_text {
            *self.text_file.lock().await = None;
        } else {
            *self.json_file.lock().await = None;
        }

        // Rotate files
        for i in (1..self.config.max_files).rev() {
            let old = path.with_extension(format!(
                "{}.{}",
                path.extension().unwrap_or_default().to_str().unwrap_or(""),
                i
            ));
            let new = path.with_extension(format!(
                "{}.{}",
                path.extension().unwrap_or_default().to_str().unwrap_or(""),
                i + 1
            ));
            if old.exists() {
                fs::rename(&old, &new)?;
            }
        }

        // Move current to .1
        let backup = path.with_extension(format!(
            "{}.1",
            path.extension().unwrap_or_default().to_str().unwrap_or("")
        ));
        fs::rename(path, backup)?;

        Ok(())
    }
}

/// Helper to view logs for a session
pub fn view_session_logs(session_id: &str, format: DebugFormat) -> io::Result<String> {
    let config = DebugConfig::default();
    let mut output = String::new();

    if matches!(format, DebugFormat::Text | DebugFormat::Both) {
        let path = config.log_dir.join(format!("{session_id}.log"));
        if path.exists() {
            output.push_str("=== Text Log ===\n");
            output.push_str(&fs::read_to_string(path)?);
            output.push('\n');
        }
    }

    if matches!(format, DebugFormat::JsonLines | DebugFormat::Both) {
        let path = config.log_dir.join(format!("{session_id}.jsonl"));
        if path.exists() {
            output.push_str("=== JSON Log ===\n");
            let content = fs::read_to_string(path)?;
            for line in content.lines() {
                if let Ok(entry) = serde_json::from_str::<LogEntry>(line) {
                    output.push_str(&format!(
                        "[{}] {} [{}] {}\n",
                        entry.timestamp.format("%Y-%m-%d %H:%M:%S"),
                        entry.level,
                        entry.hook_name,
                        entry.message
                    ));
                    if let Some(ctx) = entry.context {
                        output.push_str(&format!("  Context: {ctx:?}\n"));
                    }
                }
            }
        }
    }

    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_logger_creation() {
        let temp_dir = TempDir::new().unwrap();
        let config = DebugConfig {
            log_dir: temp_dir.path().to_path_buf(),
            ..Default::default()
        };

        let logger =
            DebugLogger::new("test-session".to_string(), "test-hook".to_string(), config).unwrap();

        logger.info("Test message").await.unwrap();

        // Check files were created
        let text_path = temp_dir.path().join("test-session.log");
        let json_path = temp_dir.path().join("test-session.jsonl");

        assert!(text_path.exists());
        assert!(json_path.exists());
    }

    #[tokio::test]
    async fn test_log_levels() {
        let temp_dir = TempDir::new().unwrap();
        let config = DebugConfig {
            log_dir: temp_dir.path().to_path_buf(),
            format: DebugFormat::JsonLines,
            ..Default::default()
        };

        let logger =
            DebugLogger::new("test-levels".to_string(), "test-hook".to_string(), config).unwrap();

        logger.debug("Debug message").await.unwrap();
        logger.info("Info message").await.unwrap();
        logger.warn("Warning message").await.unwrap();
        logger.error("Error message").await.unwrap();

        let json_path = temp_dir.path().join("test-levels.jsonl");
        let content = fs::read_to_string(json_path).unwrap();
        let lines: Vec<&str> = content.lines().collect();

        assert_eq!(lines.len(), 4);
        assert!(lines[0].contains("DEBUG"));
        assert!(lines[1].contains("INFO"));
        assert!(lines[2].contains("WARN"));
        assert!(lines[3].contains("ERROR"));
    }
}
