//! Integration tests for system-context-hook

use serde_json::json;
use std::io::Write;
use std::process::{Command, Stdio};
use tempfile::NamedTempFile;

/// Create a mock transcript file
fn create_mock_transcript() -> NamedTempFile {
    let mut file = NamedTempFile::new().unwrap();

    // Write JSONL format entries (one JSON object per line)
    let entries = vec![
        json!({
            "type": "user",
            "message": {
                "role": "user",
                "content": "Hello, Claude! Can you help me with a coding task?"
            },
            "sessionId": "test-session",
            "uuid": "user-1",
            "timestamp": "2024-01-01T10:00:00Z"
        }),
        json!({
            "type": "assistant",
            "message": {
                "role": "assistant",
                "content": "Of course! I'd be happy to help you with your coding task. What would you like to work on?"
            },
            "sessionId": "test-session",
            "uuid": "assistant-1",
            "parentUuid": "user-1",
            "timestamp": "2024-01-01T10:01:00Z"
        }),
        json!({
            "type": "user",
            "message": {
                "role": "user",
                "content": "I need to implement a binary search algorithm in Rust."
            },
            "sessionId": "test-session",
            "uuid": "user-2",
            "parentUuid": "assistant-1",
            "timestamp": "2024-01-01T10:02:00Z"
        }),
    ];

    for entry in entries {
        writeln!(file, "{}", entry).unwrap();
    }

    file
}

/// Create a UserPromptSubmit event
fn create_user_prompt_event(
    session_id: &str,
    transcript_path: &str,
    prompt: &str,
) -> serde_json::Value {
    json!({
        "hook_event_name": "UserPromptSubmit",
        "session_id": session_id,
        "transcript_path": transcript_path,
        "prompt": prompt,
        "cwd": "/Users/test/project"
    })
}

#[test]
fn test_hook_shows_context_on_user_prompt() {
    let transcript = create_mock_transcript();
    let event = create_user_prompt_event(
        "test-session",
        transcript.path().to_str().unwrap(),
        "Help me implement a new feature",
    );

    let mut child = Command::new(env!("CARGO_BIN_EXE_system-context-hook"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to spawn hook");

    let stdin = child.stdin.as_mut().expect("Failed to open stdin");
    stdin.write_all(event.to_string().as_bytes()).unwrap();
    stdin.flush().unwrap();

    let output = child.wait_with_output().expect("Failed to read output");

    // Hook should always approve (exit 0)
    assert_eq!(output.status.code(), Some(0));

    // Should output context information
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("CONTEXT WINDOW EXHAUSTION"));
    assert!(stdout.contains("%"));
    assert!(stdout.contains("Reminder: Use your sub-agents"));
}

#[test]
fn test_hook_monitors_all_events_by_default() {
    let transcript = create_mock_transcript();

    // Test PreToolUse event - should show context since default is "all" events
    let pre_tool_event = json!({
        "hook_event_name": "PreToolUse",
        "session_id": "test-session",
        "transcript_path": transcript.path().to_str().unwrap(),
        "tool_name": "Read",
        "tool_input": {
            "file_path": "/some/file.rs"
        }
    });

    let mut child = Command::new(env!("CARGO_BIN_EXE_system-context-hook"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to spawn hook");

    let stdin = child.stdin.as_mut().expect("Failed to open stdin");
    stdin
        .write_all(pre_tool_event.to_string().as_bytes())
        .unwrap();
    stdin.flush().unwrap();

    let output = child.wait_with_output().expect("Failed to read output");

    // Should approve
    assert_eq!(output.status.code(), Some(0));

    // Should output context information since default is "all" events
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("CONTEXT WINDOW EXHAUSTION"));
    assert!(stdout.contains("%"));
}

#[test]
fn test_hook_with_specific_monitoring() {
    let transcript = create_mock_transcript();

    // Test PreToolUse event with user-prompt monitoring only
    let pre_tool_event = json!({
        "hook_event_name": "PreToolUse",
        "session_id": "test-session",
        "transcript_path": transcript.path().to_str().unwrap(),
        "tool_name": "Read",
        "tool_input": {
            "file_path": "/some/file.rs"
        }
    });

    let mut child = Command::new(env!("CARGO_BIN_EXE_system-context-hook"))
        .arg("--monitor-events")
        .arg("user-prompt")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to spawn hook");

    let stdin = child.stdin.as_mut().expect("Failed to open stdin");
    stdin
        .write_all(pre_tool_event.to_string().as_bytes())
        .unwrap();
    stdin.flush().unwrap();

    let output = child.wait_with_output().expect("Failed to read output");

    // Should approve
    assert_eq!(output.status.code(), Some(0));

    // Should not output context information (user-prompt monitoring only)
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.contains("[Context:"));
}

#[test]
fn test_json_output_format() {
    let transcript = create_mock_transcript();
    let event = create_user_prompt_event(
        "test-session",
        transcript.path().to_str().unwrap(),
        "Tell me about this code",
    );

    let mut child = Command::new(env!("CARGO_BIN_EXE_system-context-hook"))
        .arg("--format")
        .arg("json")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to spawn hook");

    let stdin = child.stdin.as_mut().expect("Failed to open stdin");
    stdin.write_all(event.to_string().as_bytes()).unwrap();
    stdin.flush().unwrap();

    let output = child.wait_with_output().expect("Failed to read output");

    assert_eq!(output.status.code(), Some(0));

    let stdout = String::from_utf8_lossy(&output.stdout);

    // The hook outputs to stdout, but HookRunner also outputs the decision JSON
    // We need to find our JSON output
    let lines: Vec<&str> = stdout.lines().collect();

    // Find the context JSON line (starts with {)
    let context_json_line = lines
        .iter()
        .find(|line| line.trim_start().starts_with('{') && line.contains("tokens_used"))
        .expect("Could not find context JSON in output");

    let parsed: serde_json::Value =
        serde_json::from_str(context_json_line).expect("Invalid JSON output");

    // Check JSON structure
    assert!(parsed["tokens_used"].is_number());
    assert!(parsed["tokens_remaining"].is_number());
    assert!(parsed["window_size"].is_number());
    assert!(parsed["percentage_used"].is_number());
    assert!(parsed["percentage_remaining"].is_number());
}

#[test]
fn test_disabled_hook() {
    let transcript = create_mock_transcript();
    let event = create_user_prompt_event(
        "test-session",
        transcript.path().to_str().unwrap(),
        "Tell me about this code",
    );

    let mut child = Command::new(env!("CARGO_BIN_EXE_system-context-hook"))
        .arg("--disabled")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to spawn hook");

    let stdin = child.stdin.as_mut().expect("Failed to open stdin");
    stdin.write_all(event.to_string().as_bytes()).unwrap();
    stdin.flush().unwrap();

    let output = child.wait_with_output().expect("Failed to read output");

    // Should approve
    assert_eq!(output.status.code(), Some(0));

    // Should output only the approval decision
    let stdout = String::from_utf8_lossy(&output.stdout);
    let response: serde_json::Value = serde_json::from_str(&stdout).expect("Invalid JSON");
    assert_eq!(response["decision"], "approve");
}

#[test]
fn test_post_tool_event_not_monitored() {
    let transcript = create_mock_transcript();

    // Test PostToolUse event - should NOT show context since we removed PostTool support
    let post_tool_event = json!({
        "hook_event_name": "PostToolUse",
        "session_id": "test-session",
        "transcript_path": transcript.path().to_str().unwrap(),
        "tool_name": "Write",
        "tool_input": {
            "file_path": "/tmp/test.txt",
            "content": "Hello, World!"
        },
        "tool_response": {
            "output": "File created successfully",
            "exit_code": 0
        }
    });

    let mut child = Command::new(env!("CARGO_BIN_EXE_system-context-hook"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Failed to spawn hook");

    let stdin = child.stdin.as_mut().expect("Failed to open stdin");
    stdin
        .write_all(post_tool_event.to_string().as_bytes())
        .unwrap();
    stdin.flush().unwrap();

    let output = child.wait_with_output().expect("Failed to read output");

    // Should approve
    assert_eq!(output.status.code(), Some(0));

    // Should NOT output context information (PostTool no longer supported)
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.contains("[Context:"));
    assert!(!stdout.contains("% used"));
}
