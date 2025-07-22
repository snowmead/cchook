# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Repository Overview

**Claude Code Hook** is a Rust framework for building hooks that integrate with Claude Code's tool execution lifecycle. It provides a type-safe, async-first API for intercepting and controlling tool calls, enabling developers to add custom logic, security controls, or monitoring to Claude Code sessions.

### Project Structure

```
cchook/
└── src/
    ├── lib.rs      # Main library exports and Hook trait definition
    ├── models.rs   # Core data structures (HookInput, HookDecision, etc.)
    ├── response.rs # Fluent response API with exit code semantics
    ├── runner.rs   # Enhanced HookRunner with debug logging support
    ├── debug.rs    # Per-session debug logging infrastructure
    ├── error.rs    # Context-aware error handling with automatic response mapping
    ├── event.rs    # Simplified event types for ergonomic hook API
    └── macros.rs   # Helper macros for common hook patterns
```

## Common Development Commands

### Building
```bash
# Debug build
cargo build

# Release build
cargo build --release

# Build and run tests
cargo test

# Generate documentation
cargo doc --open
```

### Testing
```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_name
```

### Linting and Formatting
```bash
# Format code
cargo fmt

# Check formatting
cargo fmt -- --check

# Run clippy
cargo clippy

# Strict clippy checks
cargo clippy -- -W clippy::all -W clippy::pedantic
```

### Publishing
```bash
# Dry run (check if ready to publish)
cargo publish --dry-run

# Publish to crates.io
cargo publish
```

## Architecture Overview

### Core Components

1. **Hook Trait**: The central abstraction that all hooks must implement
   - `process()`: Handles events with optional debug logging
   - `metadata()`: Provides hook name, version, and description
   - `initialize()`: Optional setup logic
   - `cleanup()`: Optional teardown logic

2. **HookRunner**: Enhanced execution engine with debug support
   - Reads JSON input from stdin
   - Injects debug logger when enabled (via HOOK_DEBUG env var)
   - Manages hook lifecycle
   - Maps responses to appropriate exit codes

3. **Response API**: Fluent builder for hook decisions
   - `Response::approve()`: Allow tool execution (exit 0)
   - `Response::block()`: Block with agent-visible message (exit 2)
   - `Response::debug_error()`: User-only error message (exit 1)
   - Methods for adding reasons, user messages, and output suppression

4. **Debug Logging**: Per-session debug infrastructure
   - Logs written to `~/.claude/hooks/debug/{session_id}.log`
   - Supports text and JSON Lines formats
   - Configurable log rotation and retention
   - Context-aware structured logging

5. **Event System**: Simplified event model
   - `Event`: Contains event kind, tool info, session info, and context
   - `EventKind`: PreTool, PostTool, Notification, Stop, etc.
   - Helper methods for event type checking and data access

6. **Error Handling**: Context-aware error types
   - `HookError`: Maps error kinds to appropriate responses
   - Error kinds: PolicyViolation, Configuration, Internal, etc.
   - Automatic conversion to blocking/debug responses

### Communication Protocol

The framework communicates with Claude Code via JSON over stdin/stdout:

1. **Input**: Receives HookInput as JSON on stdin
2. **Processing**: Hook implementation processes the input
3. **Output**: Sends HookOutput as JSON on stdout

### Exit Code Semantics

- **Exit 0**: Success - tool proceeds normally
- **Exit 1**: Debug error - message shown to user only
- **Exit 2**: Blocking - message shown to agent, tool blocked

## Key Design Principles

- **Type Safety**: Strongly typed interfaces prevent runtime errors
- **Async First**: Built on Tokio for concurrent operations
- **Zero Copy**: Efficient JSON handling with serde
- **Composable**: Hooks can be combined and configured flexibly
- **Testable**: Clear interfaces make hooks easy to test

## Important Considerations

### Performance
- Hooks run synchronously in Claude Code's execution path
- Keep processing fast to avoid slowing down the assistant
- Use async operations for I/O-bound tasks

### Error Handling
- Always handle errors gracefully
- Use the configured ErrorHandler strategy
- Provide meaningful error messages for debugging

### Security
- Validate all inputs before processing
- Be careful with file paths and system commands
- Consider rate limiting for resource-intensive operations

## Creating a New Hook

### Basic Pattern:

```rust
use cchook::{Hook, Event, Response, Metadata, DebugLogger, approve, block_policy};
use async_trait::async_trait;

struct MyHook;

#[async_trait]
impl Hook for MyHook {
    async fn process(&self, event: Event, logger: Option<&DebugLogger>) -> Response {
        // Log if debug enabled
        if let Some(log) = logger {
            log.info("Processing event").await.ok();
        }
        
        // Make decisions based on event
        match event.tool.name.as_str() {
            "dangerous_tool" => block_policy!("Tool not allowed"),
            _ => approve!()
        }
    }
    
    fn metadata(&self) -> Metadata {
        Metadata::new("my-hook")
            .with_description("Example security hook")
    }
}
```

### Using Helper Macros:

```rust
use cchook::{hook, EventKind, approve, block_policy, log_context};

// Quick hook definition
hook!(SecurityHook, |event, logger| async move {
    if let Some(log) = logger {
        log_context!(log, Info, "Tool check", {
            "tool": event.tool.name.clone(),
            "session": event.session.id.clone()
        });
    }
    
    match event.kind {
        EventKind::PreTool { .. } if event.tool.name == "rm" => {
            block_policy!("Deletion not allowed")
        }
        _ => approve!()
    }
});
```

## Integration with Claude Code

Hooks are configured in `~/.claude/settings.json`:

```json
{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": ".*",
        "hooks": [
          {
            "type": "command",
            "command": "/path/to/your-hook"
          }
        ]
      }
    ]
  }
}
```

## Debug Logging

Enable debug logging by setting the `HOOK_DEBUG` environment variable:

```bash
HOOK_DEBUG=1 cargo run --example my_hook
```

Debug logs are written to:
- Text format: `~/.claude/hooks/debug/{session_id}.log`
- JSON format: `~/.claude/hooks/debug/{session_id}.jsonl`

View logs for a session:
```bash
# Text logs
cat ~/.claude/hooks/debug/{session_id}.log

# JSON logs with jq
cat ~/.claude/hooks/debug/{session_id}.jsonl | jq
```


## Dependencies

Core dependencies:
- `tokio`: Async runtime
- `serde`/`serde_json`: JSON serialization
- `async-trait`: Async trait support
- `thiserror`: Error handling with custom types
- `tracing`: Structured logging
- `chrono`: Timestamp handling