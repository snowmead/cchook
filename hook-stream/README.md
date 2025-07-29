# Hook Stream

A Claude Code hook that logs all hook events to JSONL (JSON Lines) format for comprehensive auditing, debugging, and analysis of Claude Code sessions.

## Overview

Hook Stream captures and logs ALL Claude Code hook events to structured JSONL files, providing:

- Complete audit trail of all tool interactions
- Machine-readable format for analysis
- Per-session log files for easy debugging
- Support for all 7 Claude Code event types

## Features

- **Comprehensive Logging**: Captures all event types (PreToolUse, PostToolUse, UserPromptSubmit, etc.)
- **JSONL Format**: One JSON object per line for easy parsing and streaming
- **Session Isolation**: Each Claude session gets its own log file
- **Pretty Print Option**: Optionally format JSON with indentation for readability
- **Non-Blocking**: Always approves events - purely observational
- **Timestamped**: Each event includes ISO 8601 timestamp

## Installation

### Build from Source

```bash
# From the workspace root
cargo build --release -p hook-stream

# Binary will be at: target/release/hook-stream
```

### Configure in Claude Code

Add to your `~/.claude/settings.json`:

```json
{
  "hooks": [
    {
      "events": [
        "PreToolUse",
        "PostToolUse",
        "UserPromptSubmit",
        "Notification",
        "Stop",
        "SubagentStop",
        "PreCompact"
      ],
      "command": "/path/to/hook-stream"
    }
  ]
}
```

## Usage

### Command-Line Options

```bash
hook-stream [OPTIONS]

Options:
  --output-dir <PATH>    Directory to store JSONL logs [default: /tmp/claude-hooks]
  --debug                Enable debug logging
  --pretty               Pretty print JSON output
  -h, --help             Print help
  -V, --version          Print version
```

### Environment Variables

- `HOOK_STREAM_OUTPUT_DIR`: Override default output directory
- `HOOK_STREAM_DEBUG`: Enable debug logging
- `HOOK_STREAM_PRETTY`: Enable pretty printing

### Output Structure

Logs are organized by session:
```
/tmp/claude-hooks/
└── {session-id}/
    └── hook-stream.jsonl
```

### JSONL Format

Each line in the log file is a JSON object with this structure:

```json
{
  "timestamp": "2024-01-24T12:34:56.789Z",
  "session_id": "abc123...",
  "event_type": "PreToolUse",
  "kind": {
    "type": "preTool",
    "params": { ... }
  },
  "tool": {
    "name": "Bash",
    "params": { "command": "ls -la" }
  },
  "session": {
    "id": "abc123...",
    "transcript_path": "/tmp/claude_transcript_abc123.txt"
  },
  "context": { ... }
}
```

## Event Types

Hook Stream logs all Claude Code event types:

1. **PreToolUse**: Before any tool execution
2. **PostToolUse**: After tool completion (includes results)
3. **UserPromptSubmit**: When user submits a prompt
4. **Notification**: General notifications
5. **Stop**: Main agent stopping
6. **SubagentStop**: Subagent stopping
7. **PreCompact**: Before context compaction

## Analysis Examples

### View All Events for a Session

```bash
cat /tmp/claude-hooks/{session-id}/hook-stream.jsonl | jq
```

### Filter by Event Type

```bash
# Only PreToolUse events
cat hook-stream.jsonl | jq 'select(.event_type == "PreToolUse")'

# Only Bash commands
cat hook-stream.jsonl | jq 'select(.tool.name == "Bash")'
```

### Count Events by Type

```bash
cat hook-stream.jsonl | jq -r .event_type | sort | uniq -c
```

### Extract All Commands

```bash
# All Bash commands
cat hook-stream.jsonl | jq -r 'select(.tool.name == "Bash") | .tool.params.command'

# All file paths accessed
cat hook-stream.jsonl | jq -r 'select(.tool.name == "Read") | .tool.params.file_path'
```

### Timeline Analysis

```bash
# Events with relative time from start
cat hook-stream.jsonl | jq -s '
  .[0].timestamp as $start |
  map({
    time: .timestamp,
    elapsed: ((.timestamp | fromdateiso8601) - ($start | fromdateiso8601)),
    type: .event_type,
    tool: .tool.name
  })
'
```

## Integration with Other Tools

### Real-time Monitoring

```bash
# Watch events as they happen
tail -f /tmp/claude-hooks/*/hook-stream.jsonl | jq
```

### Export to CSV

```bash
cat hook-stream.jsonl | jq -r '
  [.timestamp, .session_id, .event_type, .tool.name // "N/A"] | @csv
' > events.csv
```

### Generate Summary Report

```bash
#!/bin/bash
echo "Session Summary for $(basename $(pwd))"
echo "================================"
echo "Total Events: $(wc -l < hook-stream.jsonl)"
echo ""
echo "Event Breakdown:"
jq -r .event_type hook-stream.jsonl | sort | uniq -c
echo ""
echo "Tools Used:"
jq -r '.tool.name // empty' hook-stream.jsonl | sort | uniq -c
```

## Troubleshooting

### No Logs Appearing

1. Check hook is configured for all desired event types
2. Verify output directory has write permissions
3. Enable debug mode: `export HOOK_STREAM_DEBUG=1`

### Permission Errors

```bash
# Ensure output directory is writable
chmod 755 /tmp/claude-hooks
```

### Large Log Files

Log files can grow quickly. Consider:
- Rotating logs periodically
- Compressing old sessions
- Using log analysis tools that support streaming

## Development

### Running Tests

```bash
cargo test -p hook-stream
```

### Debug Mode

Enable debug logging to see hook processing details:

```bash
HOOK_STREAM_DEBUG=1 CCHOOK_DEBUG=1 cargo run
```

## Security Considerations

- Log files may contain sensitive information from tool parameters
- Ensure proper permissions on output directory
- Consider encrypting logs if they contain confidential data
- Regularly clean up old session logs

## License

Same as the parent cchook project.