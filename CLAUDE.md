# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Repository Overview

This is a Rust workspace containing three crates that implement a hook framework for Claude Code:

- **cchook**: Core framework library providing types, traits, and utilities for building hooks
- **argus-hook**: AI-powered task monitoring hook that ensures Claude stays focused on the original task
- **bash-validator-hook**: Validates bash commands against configurable rules before execution

## Common Development Commands

### Building
```bash
# Build entire workspace
cargo build

# Build specific crate
cargo build -p cchook
cargo build -p argus-hook
cargo build -p bash-validator-hook

# Build release versions
cargo build --release
```

### Testing
```bash
# Test entire workspace
cargo test

# Test specific crate
cargo test -p cchook
cargo test -p argus-hook
cargo test -p bash-validator-hook

# Run tests with output
cargo test -- --nocapture

# Run specific test
cargo test test_name

# Run integration tests only
cargo test --test '*'

# Run doc tests
cargo test --doc
```

### Linting and Formatting
```bash
# Format code
cargo fmt

# Check formatting
cargo fmt -- --check

# Run clippy
cargo clippy -- -D warnings

# Run clippy with all features
cargo clippy --all-features -- -D warnings
```

### Documentation
```bash
# Generate and open documentation
cargo doc --open

# Generate docs for specific crate
cargo doc -p cchook --open
```

### Running Examples
```bash
# List available examples
cargo run --example

# Run specific example (from cchook directory)
cd cchook
cargo run --example logging_hook
cargo run --example rate_limit_hook
cargo run --example debug_logging_hook
```

### Publishing
```bash
# Dry run publish (from crate directory)
cargo publish --dry-run

# Publish to crates.io
cargo publish
```

## Architecture Patterns

### Hook Communication Protocol
All hooks follow this pattern:
1. Receive JSON input via stdin containing event data
2. Process the event and make decisions
3. Return JSON output via stdout with decision and optional message
4. Exit codes: 0 (approve), 1 (debug error), 2 (block with message)

### Common Hook Implementation Pattern
```rust
use cchook::{hook, PreToolUse, ToolParams, HookResult};

#[hook]
async fn my_hook(event: PreToolUse) -> HookResult {
    // Access tool parameters
    let params = event.params();
    
    // Make decision
    if should_block {
        return HookResult::block("Reason for blocking");
    }
    
    HookResult::approve()
}
```

### State Management Pattern (from argus-hook)
- Use temp directory for per-session state: `/tmp/claude-argus-{session_id}/`
- Clean up state files on session end
- Use structured files for different state aspects (e.g., tool_counts.json, analysis.json)

### Error Handling
- Use context-aware error types
- Errors automatically map to appropriate responses
- Debug errors (exit 1) vs user-facing blocks (exit 2)

## Testing Strategy

### Unit Tests
- Place in `src/` files using `#[cfg(test)]` modules
- Test individual functions and components
- Mock external dependencies

### Integration Tests
- Place in `tests/` directory
- Test full hook behavior with realistic inputs
- Test error scenarios and edge cases

### Example Test Pattern
```rust
#[tokio::test]
async fn test_hook_behavior() {
    let event = create_test_event();
    let result = my_hook(event).await;
    assert!(result.is_approve());
}
```

## Environment Configuration

### cchook Variables
- `CLAUDE_SESSION_ID`: Current Claude session identifier
- `CCHOOK_LOG_DIR`: Directory for debug logs (default: `/tmp/claude-hooks/{session_id}`)
- `CCHOOK_DEBUG`: Enable debug logging

### argus-hook Variables
- `ARGUS_API_KEY_{PROVIDER}`: API keys for AI providers (OPENAI, ANTHROPIC, XAI, GOOGLE)
- `ARGUS_MODEL`: AI model to use (e.g., gpt-4o-mini, claude-3-5-haiku-latest)
- `ARGUS_STATE_DIR`: Override state directory

### bash-validator-hook Variables
- `BASH_VALIDATOR_CONFIG_PATH`: Path to custom validation rules JSON

## Debug Logging

Enable debug logging for any hook:
```bash
export CCHOOK_DEBUG=1
```

Logs are written to `/tmp/claude-hooks/{session_id}/{hook_name}.log`

View logs in real-time:
```bash
tail -f /tmp/claude-hooks/*/argus-hook.log
```

## Performance Considerations

1. Hooks run on every tool invocation - keep them fast
2. Use async operations for I/O
3. Cache expensive computations where possible
4. Avoid blocking operations in the critical path
5. For argus-hook: Use fast AI models (haiku, gpt-4o-mini) to minimize latency

## Security Best Practices

1. Never log sensitive information (API keys, file contents)
2. Validate all input from stdin
3. Use secure temp file creation (mkstemp patterns)
4. Clean up temporary files on exit
5. Sanitize paths before file operations

## Dependency Management

### Workspace Dependencies
Defined in root `Cargo.toml`:
- `tokio` with full features
- `serde` and `serde_json`
- `anyhow` for error handling

### Per-Crate Dependencies
- **cchook**: Core only, minimal dependencies
- **argus-hook**: Adds `rig-core` for AI APIs
- **bash-validator-hook**: Adds `regex` for pattern matching

## Contributing Guidelines

1. All code must pass `cargo fmt` and `cargo clippy`
2. Add tests for new functionality
3. Update CLAUDE.md files when adding new patterns
4. Use semantic versioning for releases
5. Document public APIs with rustdoc comments

## Troubleshooting

### Common Issues

1. **Hook not executing**: Check Claude settings.json configuration
2. **Debug logs not appearing**: Ensure CCHOOK_DEBUG=1 is set
3. **API errors in argus-hook**: Verify API keys are set correctly
4. **Validation rules not loading**: Check JSON syntax in config file

### Debug Checklist
1. Enable debug logging: `export CCHOOK_DEBUG=1`
2. Check hook logs: `/tmp/claude-hooks/{session_id}/`
3. Test hook directly: `echo '{}' | cargo run`
4. Verify environment variables are set
5. Check Claude's hook configuration