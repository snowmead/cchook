//! JSONL logger for writing hook events to file

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::Serialize;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Logger that writes events to JSONL files
pub struct JsonlLogger {
    file_path: PathBuf,
    pretty: bool,
}

/// Log entry wrapper that adds metadata to events
#[derive(Serialize)]
struct LogEntry<T> {
    /// ISO 8601 timestamp
    timestamp: DateTime<Utc>,
    /// Session ID from Claude Code
    session_id: String,
    /// Type of event (PreToolUse, PostToolUse, etc.)
    event_type: String,
    /// The actual event data
    #[serde(flatten)]
    data: T,
}

impl JsonlLogger {
    /// Create a new logger for a specific session
    pub fn new(session_id: &str, output_dir: &Path, pretty: bool) -> Result<Self> {
        // Create session-specific directory
        let session_dir = output_dir.join(session_id);
        fs::create_dir_all(&session_dir)
            .with_context(|| format!("Failed to create session directory: {session_dir:?}"))?;

        // Log file path
        let file_path = session_dir.join("hook-stream.jsonl");

        Ok(Self { file_path, pretty })
    }

    /// Log an event to the JSONL file
    pub fn log_event<T: Serialize>(
        &self,
        session_id: &str,
        event_type: &str,
        data: T,
    ) -> Result<()> {
        // Create log entry with metadata
        let entry = LogEntry {
            timestamp: Utc::now(),
            session_id: session_id.to_string(),
            event_type: event_type.to_string(),
            data,
        };

        // Open file in append mode
        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file_path)
            .with_context(|| format!("Failed to open log file: {:?}", self.file_path))?;

        // Write JSON line
        if self.pretty {
            // Pretty print with indentation
            let json = serde_json::to_string_pretty(&entry)
                .context("Failed to serialize event to JSON")?;
            writeln!(file, "{json}")?;
        } else {
            // Single line JSON
            serde_json::to_writer(&mut file, &entry).context("Failed to write event to file")?;
            writeln!(file)?;
        }

        // Ensure data is written to disk
        file.sync_all().context("Failed to sync log file to disk")?;

        Ok(())
    }

    /// Get the path to the log file
    pub fn file_path(&self) -> &Path {
        &self.file_path
    }
}
