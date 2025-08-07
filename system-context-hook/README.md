# System Context Hook

A Claude Code hook that monitors context window usage by calling Anthropic's official token counting API. Provides real-time feedback about how much of the context window is being used and warns when approaching limits.

## Features

- **Accurate Token Counting**: Uses Anthropic's official `/v1/messages/count_tokens` API endpoint
- **Smart Caching**: Caches token counts to avoid redundant API calls
- **Configurable Warnings**: Set custom thresholds for warnings and critical alerts
- **Multiple Output Formats**: Simple one-line, detailed multi-line, or JSON output
- **Multi-Event Support**: Monitors UserPromptSubmit, PreToolUse, and PostToolUse events
- **Proactive Context Display**: Shows context usage across all monitored events
- **Model Auto-Detection**: Automatically detects context window size based on model

## Installation

```bash
# Build the hook
cargo build --release -p system-context-hook

# Copy to a location in your PATH
cp target/release/system-context-hook ~/.local/bin/
```

## Configuration

Add to your Claude Code settings (`~/.claude/settings.json`):

```json
{
  "hooks": {
    "UserPromptSubmit": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "system-context-hook"
          }
        ]
      }
    ],
    "PreToolUse": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "system-context-hook"
          }
        ]
      }
    ],
    "PostToolUse": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "system-context-hook"
          }
        ]
      }
    ]
  }
}
```

By default, the hook monitors all supported event types (UserPromptSubmit, PreToolUse, PostToolUse). You can configure which events to monitor using the `--monitor-events` flag or `SYSTEM_CONTEXT_MONITOR_EVENTS` environment variable.

## Usage

### Environment Variables

- `ANTHROPIC_API_KEY`: Your Anthropic API key (required for token counting)
- `SYSTEM_CONTEXT_MODEL`: Model to count tokens for (default: `claude-opus-4-20250514`)
- `SYSTEM_CONTEXT_WINDOW_SIZE`: Override context window size
- `SYSTEM_CONTEXT_WARNING_THRESHOLD`: Warning threshold percentage (default: 80)
- `SYSTEM_CONTEXT_CRITICAL_THRESHOLD`: Critical threshold percentage (default: 90)
- `SYSTEM_CONTEXT_FORMAT`: Output format: `simple`, `detailed`, or `json` (default: `simple`)
- `SYSTEM_CONTEXT_CACHE_DURATION`: Cache duration in seconds (default: 60)
- `SYSTEM_CONTEXT_MONITOR_EVENTS`: Which events to monitor: `all`, `user-prompt`, `pre-tool`, `post-tool` (default: `all`)
- `SYSTEM_CONTEXT_DISABLED`: Set to `true` to disable the hook
- `SYSTEM_CONTEXT_DEBUG`: Enable debug logging

### Command Line Options

```bash
system-context-hook --help

# Use a specific model
system-context-hook --model claude-3-5-sonnet-20241022

# Set custom thresholds
system-context-hook --warning-threshold 70 --critical-threshold 85

# Use detailed output format
system-context-hook --format detailed

# Monitor only UserPromptSubmit events
system-context-hook --monitor-events user-prompt

# Monitor only PreTool events
system-context-hook --monitor-events pre-tool

# Monitor all events (default)
system-context-hook --monitor-events all
```

## Output Examples

### Simple Format (Default)
```
[Context: 45% used, 55% remaining (90,000/200,000 tokens)]
```

### Warning State
```
[Context Warning: 85% used, 15% remaining (170,000/200,000 tokens)]
```

### Critical State
```
[Context Critical: 95% used, 5% remaining (190,000/200,000 tokens)]
```

### Detailed Format
```
[Context Usage]
Tokens Used: 90,000 (45.0%)
Tokens Remaining: 110,000 (55.0%)
Context Window: 200,000 tokens
```

### JSON Format
```json
{
  "tokens_used": 90000,
  "tokens_remaining": 110000,
  "window_size": 200000,
  "percentage_used": 45.0,
  "percentage_remaining": 55.0,
  "role_breakdown": null
}
```

## How It Works

1. **Event Trigger**: Activates on configured events (UserPromptSubmit, PreToolUse, PostToolUse)
2. **Transcript Parsing**: Reads the conversation transcript from Claude Code
3. **Cache Check**: Looks for cached token count based on content hash
4. **API Call**: If not cached, calls Anthropic's token counting API
5. **Output**: Displays context usage before event processing
6. **Proactive Awareness**: Users see context usage throughout their Claude Code session

## Performance

- **Caching**: Reduces API calls by caching results for 60 seconds
- **Minimal Impact**: Only runs on configured events
- **Fast Processing**: Typically adds <100ms latency when using cache
- **Event Filtering**: Configure which events to monitor to reduce overhead

## Troubleshooting

### No Output
- Check if `ANTHROPIC_API_KEY` is set
- Verify the hook is not disabled
- Enable debug mode: `export SYSTEM_CONTEXT_DEBUG=1`

### API Errors
- Verify your API key has access to the token counting endpoint
- Check if you're hitting rate limits
- Without API access, the hook cannot determine token count

### Cache Issues
- Cache is stored in `/tmp/claude-system-context-{session_id}/`
- Clear cache by removing this directory
- Cache automatically expires after the configured duration

## Security

- API keys are never logged
- Transcript content is only used for token counting
- Cache files are session-specific and stored in `/tmp`

## Development

```bash
# Run tests
cargo test -p system-context-hook

# Run with debug output
SYSTEM_CONTEXT_DEBUG=1 cargo run -p system-context-hook

# Test with mock transcript
echo '{"messages":[{"role":"user","content":"Hello"}]}' > test-transcript.json
cargo run -p system-context-hook -- --debug
```

## Future Enhancements

- Role-based token breakdown (user vs assistant vs system)
- Visualization of context usage over time
- Integration with context compaction suggestions
- Support for streaming token counts
- Multi-session context tracking