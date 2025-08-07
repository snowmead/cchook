# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Repository Overview

**System Context Hook** monitors Claude Code's context window usage in real-time using Anthropic's official token counting API. It provides warnings when approaching context limits and helps users manage long conversations effectively.

### Project Structure

```
system-context-hook/
├── src/
│   ├── main.rs      # Entry point
│   ├── lib.rs       # Library exports
│   ├── hook.rs      # Main hook implementation
│   ├── cli.rs       # CLI argument parsing
│   ├── error.rs     # Error types
│   └── logger.rs    # Debug logging utilities
└── tests/
    └── integration_test.rs  # Integration tests
```

## Common Development Commands

### Building
```bash
# Debug build
cargo build -p system-context-hook

# Release build
cargo build --release -p system-context-hook

# Build and run
cargo run -p system-context-hook -- --debug
```

### Testing
```bash
# Run tests
cargo test -p system-context-hook

# Run with output
cargo test -p system-context-hook -- --nocapture

# Run specific test
cargo test -p system-context_hook test_name
```

### Linting and Formatting
```bash
# Format code
cargo fmt

# Run clippy
cargo clippy -p system-context-hook -- -D warnings
```

## Architecture Overview

### Core Components

1. **Hook Implementation** (`hook.rs`)
   - Implements the `Hook` trait from `cchook`
   - Processes UserPromptSubmit events only
   - Manages token counting and caching logic
   - Formats output based on user preferences

2. **Anthropic API Client**
   - Uses official `/v1/messages/count_tokens` endpoint
   - Handles authentication and error cases
   - Supports all Claude models

3. **Caching System**
   - Stores token counts with content hashes
   - Session-specific cache in `/tmp`
   - Configurable expiration time
   - Reduces API calls significantly

4. **Transcript Parser**
   - Reads Claude Code transcript format
   - Handles both text and multi-modal messages
   - Extracts messages for token counting

5. **Output Formatting**
   - Simple: One-line status
   - Detailed: Multi-line with breakdown
   - JSON: Machine-readable format

### Key Design Decisions

1. **UserPromptSubmit**: Runs when users submit prompts, providing immediate context awareness
2. **Proactive Display**: Shows context usage before Claude starts processing
3. **Never Blocks**: Always returns approve() to avoid disrupting workflow
4. **Smart Caching**: Content-based hashing prevents redundant API calls

## Important Implementation Details

### Token Counting Flow

1. Event arrives → Check if UserPromptSubmit
2. Read transcript → Parse JSON structure
3. Calculate content hash → Check cache
4. If cached and fresh → Use cached count
5. If not cached → Call Anthropic API
6. Format output → Display to user
7. Save to cache → For next time
8. User sees context usage before Claude responds

### Model Context Windows

The hook knows about these models:
- claude-opus-4-20250514: 200,000 tokens
- claude-3-opus-20240229: 200,000 tokens
- claude-3-5-sonnet-*: 200,000 tokens
- claude-3-haiku-*: 200,000 tokens

### API Request Format

```rust
CountTokensRequest {
    model: "claude-opus-4-20250514",
    messages: [
        Message { role: "user", content: "..." },
        Message { role: "assistant", content: "..." }
    ]
}
```

### Cache Structure

```json
{
  "content_hash": "sha256_hash_of_messages",
  "token_count": 45000,
  "timestamp": "2024-01-20T10:30:00Z",
  "role_counts": null
}
```

## Performance Considerations

1. **API Latency**: Token counting adds ~50-200ms
2. **Cache Hit Rate**: Should be >90% for typical usage
3. **Memory Usage**: Minimal, only current transcript in memory
4. **File I/O**: Quick reads of transcript and cache files

## Error Handling

- **Missing API Key**: Cannot count tokens without API key
- **API Failures**: Logs error, skips token counting
- **Invalid Transcript**: Skips processing, logs error
- **Cache Errors**: Continues without cache

## Security Considerations

1. **API Keys**: Never logged or exposed
2. **Transcript Content**: Only used for counting
3. **Cache Files**: Session-isolated in `/tmp`
4. **No Network Calls**: Except to Anthropic API

## Testing Strategy

### Unit Tests
- Mock API responses
- Test cache behavior
- Verify output formatting
- Error handling paths

### Integration Tests
- Real transcript parsing
- Cache persistence
- Full event processing
- Output validation

## Future Improvements

1. **Role Breakdown**: Show tokens per role (user/assistant/system)
2. **Trend Analysis**: Track usage over conversation
3. **Smart Warnings**: Suggest when to use /compact
4. **Batch Processing**: Count multiple sessions at once
5. **Visual Output**: ASCII graph of usage
6. **Streaming Support**: Real-time token counting

## Debugging Tips

1. Enable debug mode: `SYSTEM_CONTEXT_DEBUG=1`
2. Check cache files: `/tmp/claude-system-context-*/cache.json`
3. Test with mock transcript: Create simple JSON file
4. Use `--format json` for programmatic debugging
5. Monitor API calls with debug logging

## Common Issues

### No Output
- Verify UserPromptSubmit events are configured
- Ensure transcript file exists and is readable
- Check that hook is not disabled

### Wrong Token Count
- Verify correct model is specified
- Check if content includes images (higher token count)
- Compare with Claude's reported usage

### Performance Issues
- Increase cache duration
- Add more tools to filter
- Check API response times in debug log