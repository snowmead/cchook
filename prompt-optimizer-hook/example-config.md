# Prompt Optimizer Hook - Example Configurations

## Basic Setup

### 1. Add to Claude Code settings.json

```json
{
  "hooks": {
    "UserPromptSubmit": [
      {
        "hooks": [
          {
            "type": "command",
            "command": "/path/to/prompt-optimizer-hook"
          }
        ]
      }
    ]
  }
}
```

### 2. Set Environment Variables

```bash
# Choose your AI provider (at least one required)
export OPENAI_API_KEY="sk-..."
export ANTHROPIC_API_KEY="sk-ant-..."
export XAI_API_KEY="xai-..."
export GEMINI_API_KEY="..."

# Optional configuration
export PROMPT_OPTIMIZER_MODEL="openai"  # or anthropic, grok, gemini
export PROMPT_OPTIMIZER_DEBUG="true"
export PROMPT_OPTIMIZER_MIN_LENGTH="15"
export PROMPT_OPTIMIZER_MAX_LENGTH="1000"
```

## Example Configurations

### Development Environment

Focus on clarity and technical precision:

```json
{
  "type": "command",
  "command": "/path/to/prompt-optimizer-hook",
  "args": [
    "--strategies", "clarity,technical,decompose",
    "--min-prompt-length", "10",
    "--model", "openai"
  ]
}
```

### Security-Focused Environment

Emphasize security and best practices:

```json
{
  "type": "command",
  "command": "/path/to/prompt-optimizer-hook",
  "args": [
    "--strategies", "security,technical,performance",
    "--min-prompt-length", "20",
    "--model", "anthropic"
  ]
}
```

### Fast Mode

Using faster models with minimal strategies:

```json
{
  "type": "command",
  "command": "/path/to/prompt-optimizer-hook",
  "args": [
    "--strategies", "clarity",
    "--model", "gemini",
    "--min-prompt-length", "30"
  ]
}
```

### Test Mode

For testing without API calls:

```json
{
  "type": "command",
  "command": "/path/to/prompt-optimizer-hook",
  "args": [
    "--test",
    "--debug",
    "--strategies", "clarity,technical"
  ]
}
```

## Strategy Combinations

### For Junior Developers
Help with comprehensive instructions:
```bash
--strategies clarity,decompose,context
```

### For Code Reviews
Focus on quality and standards:
```bash
--strategies technical,security,performance
```

### For Quick Fixes
Minimal optimization for speed:
```bash
--strategies clarity --min-prompt-length 50
```

### For Architecture Work
Comprehensive analysis:
```bash
--strategies technical,decompose,context,performance
```

## Troubleshooting

### Debug Mode
```bash
prompt-optimizer-hook --debug
```

### Check Configuration
```bash
prompt-optimizer-hook --debug --test
```

### Disable Temporarily
```bash
export PROMPT_OPTIMIZER_ENABLED=false
```

## Performance Tuning

### Reduce Latency
- Use faster models: `--model gemini` or `--model grok`
- Increase minimum length: `--min-prompt-length 50`
- Use fewer strategies: `--strategies clarity`

### Maximize Quality
- Use advanced models: `--model openai` or `--model anthropic`
- Enable all strategies: `--strategies clarity,technical,decompose,context,security,performance`
- Lower minimum length: `--min-prompt-length 10`