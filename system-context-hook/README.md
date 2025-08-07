# System Context Hook

A Claude Code hook that monitors context window usage by calling Anthropic's official token counting API. Provides real-time feedback about how much of the context window is being used with a clean progress bar interface and configurable warnings.

## Features

- **Accurate Token Counting**: Uses Anthropic's official `/v1/messages/count_tokens` API endpoint
- **Smart Caching**: Caches token counts to avoid redundant API calls using content-based hashing
- **Clean Progress Bar**: Visual progress indicator showing context usage with professional styling
- **Configurable Thresholds**: Set custom warning and critical alert percentages
- **Multiple Output Formats**: Progress bar or JSON output
- **Dual Event Support**: Monitors UserPromptSubmit and PreToolUse events
- **Proactive Context Awareness**: Shows usage before Claude processes your request
- **Agent Orchestration Guidance**: Provides workflow suggestions to Claude for complex tasks
- **Model Auto-Detection**: Automatically detects context window size for Claude models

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
    ]
  }
}
```

By default, the hook monitors both supported event types (UserPromptSubmit and PreToolUse). You can configure which events to monitor using the `--monitor-events` flag or `SYSTEM_CONTEXT_MONITOR_EVENTS` environment variable.

## Usage

### Environment Variables

- `ANTHROPIC_API_KEY`: Your Anthropic API key (required for token counting)
- `SYSTEM_CONTEXT_MODEL`: Model to count tokens for (default: `claude-opus-4-20250514`)
- `SYSTEM_CONTEXT_WINDOW_SIZE`: Override context window size
- `SYSTEM_CONTEXT_WARNING_THRESHOLD`: Warning threshold percentage (default: 80)
- `SYSTEM_CONTEXT_CRITICAL_THRESHOLD`: Critical threshold percentage (default: 90)
- `SYSTEM_CONTEXT_FORMAT`: Output format: `progress-bar` or `json` (default: `progress-bar`)
- `SYSTEM_CONTEXT_CACHE_DURATION`: Cache duration in seconds (default: 60)
- `SYSTEM_CONTEXT_MONITOR_EVENTS`: Which events to monitor: `all`, `user-prompt`, `pre-tool` (default: `all`)
- `SYSTEM_CONTEXT_USER_PROMPT_FILE`: Path to file containing context text for UserPromptSubmit events
- `SYSTEM_CONTEXT_PRE_TOOL_FILE`: Path to file containing context text for PreToolUse events
- `SYSTEM_CONTEXT_DISABLED`: Set to `true` to disable the hook
- `SYSTEM_CONTEXT_DEBUG`: Enable debug logging

### Command Line Options

```bash
system-context-hook --help

# Use a specific model
system-context-hook --model claude-3-5-sonnet-20241022

# Set custom thresholds
system-context-hook --warning-threshold 70 --critical-threshold 85

# Use JSON output format
system-context-hook --format json

# Monitor only UserPromptSubmit events
system-context-hook --monitor-events user-prompt

# Monitor only PreTool events
system-context-hook --monitor-events pre-tool

# Monitor all events (default)
system-context-hook --monitor-events all

# Enable diagnostic mode
system-context-hook --diagnostic

# Disable the hook
system-context-hook --disabled

# Enable debug output
system-context-hook --debug

# Use custom context files
system-context-hook --user-prompt-context-file /path/to/user-context.txt
system-context-hook --pre-tool-context-file /path/to/pre-tool-context.txt
system-context-hook --user-prompt-context-file ~/claude-guidance/user.txt --pre-tool-context-file ~/claude-guidance/pretool.txt
```

### Custom Context Files

You can customize the guidance text that Claude receives by creating context files:

#### User Prompt Context File
Create a file containing custom guidance for UserPromptSubmit events:

```text
# ~/claude-guidance/user-context.txt
Before starting any task, please:

1. Ask clarifying questions to understand requirements fully
2. Break down complex tasks into smaller steps  
3. Use specialized sub-agents when appropriate:
   - project-information-agent: For codebase analysis
   - web-research-agent: For external information
   - implementation-agent: For writing code
   - review-agent: For code review
   - executor-agent: For running tests and builds

Always plan your approach before implementation.
```

#### Pre-Tool Context File
Create a file containing guidance for PreToolUse events:

```text
# ~/claude-guidance/pre-tool-context.txt
Before using any tool:
- Double-check parameters for accuracy
- Consider if there's a more appropriate tool
- Think about potential side effects
```

#### Usage Examples

```bash
# Via environment variables
export SYSTEM_CONTEXT_USER_PROMPT_FILE=~/claude-guidance/user-context.txt
export SYSTEM_CONTEXT_PRE_TOOL_FILE=~/claude-guidance/pre-tool-context.txt
system-context-hook

# Via command line
system-context-hook \
  --user-prompt-context-file ~/claude-guidance/user-context.txt \
  --pre-tool-context-file ~/claude-guidance/pre-tool-context.txt
```

#### Fallback Behavior

- If context files are specified but cannot be read, the hook falls back to default context text
- If no context files are specified, default context text is used
- Empty files result in no additional context beyond the progress bar
- File reading errors are logged when `--debug` is enabled
```

## Output Examples

### Progress Bar Format (Default)

```text
• Context Window Usage [█████████░░░░░░░░░░░░░░░░░░░░] 45% (90,000/200,000)

[Custom context text from your context file, or default guidance if no file is specified]
```

### Warning State

```text
! Context Window Usage [████████████████████████░░░░░░] 85% (170,000/200,000)
→ Context usage is approaching limits

[Custom context text from your context file, or default guidance if no file is specified]
```

### Critical State

```text
▲ Context Window Usage [██████████████████████████████] 95% (190,000/200,000)
→ Ask me if we should mark anything down in an md file to remember anything important as we are reaching critical context window thresholds.

[Custom context text from your context file, or default guidance if no file is specified]
```

### With Custom Context File

Using a custom user context file:

```text
• Context Window Usage [█████████░░░░░░░░░░░░░░░░░░░░] 45% (90,000/200,000)

Before starting any task, please:
1. Ask clarifying questions to understand requirements fully
2. Break down complex tasks into smaller steps
3. Use specialized sub-agents when appropriate
Always plan your approach before implementation.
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

1. **Event Trigger**: Activates on configured events (UserPromptSubmit, PreToolUse)
2. **Transcript Parsing**: Reads the conversation transcript from Claude Code
3. **Cache Check**: Looks for cached token count based on content hash
4. **API Call**: If not cached, calls Anthropic's token counting API
5. **Output**: Displays context usage with clean progress bar
6. **Context Provision**: For UserPromptSubmit events, also provides guidance text to Claude Code about using sub-agents and planning
7. **Proactive Awareness**: Users see context usage before Claude processes their request

### Additional Context Provided to Claude

The hook provides guidance text to Claude Code based on the event type:

#### UserPromptSubmit Events

- **Default**: Reminds Claude to ask clarifying questions, use sub-agents, and provides workflow examples
- **Custom**: Content from your `--user-prompt-context-file` or `SYSTEM_CONTEXT_USER_PROMPT_FILE`

#### PreToolUse Events

- **Default**: Brief reminder about using sub-agents
- **Custom**: Content from your `--pre-tool-context-file` or `SYSTEM_CONTEXT_PRE_TOOL_FILE`

This allows you to customize the guidance Claude receives to match your specific workflows, coding standards, or project requirements.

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
