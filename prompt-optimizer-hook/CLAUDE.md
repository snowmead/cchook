# Prompt Optimizer Hook

## Overview

The `prompt-optimizer-hook` is an AI-powered Claude Code hook that intercepts UserPromptSubmit events and transforms them using Claude's documented best practices. It converts simple, vague prompts into comprehensive, actionable instructions that inspire Claude Code to produce exceptional, production-quality results.

This hook implements all of Claude's prompt engineering best practices:
- **Claude 4 Best Practices**: Explicit instructions, positive framing, encouraging language
- **XML Tags**: Structured prompts with clear separation of components
- **Long Context Tips**: Optimal document placement and structure
- **Prompt Chaining**: Multi-step optimization process

## How It Works

1. **Intercepts User Prompts**: Catches UserPromptSubmit events before Claude processes them
2. **Analyzes Prompt Quality**: Checks if the prompt needs optimization based on length and patterns
3. **AI-Powered Optimization**: Uses language models to rewrite prompts with selected strategies
4. **Outputs Enhanced Prompt**: Prints the optimized version to stdout, which Claude sees as additional context
5. **Original Prompt Continues**: The user's original prompt is still processed normally

## Architecture

This crate follows the established patterns from other hooks in the workspace:
- Implements the `Hook` trait from `cchook`
- Uses `rig-core` for multi-provider AI integration
- Supports OpenAI, Anthropic, xAI, and Gemini models
- Provides comprehensive CLI configuration
- Includes debug logging and error handling

## Key Components

### `hook.rs`
- Main hook implementation
- Processes UserPromptSubmit events
- Handles prompt analysis and optimization flow

### `optimizer.rs`
- Core optimization logic
- `OptimizerProvider` trait for multi-model support
- Prompt analysis and enhancement

### `strategies.rs`
- Different optimization strategies:
  - **Clarity**: Makes vague prompts specific
  - **Technical**: Adds coding best practices
  - **Decompose**: Breaks complex tasks into steps
  - **Context**: Injects project-specific patterns
  - **Security**: Ensures security considerations
  - **Performance**: Adds scalability concerns

### `models.rs`
- `OptimizationResult`: Structured output from AI
- `OptimizationModel`: Available AI providers

## Configuration

### Environment Variables
- `OPENAI_API_KEY`: For GPT-4 optimization
- `ANTHROPIC_API_KEY`: For Claude optimization
- `XAI_API_KEY`: For Grok optimization
- `GEMINI_API_KEY`: For Gemini optimization
- `PROMPT_OPTIMIZER_MODEL`: Default model selection
- `PROMPT_OPTIMIZER_ENABLED`: Enable/disable hook
- `PROMPT_OPTIMIZER_DEBUG`: Enable debug logging
- `PROMPT_OPTIMIZER_MIN_LENGTH`: Minimum prompt length
- `PROMPT_OPTIMIZER_MAX_LENGTH`: Maximum prompt length

### Command-Line Options
```bash
# Run with specific model
prompt-optimizer-hook --model anthropic

# Select optimization strategies
prompt-optimizer-hook --strategies clarity,technical,security

# Test mode (no API calls)
prompt-optimizer-hook --test

# Debug mode
prompt-optimizer-hook --debug

# Adjust prompt length thresholds
prompt-optimizer-hook --min-prompt-length 15 --max-prompt-length 500
```

## Optimization Strategies

### Clarity
Transforms vague requests into crystal-clear, actionable instructions:
- **Before**: "fix the bug"
- **After**: "Please analyze the current codebase to identify any errors, exceptions, or failing tests. Start by:
  1. Running the test suite to identify failures
  2. Checking recent git commits for changes that may have introduced issues
  3. Examining error logs and stack traces
  4. Once identified, implement a fix that addresses the root cause, includes error handling, follows coding standards, and adds tests to prevent regression"

### Technical
Injects technical excellence and tool-specific guidance:
- **Before**: "add a new endpoint"
- **After**: "Create a new REST API endpoint by:
  1. Use Read to examine existing endpoint patterns in the routes/ directory
  2. Implement the endpoint following RESTful conventions (GET/POST/PUT/DELETE)
  3. Include request validation, error handling, and authentication middleware
  4. Add comprehensive tests covering success cases, error cases, and edge cases
  5. Update API documentation with the new endpoint details
  6. Run `npm test` to ensure all tests pass"

### Decompose
Breaks complex tasks into Claude Code-friendly sequential steps:
- **Before**: "refactor the authentication system"
- **After**: Step-by-step plan with specific tools:
  1. Use Grep to find all auth-related files (`grep -r "auth" --include="*.js"`)
  2. Read current implementation to understand the architecture
  3. Create a refactoring plan with specific improvements
  4. Use Edit to implement changes incrementally
  5. Run tests after each change to ensure no regressions
  6. Update documentation with architectural changes

### Context
Enriches prompts with project-specific details:
- References specific files to examine
- Mentions patterns to follow
- Includes relevant dependencies
- Specifies coding conventions

### Security
Embeds security-first thinking:
- Explicit input validation requirements
- Authentication and authorization checks
- Protection against OWASP top 10 vulnerabilities
- Secure error messages that don't leak information

### Performance
Adds performance consciousness:
- Big-O complexity analysis
- Database query optimization
- Caching strategies
- Load testing requirements
- Performance benchmarking commands

## Usage Examples

### Basic Usage
```bash
# User types: "fix it"
# Hook outputs:
[Prompt Optimizer]
Please analyze the current codebase to identify any errors, exceptions, or failing tests. 
Focus on recent changes that may have introduced issues. Once identified, implement a fix 
that follows the project's coding standards, includes proper error handling, and ensures 
all existing tests continue to pass. If the issue is unclear, please provide diagnostic 
information about what might be broken.

[Original prompt follows]
```

### With Follow-up Questions
```bash
# User types: "implement caching"
# Hook outputs:
[Prompt Optimizer]
Implement a caching solution for the application. Consider:
1. What data needs to be cached (API responses, database queries, computed values)
2. Cache invalidation strategy (TTL, event-based, manual)
3. Storage backend (in-memory, Redis, file-based)
4. Error handling for cache misses
5. Performance monitoring and metrics

[Suggested clarifications:]
- What specific data or operations need caching?
- What are the expected cache hit rates and data volumes?
- Should the cache be distributed or local?

[Original prompt follows]
```

## Integration with Claude Code

Configure in `~/.claude/settings.json`:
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

## Testing

Run tests with:
```bash
# Unit and integration tests
cargo test -p prompt-optimizer-hook

# Test with debug output
cargo test -p prompt-optimizer-hook -- --nocapture

# Run in test mode (no API calls)
cargo run -p prompt-optimizer-hook -- --test
```

## Performance Considerations

1. **API Latency**: Optimization adds 1-3 seconds depending on the model
2. **Fail-Open Design**: If optimization fails, original prompt continues
3. **Length Limits**: Very short or long prompts skip optimization
4. **Caching**: Consider caching common optimizations (future enhancement)

## Security Notes

1. **API Keys**: Store securely, never commit to repository
2. **Prompt Content**: Be aware that prompts are sent to external AI services
3. **No Logging**: Prompts are not logged unless debug mode is enabled
4. **Fail-Safe**: Errors don't block the user's workflow

## Technical Implementation Details

### Prompt Structure (Following Claude Best Practices)

The optimizer uses a sophisticated XML-based structure:

1. **Document Placement** (Long Context Best Practice)
   - User prompt placed at the top in `<document>` tags
   - Provides immediate context before instructions

2. **Context Section**
   - Lists available Claude Code tools
   - Specifies the target model capabilities
   - Sets optimization goals

3. **Examples Section**
   - Demonstrates transformation patterns
   - Shows before/after comparisons
   - Includes reasoning for changes

4. **Multi-Step Instructions** (Prompt Chaining)
   - Step 1: Deep analysis of user intent
   - Step 2: Comprehensive transformation
   - Step 3: Claude Code-specific enhancements
   - Step 4: Validation and refinement

5. **Encouraging Language** (Claude 4 Best Practice)
   - "Don't hold back - give it your all!"
   - "Be extremely specific and comprehensive"
   - "This is your chance to shine!"

### Enhanced Detection Algorithm

The `needs_optimization` function now checks for:
- Vague coding patterns ("fix", "debug", "broken")
- Missing technical context (no file paths, function names)
- Short prompts lacking quality indicators
- Performance requests without specifics

## Future Enhancements

1. **Prompt Templates**: Pre-defined templates for common tasks
2. **Learning Mode**: Learn from user's prompt style over time
3. **Caching**: Cache optimizations for similar prompts
4. **Metrics**: Track optimization effectiveness
5. **Custom Rules**: User-defined optimization rules
6. **Multi-language**: Support for non-English prompts
7. **Prompt Chaining**: Multi-round optimization for complex requests
8. **Context Awareness**: Analyze project structure for better suggestions