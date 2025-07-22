# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Repository Overview

**Argus Hook** is an AI-powered task monitoring system for Claude Code. It analyzes conversations in real-time to ensure Claude stays focused on the user's original task, blocking tool executions when significant deviation is detected.

The project is built using the `cchook` framework, which provides the infrastructure for creating hooks that integrate with Claude Code's tool execution lifecycle.

### Project Structure

```
argus-hook/
└── src/
    ├── main.rs     # Entry point and runner configuration
    ├── hook.rs     # ArgusHook implementation with monitoring logic
    ├── analyzer.rs # Anthropic API integration for task analysis
    ├── state.rs    # Per-session persistent state management for tool call counting
    ├── cli.rs      # Command-line argument parsing
    ├── logger.rs   # Structured logging with emoji-based feedback
    └── models.rs   # TaskAnalysis data structure
```

## Common Development Commands

### Building

```bash
# Debug build
cargo build

# Release build
cargo build --release
```

### Testing

```bash
# Run all tests
cargo test

# Run with debug output
cargo test -- --nocapture

# Run integration tests only
cargo test --test integration_test
```

### Linting and Formatting

```bash
# Format code
cargo fmt

# Check formatting without changes
cargo fmt -- --check

# Run clippy linter
cargo clippy

# Run clippy with all targets
cargo clippy --all-targets --all-features
```

### Running

```bash
# Run with default settings (requires ANTHROPIC_API_KEY)
cargo run

# Run with debug output
cargo run -- --debug

# Run in test mode (no API calls)
cargo run -- --test

# Run with custom thresholds
cargo run -- --min-tool-calls-threshold 5 --pre-tool-threshold 4
```

## Architecture Overview

### Argus Monitoring Logic

1. **Tool Call Counting**: Tracks number of tool calls per session in persistent state files
2. **Threshold Check**: Waits until min_tool_calls_threshold is reached for the specific session
3. **Transcript Analysis**: Reads conversation transcript and analyzes with AI
4. **Adherence Scoring**: AI rates task adherence from 0-10
5. **Decision**: Blocks if score < pre_tool_threshold, otherwise approves
6. **Session Isolation**: Each Claude Code session has its own counter, preventing interference between concurrent sessions

### Key Design Patterns

- **Hook Trait Implementation**: Implements the Hook trait from cchook framework
- **Error Handling Strategy**: Uses anyhow for flexible error handling
- **State Persistence**: Per-session JSON files in temp directory, isolated by session ID (e.g., `/tmp/argus_task_monitor/{session_id}.json`)
- **Async/Await**: Tokio runtime for concurrent operations
- **AI-Powered Analysis**: Uses Anthropic API for intelligent task adherence scoring

## Important Considerations

### Security

- API keys must be validated and handled securely
- Path validation needed for transcript_path input
- Input size limits should be enforced (MAX_TOOL_INPUT_SIZE = 64KB)

### Session State Management

- Each Claude Code session maintains its own tool count in a separate file
- State files are stored as `/tmp/argus_task_monitor/{session_id}.json`
- Counters reset to 0 after successful analysis for that specific session
- No file locking needed since each session writes to its own file
- Session IDs are provided by the cchook framework and are unique per conversation

### Performance

- API client should use connection pooling (currently creates new client per request)
- Transcript truncation uses inefficient character-based approach
- Consider caching analysis results for identical inputs

### Error Handling

- Remove all `.unwrap()` and `.expect()` calls in production code
- Use proper error propagation with context
- Implement domain-specific error types with thiserror

### Testing

- Integration tests needed for full hook lifecycle
- Mock API responses for reliable testing
- Property-based tests for serialization/deserialization

## API Integration

The project uses a two-step analysis approach:

1. **Anthropic API** (via `rig` crate):
   - Model: `claude-sonnet-4-20250514`
   - Max tokens: 2000
   - Generates natural language analysis with structured fields

The project now supports multiple AI models for analysis:
- **OpenAI**: GPT-4 (default)
- **Anthropic**: Claude 3.5 Sonnet
- **xAI**: Grok
- **Gemini**: Google Gemini 2.5 Flash

Select the model using `--model` flag (openai, anthropic, grok, or gemini)

## Configuration

### Environment Variables

- `ANTHROPIC_API_KEY`: Required for Anthropic API access
- `OPENAI_API_KEY`: Required for OpenAI extraction
- `XAI_API_KEY`: Required for xAI Grok model
- `GEMINI_API_KEY`: Required for Google Gemini model
- `ARGUS_DEBUG`: Enable debug logging

### Command-Line Arguments

- `--api-key`: Override Anthropic API key environment variable
- `--openai-api-key`: Override OpenAI API key environment variable
- `--xai-api-key`: Override xAI API key environment variable
- `--gemini-api-key`: Override Gemini API key environment variable
- `--model`: Select analysis model (openai, anthropic, grok, or gemini)
- `--monitoring-enabled`: Enable/disable monitoring (default: true)
- `--min-tool-calls-threshold`: Tool calls before analysis (default: 3)
- `--pre-tool-threshold`: Min score to allow execution (default: 4)
- `--adherence-threshold`: Score for "on track" status (default: 6)
- `--max-transcript-size`: Max transcript chars (default: 50000)
- `--debug`: Enable debug output
- `--test`: Test mode without API calls

## Hook Configuration in Claude Code

Configure in `~/.claude/settings.json`:

```json
{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "",
        "hooks": [
          {
            "type": "command",
            "command": "/path/to/argus-hook"
          }
        ]
      }
    ]
  }
}
```
