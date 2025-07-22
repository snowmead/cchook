# Bash Validator Hook

## Overview

The `bash-validator-hook` is a Rust implementation of a Claude Code PreToolUse hook that validates bash commands before execution. It enforces best practices by blocking inefficient commands and suggesting modern alternatives.

## Architecture

This crate follows the same pattern as `argus-hook`:
- Implements the `Hook` trait from `cchook`
- Uses async/await for hook processing
- Provides CLI configuration via environment variables
- Supports custom validation rules through JSON configuration

## Key Components

### `validator.rs`
- Core validation engine
- Loads rules from configuration or uses defaults
- Validates commands against regex patterns

### `hook.rs`
- Implements the `Hook` trait
- Intercepts Bash tool calls
- Returns Block decisions with helpful messages

### `models.rs`
- `ValidationRule`: Compiled regex pattern with message and suggestion
- `ValidationConfig`: JSON-serializable configuration structure

## Default Validation Rules

1. **Grep Usage**: Blocks commands containing `grep` and suggests using `rg` (ripgrep)
2. **Find -name Usage**: Blocks `find` commands with `-name` flag and suggests ripgrep alternatives

## Configuration Options

- `BASH_VALIDATOR_ENABLED`: Enable/disable the validator
- `BASH_VALIDATOR_CONFIG`: Path to custom rules JSON file
- `BASH_VALIDATOR_DEBUG`: Enable debug logging
- `BASH_VALIDATOR_FAIL_OPEN`: Continue on validation errors instead of blocking

## Custom Rule Format

```json
{
  "rules": [
    {
      "pattern": "regex_pattern",
      "message": "Error message to show",
      "suggestion": "Optional suggestion for alternative"
    }
  ]
}
```

## Testing

Run tests with:
```bash
cargo test -p bash-validator-hook
```

## Integration with Claude Code

This hook is designed to be used as a `PRE_TOOL_USE` hook in Claude Code to intercept and validate bash commands before they are executed.