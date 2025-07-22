# Claude Code Hook

A Rust framework for building hooks that integrate with [Claude Code](https://claude.ai/code), enabling custom validation, monitoring, and control over tool execution.

## Overview

This workspace contains three crates that work together to provide a powerful hook system:

- **[cchook](./cchook)** - Core framework library providing types, traits, and utilities for building hooks
- **[argus-hook](./argus-hook)** - AI-powered task monitoring hook that ensures Claude stays focused on the original task
- **[bash-validator-hook](./bash-validator-hook)** - Validates bash commands against configurable rules before execution

## Quick Start

### Installation

```bash
# Clone the repository
git clone https://github.com/Moonsong-Labs/claude-hooks
cd claude-hooks

# Build all crates
cargo build --release

# Install hooks (example for argus-hook)
cargo install --path argus-hook
```

### Configuration

Add hooks to your Claude Code settings (`~/.claude/settings.json`):

```json
{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Bash",
        "hooks": [
          {
            "type": "command",
            "command": "bash-validator-hook"
          }
        ]
      },
      {
        "matcher": ".*",
        "hooks": [
          {
            "type": "command",
            "command": "argus-hook --model anthropic --min-tool-calls-threshold 10 --debug"
          }
        ]
      }
    ]
  }
}
```

## Features

### 🛡️ Type-Safe Framework (cchook)

- Strongly typed event models and responses
- Async-first design with Tokio runtime
- Comprehensive error handling
- Per-session debug logging
- Fluent response API

### 🤖 AI-Powered Monitoring (argus-hook)

- Tracks tool usage patterns
- Uses AI to detect task deviation
- Supports multiple AI providers (OpenAI, Anthropic, xAI, Google)
- Configurable intervention thresholds
- Session-based state management

### 🔍 Command Validation (bash-validator-hook)

- Regex-based command validation
- Blocks inefficient or dangerous commands
- Suggests modern alternatives
- Fully configurable via JSON rules
- Built-in security best practices

## Debug Logging

When debug mode is enabled (via `--debug` flag or environment variable), detailed logs are written to:

```
~/.claude/hooks/debug/
├── *.log      # Human-readable log files
└── *.jsonl    # Structured JSON logs for processing
```

This directory contains all hook processing logs, making it easy to troubleshoot and understand hook behavior.
