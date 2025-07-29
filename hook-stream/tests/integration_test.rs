//! Integration tests for hook-stream

use cchook::{Event, EventKind, Hook, SessionInfo, ToolInfo, ToolName};
use hook_stream::hook::HookStream;
use serde_json::Value;
use std::fs;
use tempfile::TempDir;

#[tokio::test]
async fn test_jsonl_logging_pre_tool() {
    // Create temporary directory
    let temp_dir = TempDir::new().unwrap();
    let session_id = "test-session-123";

    // Create hook instance
    let hook = HookStream::new(temp_dir.path().to_path_buf(), false);

    // Create a PreTool event
    let event = Event {
        kind: EventKind::PreTool {
            params: serde_json::json!({
                "command": "ls -la"
            }),
        },
        tool: Some(ToolInfo {
            name: ToolName::Bash,
            params: serde_json::json!({
                "command": "ls -la"
            }),
        }),
        session: SessionInfo {
            id: session_id.to_string(),
            transcript_path: "/tmp/transcript.txt".to_string(),
        },
        context: Default::default(),
    };

    // Process the event (always approves)
    let _response = hook.process(event, None).await;

    // Check that log file was created
    let log_file = temp_dir.path().join(session_id).join("hook-stream.jsonl");
    assert!(log_file.exists());

    // Read and parse the log
    let content = fs::read_to_string(&log_file).unwrap();
    let lines: Vec<&str> = content.trim().split('\n').collect();
    assert_eq!(lines.len(), 1);

    // Parse JSON line
    let log_entry: Value = serde_json::from_str(lines[0]).unwrap();
    assert_eq!(log_entry["session_id"], session_id);
    assert_eq!(log_entry["event_type"], "PreToolUse");
    assert!(log_entry["timestamp"].is_string());
}

#[tokio::test]
async fn test_jsonl_logging_multiple_events() {
    // Create temporary directory
    let temp_dir = TempDir::new().unwrap();
    let session_id = "test-session-456";

    // Create hook instance
    let hook = HookStream::new(temp_dir.path().to_path_buf(), false);

    // Test different event types
    let events = vec![
        // UserPromptSubmit
        Event {
            kind: EventKind::UserPromptSubmit {
                prompt: "Hello, Claude!".to_string(),
                cwd: "/home/user".to_string(),
                additional_context: None,
            },
            tool: None,
            session: SessionInfo {
                id: session_id.to_string(),
                transcript_path: "/tmp/transcript.txt".to_string(),
            },
            context: Default::default(),
        },
        // PreTool
        Event {
            kind: EventKind::PreTool {
                params: serde_json::json!({"path": "/tmp"}),
            },
            tool: Some(ToolInfo {
                name: ToolName::Read,
                params: serde_json::json!({"path": "/tmp"}),
            }),
            session: SessionInfo {
                id: session_id.to_string(),
                transcript_path: "/tmp/transcript.txt".to_string(),
            },
            context: Default::default(),
        },
        // PostTool
        Event {
            kind: EventKind::PostTool {
                result: serde_json::json!({"output": "Success"}),
            },
            tool: Some(ToolInfo {
                name: ToolName::Read,
                params: serde_json::json!({"path": "/tmp"}),
            }),
            session: SessionInfo {
                id: session_id.to_string(),
                transcript_path: "/tmp/transcript.txt".to_string(),
            },
            context: Default::default(),
        },
    ];

    // Process all events
    for event in events {
        let _response = hook.process(event, None).await;
    }

    // Check log file
    let log_file = temp_dir.path().join(session_id).join("hook-stream.jsonl");
    let content = fs::read_to_string(&log_file).unwrap();
    let lines: Vec<&str> = content.trim().split('\n').collect();
    assert_eq!(lines.len(), 3);

    // Verify event types
    let event_types: Vec<String> = lines
        .iter()
        .map(|line| {
            let entry: Value = serde_json::from_str(line).unwrap();
            entry["event_type"].as_str().unwrap().to_string()
        })
        .collect();

    assert_eq!(
        event_types,
        vec!["UserPromptSubmit", "PreToolUse", "PostToolUse"]
    );
}

#[tokio::test]
async fn test_pretty_print_format() {
    // Create temporary directory
    let temp_dir = TempDir::new().unwrap();
    let session_id = "test-session-789";

    // Create hook instance with pretty print enabled
    let hook = HookStream::new(temp_dir.path().to_path_buf(), true);

    // Create event
    let event = Event {
        kind: EventKind::Notification {
            message: "Test notification".to_string(),
        },
        tool: None,
        session: SessionInfo {
            id: session_id.to_string(),
            transcript_path: "/tmp/transcript.txt".to_string(),
        },
        context: Default::default(),
    };

    // Process event (always approves)
    let _response = hook.process(event, None).await;

    // Check that output is pretty printed
    let log_file = temp_dir.path().join(session_id).join("hook-stream.jsonl");
    let content = fs::read_to_string(&log_file).unwrap();

    // Pretty printed JSON should have multiple lines
    assert!(content.contains('\n'));
    assert!(content.contains("  ")); // Indentation
}
