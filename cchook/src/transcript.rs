//! Transcript parsing utilities for Claude Code JSONL format
//!
//! This module provides common functionality for parsing Claude Code conversation
//! transcripts in JSONL format. Multiple hooks need to parse these transcripts,
//! so this centralizes the logic in the cchook library.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

/// A single entry in the Claude Code JSONL transcript
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptEntry {
    /// Type of entry (user, assistant, system, summary, etc.)
    #[serde(rename = "type")]
    pub entry_type: String,
    /// The message object (if present)
    pub message: Option<TranscriptMessage>,
    /// Session ID
    #[serde(rename = "sessionId")]
    pub session_id: Option<String>,
    /// UUID of this entry
    pub uuid: Option<String>,
    /// Parent UUID (for threading)
    #[serde(rename = "parentUuid")]
    pub parent_uuid: Option<String>,
    /// Timestamp
    pub timestamp: Option<String>,
    /// Summary text (for summary entries)
    pub summary: Option<String>,
    /// Leaf UUID (for summary entries)
    #[serde(rename = "leafUuid")]
    pub leaf_uuid: Option<String>,
    /// Whether this is a sidechain entry
    #[serde(rename = "isSidechain")]
    pub is_sidechain: Option<bool>,
    /// User type (external, internal, etc.)
    #[serde(rename = "userType")]
    pub user_type: Option<String>,
    /// Current working directory
    pub cwd: Option<String>,
    /// Claude Code version
    pub version: Option<String>,
    /// Git branch
    #[serde(rename = "gitBranch")]
    pub git_branch: Option<String>,
    /// Whether this is a meta message
    #[serde(rename = "isMeta")]
    pub is_meta: Option<bool>,
    /// Additional fields
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// Message within a transcript entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptMessage {
    /// Message role (user, assistant, system)
    pub role: String,
    /// Message content (can be string or array)
    pub content: serde_json::Value,
    /// Additional message fields
    #[serde(flatten)]
    pub extra: HashMap<String, serde_json::Value>,
}

/// Simplified message for API consumption
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    /// Message role
    pub role: String,
    /// Message content as text
    pub content: String,
}

/// Parse JSONL transcript file into structured entries
pub async fn parse_transcript(
    path: &Path,
) -> Result<Vec<TranscriptEntry>, Box<dyn std::error::Error + Send + Sync>> {
    let contents = tokio::fs::read_to_string(path).await?;
    parse_transcript_from_string(&contents)
}

/// Parse JSONL transcript from string content
pub fn parse_transcript_from_string(
    contents: &str,
) -> Result<Vec<TranscriptEntry>, Box<dyn std::error::Error + Send + Sync>> {
    let mut entries = Vec::new();

    for (line_num, line) in contents.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        match serde_json::from_str::<TranscriptEntry>(line) {
            Ok(entry) => entries.push(entry),
            Err(e) => {
                // Log the error but continue parsing other lines
                eprintln!("Warning: Failed to parse line {}: {}", line_num + 1, e);
                continue;
            }
        }
    }

    Ok(entries)
}

/// Extract messages from transcript entries for API consumption
pub fn extract_messages(entries: &[TranscriptEntry]) -> Vec<Message> {
    let mut messages = Vec::new();

    for entry in entries {
        if let Some(ref message) = entry.message {
            let content = extract_text_content(&message.content);
            if !content.is_empty() {
                messages.push(Message {
                    role: message.role.clone(),
                    content,
                });
            }
        }
    }

    messages
}

/// Extract text content from message content (handles both string and array formats)
pub fn extract_text_content(content: &serde_json::Value) -> String {
    match content {
        // Handle string content
        serde_json::Value::String(s) => s.clone(),
        // Handle array content (Claude format)
        serde_json::Value::Array(arr) => arr
            .iter()
            .filter_map(|item| {
                if let Some(obj) = item.as_object() {
                    if let Some(text) = obj.get("text").and_then(|t| t.as_str()) {
                        Some(text.to_string())
                    } else {
                        None
                    }
                } else {
                    None
                }
            })
            .collect::<Vec<_>>()
            .join("\n"),
        _ => String::new(),
    }
}

/// Parse transcript and return messages directly (convenience function)
pub async fn parse_messages(
    path: &Path,
) -> Result<Vec<Message>, Box<dyn std::error::Error + Send + Sync>> {
    let entries = parse_transcript(path).await?;
    Ok(extract_messages(&entries))
}

/// Parse transcript from string and return messages directly (convenience function)
pub fn parse_messages_from_string(
    contents: &str,
) -> Result<Vec<Message>, Box<dyn std::error::Error + Send + Sync>> {
    let entries = parse_transcript_from_string(contents)?;
    Ok(extract_messages(&entries))
}

/// Filter entries by type (user, assistant, system, etc.)
pub fn filter_by_type<'a>(
    entries: &'a [TranscriptEntry],
    entry_type: &str,
) -> Vec<&'a TranscriptEntry> {
    entries
        .iter()
        .filter(|entry| entry.entry_type == entry_type)
        .collect()
}

/// Get conversation summary if present in transcript
pub fn get_summary(entries: &[TranscriptEntry]) -> Option<String> {
    entries
        .iter()
        .find(|entry| entry.entry_type == "summary")
        .and_then(|entry| entry.summary.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_jsonl_line() {
        let line = r#"{"type":"user","message":{"role":"user","content":"Hello"},"sessionId":"test","uuid":"123","timestamp":"2024-01-01T00:00:00Z"}"#;

        let entry: TranscriptEntry = serde_json::from_str(line).unwrap();
        assert_eq!(entry.entry_type, "user");
        assert!(entry.message.is_some());
        assert_eq!(entry.session_id, Some("test".to_string()));
    }

    #[test]
    fn test_extract_text_content_string() {
        let content = serde_json::json!("Hello world");
        let text = extract_text_content(&content);
        assert_eq!(text, "Hello world");
    }

    #[test]
    fn test_extract_text_content_array() {
        let content = serde_json::json!([
            {"type": "text", "text": "Hello"},
            {"type": "text", "text": "world"}
        ]);
        let text = extract_text_content(&content);
        assert_eq!(text, "Hello\nworld");
    }

    #[test]
    fn test_parse_transcript_from_string() {
        let jsonl = r#"{"type":"user","message":{"role":"user","content":"Hello"},"sessionId":"test"}
{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"Hi there"}]},"sessionId":"test"}"#;

        let entries = parse_transcript_from_string(jsonl).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].entry_type, "user");
        assert_eq!(entries[1].entry_type, "assistant");
    }

    #[test]
    fn test_extract_messages() {
        let jsonl = r#"{"type":"user","message":{"role":"user","content":"Hello"},"sessionId":"test"}
{"type":"assistant","message":{"role":"assistant","content":[{"type":"text","text":"Hi there"}]},"sessionId":"test"}"#;

        let entries = parse_transcript_from_string(jsonl).unwrap();
        let messages = extract_messages(&entries);

        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].role, "user");
        assert_eq!(messages[0].content, "Hello");
        assert_eq!(messages[1].role, "assistant");
        assert_eq!(messages[1].content, "Hi there");
    }

    #[test]
    fn test_filter_by_type() {
        let jsonl = r#"{"type":"user","message":{"role":"user","content":"Hello"},"sessionId":"test"}
{"type":"assistant","message":{"role":"assistant","content":"Hi"},"sessionId":"test"}
{"type":"summary","summary":"Test conversation","sessionId":"test"}"#;

        let entries = parse_transcript_from_string(jsonl).unwrap();
        let user_entries = filter_by_type(&entries, "user");
        let summary_entries = filter_by_type(&entries, "summary");

        assert_eq!(user_entries.len(), 1);
        assert_eq!(summary_entries.len(), 1);
    }

    #[test]
    fn test_get_summary() {
        let jsonl = r#"{"type":"summary","summary":"This is a test conversation","sessionId":"test"}
{"type":"user","message":{"role":"user","content":"Hello"},"sessionId":"test"}"#;

        let entries = parse_transcript_from_string(jsonl).unwrap();
        let summary = get_summary(&entries);

        assert_eq!(summary, Some("This is a test conversation".to_string()));
    }
}
