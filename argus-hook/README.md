# Argus Hook

An AI-powered task monitoring hook for Claude Code that ensures Claude stays focused on the user's original task. Named after Argus Panoptes, the all-seeing giant from Greek mythology.

## Overview

Argus Hook monitors Claude's tool usage patterns and uses AI to detect when Claude might be deviating from the original task. When significant deviation is detected, it can intervene to keep Claude on track.

## Features

- 🎯 **Task Adherence Monitoring** - Uses AI to analyze if tool calls align with the original task
- 🤖 **Multi-Provider Support** - Works with OpenAI, Anthropic, xAI, and Google Gemini
- 📊 **Usage Analytics** - Tracks tool call patterns and frequency
- 🔄 **Session Management** - Maintains state across a Claude session
- ⚡ **Low Latency** - Uses fast models (GPT-4o-mini, Claude Haiku) for minimal overhead
- 🛡️ **Configurable Thresholds** - Customize when interventions occur

## Installation

### From Source

```bash
cd argus-hook
cargo build --release
cargo install --path .
```

### Configuration

1. Set up your AI provider API key:

```bash
# Choose one of the following:
export ARGUS_API_KEY_OPENAI="your-openai-api-key"
export ARGUS_API_KEY_ANTHROPIC="your-anthropic-api-key"
export ARGUS_API_KEY_XAI="your-xai-api-key"
export ARGUS_API_KEY_GOOGLE="your-google-api-key"
```

2. (Optional) Configure the model:

```bash
# Default: gpt-4o-mini
export ARGUS_MODEL="claude-3-5-haiku-latest"
```

3. Add to Claude Code settings (`~/.claude/settings.json`):

```json
{
  "hooks": {
    "pre_tool_use": [
      {
        "command": ["argus-hook"],
        "tools": ["*"]
      }
    ]
  }
}
```

## How It Works

### Monitoring Process

1. **Tracking** - Argus tracks each tool call in the session
2. **Analysis Trigger** - After 10+ tool calls, AI analysis begins
3. **Task Assessment** - AI evaluates if recent actions align with the original task
4. **Intervention** - If significant deviation is detected, the tool call is blocked with guidance

### AI Analysis

The AI analyzes:

- Original user request and context
- Recent tool usage patterns
- Potential signs of:
  - Infinite loops or repetitive actions
  - Scope creep beyond the original task
  - Unnecessary complexity
  - Off-topic explorations

### State Management

Argus maintains session state in `/tmp/claude-argus-{session_id}/`:

- `context.json` - Original task and context
- `tool_counts.json` - Tool usage statistics
- `analysis.json` - AI analysis results

## Configuration

### Environment Variables

| Variable                   | Description                 | Default                  |
| -------------------------- | --------------------------- | ------------------------ |
| `ARGUS_API_KEY_{PROVIDER}` | API key for the AI provider | Required                 |
| `ARGUS_MODEL`              | AI model to use             | `gpt-4o-mini`            |
| `ARGUS_STATE_DIR`          | Override state directory    | `/tmp/claude-argus-{id}` |
| `CCHOOK_DEBUG`             | Enable debug logging        | `0`                      |

### Tuning Parameters

In the source code, you can adjust:

- `ANALYSIS_THRESHOLD` - Number of tool calls before analysis (default: 10)
- Analysis prompt - Customize the AI's evaluation criteria

## Debugging

Enable debug logging:

```bash
export CCHOOK_DEBUG=1
```

View logs:

```bash
tail -f /tmp/claude-hooks/*/argus-hook.log
```

Check session state:

```bash
ls -la /tmp/claude-argus-*/
cat /tmp/claude-argus-*/tool_counts.json
```

## Examples

### Successful Task Execution

```
User: "Help me refactor the authentication module"
Claude: [Makes 15 tool calls related to auth code]
Argus: ✓ Approves all calls (on-task)
```

### Intervention Example

```
User: "Fix the login bug"
Claude: [Starts refactoring unrelated modules after 12 tool calls]
Argus: ⚠️ "It seems you might be deviating from the original task of fixing the login bug. Consider refocusing on the authentication issue."
```

### Tips for Optimal Performance

1. Use fast models (GPT-4o-mini, Claude Haiku)
2. Ensure good network connectivity to AI providers
3. Monitor API rate limits
