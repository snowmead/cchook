# Claude Code Hook Framework

A Rust framework for building hooks that integrate with Claude Code's tool execution lifecycle.

## Overview

This framework provides a simple, type-safe way to create hooks that can:

- Intercept tool calls before execution (PreToolUse)
- Process results after execution (PostToolUse)
- Handle notifications and lifecycle events
- Debug hook behavior with per-session logging
- Use fluent APIs and helper macros for common patterns

## Quick Start

Add this to your `Cargo.toml`:

```toml
[dependencies]
cchook = "0.1"
async-trait = "0.1"
tokio = { version = "1", features = ["full"] }
```

Create a simple hook:

```rust
use cchook::{Hook, Event, Response, HookRunner, Metadata, DebugLogger, approve, block_policy};
use async_trait::async_trait;

struct MyHook;

#[async_trait]
impl Hook for MyHook {
    async fn process(&self, event: Event, logger: Option<&DebugLogger>) -> Response {
        // Log if debug mode is enabled
        if let Some(log) = logger {
            log.info(format!("Tool {} called", event.tool.name)).await.ok();
        }
        
        // Block dangerous tools
        if event.tool.name == "rm" && event.is_pre_tool() {
            return block_policy!("Deletion commands are not allowed");
        }
        
        approve!()
    }

    fn metadata(&self) -> Metadata {
        Metadata::new("my-hook")
            .with_description("Example security hook")
    }
}

#[tokio::main]
async fn main() {
    let hook = MyHook;
    HookRunner::new(hook).run().await;
}
```

## Core Concepts

### Hook Trait

The `Hook` trait is the core abstraction:

```rust
#[async_trait]
pub trait Hook: Send + Sync {
    /// Process an event with optional debug logging
    async fn process(&self, event: Event, logger: Option<&DebugLogger>) -> Response;
    
    /// Hook metadata
    fn metadata(&self) -> Metadata;
    
    /// Optional initialization
    async fn initialize(&self) -> Result<()> { Ok(()) }
    
    /// Optional cleanup
    async fn cleanup(&self) -> Result<()> { Ok(()) }
}
```

### Response Types

The framework provides a fluent API for building responses:

- `Response::approve()` - Allow tool execution (exit 0)
- `Response::block(msg)` - Block with agent-visible message (exit 2)
- `Response::debug_error(msg)` - User-only error message (exit 1)

Additional methods:
- `.with_reason(msg)` - Add explanation for decision
- `.with_user_message(msg)` - Add debug info for user
- `.with_suppressed_output()` - Hide tool output

### Exit Code Semantics

- **Exit 0**: Tool proceeds normally
- **Exit 2**: Tool blocked, stderr shown to agent
- **Exit 1**: Debug error, stderr shown to user only

### Configuration

Use `HookRunnerBuilder` for advanced configuration:

```rust
use cchook::{HookRunnerBuilder, DebugConfig};

HookRunnerBuilder::new(hook)
    .with_debug(true)
    .with_debug_config(DebugConfig {
        log_dir: PathBuf::from("/custom/log/dir"),
        format: DebugFormat::Both,
        ..Default::default()
    })
    .build()
    .run()
    .await;
```

### Helper Macros

The framework provides convenient macros:

```rust
use cchook::{approve, block_policy, debug_error, log_context};

// Quick responses
let r1 = approve!();
let r2 = approve!("All checks passed");
let r3 = block_policy!("Cannot access {}: permission denied", path);
let r4 = debug_error!("Configuration warning: {}", msg);

// Structured logging
log_context!(logger, Info, "Tool executed", {
    "tool": event.tool.name,
    "duration_ms": elapsed.as_millis(),
    "success": true
});
```

## Examples

### Security Hook

Block dangerous commands:

```rust
#[async_trait]
impl Hook for SecurityHook {
    async fn process(&self, event: Event, logger: Option<&DebugLogger>) -> Response {
        if event.tool.name == "Bash" && event.is_pre_tool() {
            if let Some(cmd) = event.tool_params()
                .and_then(|p| p["command"].as_str()) {
                
                if let Some(log) = logger {
                    log.info(format!("Checking command: {}", cmd)).await.ok();
                }
                
                if cmd.contains("rm -rf /") {
                    return block_policy!("Dangerous command blocked");
                }
            }
        }
        
        approve!()
    }
    
    fn metadata(&self) -> Metadata {
        Metadata::new("security-hook")
    }
}
```

### Logging Hook

Log all tool usage with structured context:

```rust
#[async_trait]
impl Hook for LoggingHook {
    async fn process(&self, event: Event, logger: Option<&DebugLogger>) -> Response {
        let timestamp = chrono::Utc::now();
        
        if let Some(log) = logger {
            // Use built-in structured logging
            log_context!(log, Info, "Tool event", {
                "timestamp": timestamp.to_rfc3339(),
                "event_type": format!("{:?}", event.kind),
                "tool": event.tool.name.clone(),
                "session": event.session.id.clone()
            });
        }
        
        // Also log to external system if needed
        println!("[{}] Tool: {}, Session: {}", 
                 timestamp, 
                 event.tool.name, 
                 event.session.id);
        
        approve!("Logged successfully")
    }
    
    fn metadata(&self) -> Metadata {
        Metadata::new("logging-hook")
            .with_description("Comprehensive audit logging")
    }
}
```

### Stateful Hook

Track state between invocations:

```rust
struct RateLimitHook {
    state_dir: PathBuf,
    limit: u32,
}

#[async_trait]
impl Hook for RateLimitHook {
    async fn process(&self, event: Event, logger: Option<&DebugLogger>) -> Response {
        // Use session_id for per-conversation state
        let state_file = self.state_dir.join(format!("{}.json", event.session.id));
        
        let mut count = self.load_count(&state_file).unwrap_or(0);
        count += 1;
        
        if let Some(log) = logger {
            log_context!(log, Debug, "Rate limit check", {
                "session": event.session.id.clone(),
                "count": count,
                "limit": self.limit
            });
        }
        
        if let Err(e) = self.save_count(&state_file, count) {
            return debug_error!("Failed to save state: {}", e);
        }
        
        if count > self.limit {
            return block_policy!("Rate limit exceeded: {} calls (limit: {})", 
                               count, self.limit);
        }
        
        approve!(format!("Call {} of {}", count, self.limit))
    }
    
    fn metadata(&self) -> Metadata {
        Metadata::new("rate-limit-hook")
            .with_description("Enforces per-session rate limits")
    }
}
```

## Integration with Claude Code

Configure your hook in `~/.claude/settings.json`:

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
# Run with debug logging
HOOK_DEBUG=1 cargo run --release

# View logs
cat ~/.claude/hooks/debug/{session_id}.log
cat ~/.claude/hooks/debug/{session_id}.jsonl | jq
```

The debug logger provides:
- Per-session log files for easy troubleshooting
- Both human-readable and structured JSON formats
- Automatic log rotation to prevent disk usage issues
- Context-aware logging with structured data

## Error Handling

The framework provides context-aware error types:

```rust
use cchook::{HookError, ErrorExt};

// Policy violations block with agent visibility
let err = HookError::policy("Cannot access production database")
    .with_details("User lacks required permissions");

// Configuration errors provide helpful guidance
let err = HookError::config("Missing API key")
    .with_suggestion("Set ANTHROPIC_API_KEY environment variable");

// Internal errors show to user only (debug)
let err = HookError::internal("Cache write failed")
    .with_technical("ENOSPC: No space left on device");

// Errors automatically convert to appropriate responses
err.to_response()
```

## Best Practices

1. **Keep hooks fast** - Hooks run synchronously and can slow down Claude Code
2. **Handle errors gracefully** - Don't crash on unexpected input
3. **Use structured logging** - Output to stderr for visibility
4. **Validate input** - Check for required fields before using them
5. **Clean up state** - Use the cleanup method for temporary resources

## License

MIT