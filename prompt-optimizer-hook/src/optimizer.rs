use crate::error::{OptimizationError, Result};
use crate::models::OptimizationResult;
use crate::strategies::{build_strategies_prompt, OptimizationStrategy};
use async_trait::async_trait;
use rig::client::CompletionClient;
use rig::providers::{anthropic, gemini, openai, xai};
use tracing::{debug, info};

/// Trait for providers that can optimize prompts
#[async_trait]
pub trait OptimizerProvider: Send + Sync {
    type Error: std::error::Error + Send + Sync + 'static;

    async fn optimize_prompt(
        &self,
        prompt: &str,
    ) -> std::result::Result<OptimizationResult, Self::Error>;
}

// Implementation for OpenAI client
#[async_trait]
impl OptimizerProvider for openai::Client {
    type Error = rig::extractor::ExtractionError;

    async fn optimize_prompt(
        &self,
        prompt: &str,
    ) -> std::result::Result<OptimizationResult, Self::Error> {
        debug!("Using OpenAI GPT-4 for optimization");
        self.extractor::<OptimizationResult>("gpt-4")
            .build()
            .extract(prompt)
            .await
    }
}

// Implementation for Anthropic client
#[async_trait]
impl OptimizerProvider for anthropic::Client {
    type Error = rig::extractor::ExtractionError;

    async fn optimize_prompt(
        &self,
        prompt: &str,
    ) -> std::result::Result<OptimizationResult, Self::Error> {
        debug!("Using Anthropic Claude 3.5 Haiku for optimization");
        self.extractor::<OptimizationResult>("claude-3-5-haiku-latest")
            .max_tokens(1500)
            .build()
            .extract(prompt)
            .await
    }
}

// Implementation for xAI client
#[async_trait]
impl OptimizerProvider for xai::Client {
    type Error = rig::extractor::ExtractionError;

    async fn optimize_prompt(
        &self,
        prompt: &str,
    ) -> std::result::Result<OptimizationResult, Self::Error> {
        debug!("Using xAI Grok for optimization");
        self.extractor::<OptimizationResult>("grok-beta")
            .build()
            .extract(prompt)
            .await
    }
}

// Implementation for Gemini client
#[async_trait]
impl OptimizerProvider for gemini::Client {
    type Error = rig::extractor::ExtractionError;

    async fn optimize_prompt(
        &self,
        prompt: &str,
    ) -> std::result::Result<OptimizationResult, Self::Error> {
        debug!("Using Google Gemini for optimization");
        self.extractor::<OptimizationResult>("gemini-1.5-flash")
            .build()
            .extract(prompt)
            .await
    }
}

/// Optimize a prompt using the specified provider and strategies
pub async fn optimize_prompt<T>(
    client: &T,
    user_prompt: &str,
    strategies: &[OptimizationStrategy],
) -> Result<OptimizationResult>
where
    T: OptimizerProvider,
    T::Error: 'static,
{
    info!("Starting prompt optimization");

    let strategies_prompt = build_strategies_prompt(strategies);

    let optimization_prompt = format!(
        r#"<document>
<source>user_prompt</source>
<content>{}</content>
</document>

<context>
<purpose>Transform this prompt into a comprehensive, actionable instruction for Claude Code that will produce exceptional results</purpose>
<target_model>Claude Code - Anthropic's advanced AI coding assistant with access to file operations, code execution, and web tools</target_model>
<available_tools>
- Bash: Execute commands and scripts
- Read/Write/Edit: File operations
- Grep/Glob: Search capabilities  
- Task: Create subagents for complex work
- WebFetch/WebSearch: Access online resources
</available_tools>
</context>

<optimization_strategies>
{}
</optimization_strategies>

<examples>
<good_prompt_example>
<original>fix the bug</original>
<optimized>Please analyze the current codebase to identify any errors, exceptions, or failing tests. Start by:
1. Running the test suite to identify failures
2. Checking recent git commits for changes that may have introduced issues
3. Examining error logs and stack traces
4. Once identified, implement a fix that:
   - Addresses the root cause (not just symptoms)
   - Includes appropriate error handling
   - Follows the project's coding standards
   - Adds or updates tests to prevent regression
5. Verify the fix by running all tests and checking edge cases</optimized>
<reasoning>Transformed vague request into specific, actionable steps with clear success criteria</reasoning>
</good_prompt_example>

<good_prompt_example>
<original>add authentication</original>
<optimized>Implement a secure authentication system for the application:
1. First, analyze the current project structure and identify the framework being used
2. Design an authentication flow that includes:
   - User registration with email/password
   - Secure password hashing (bcrypt or argon2)
   - Login with JWT or session-based auth
   - Password reset functionality
   - Remember me option
3. Implementation requirements:
   - Input validation and sanitization
   - Protection against common attacks (SQL injection, XSS, CSRF)
   - Proper error messages that don't leak sensitive info
   - Rate limiting on login attempts
4. Create middleware/guards for protecting routes
5. Add comprehensive tests for all auth endpoints
6. Update documentation with auth flow and API endpoints
Please follow the project's existing patterns and coding standards throughout.</optimized>
<reasoning>Expanded simple request into comprehensive implementation plan with security considerations</reasoning>
</good_prompt_example>
</examples>

<instructions>
<step_1>
<task>Deeply analyze the user's prompt</task>
<approach>
- Extract the core intent and ultimate goal
- Identify any implicit requirements or assumptions
- Note what context or specifics are missing
- Consider what Claude Code will need to know to excel at this task
</approach>
</step_1>

<step_2>
<task>Transform into an exceptional prompt</task>
<approach>
- Be extremely specific and comprehensive - don't hold back!
- Add ALL relevant technical details and considerations
- Include concrete steps and success criteria
- Specify which tools Claude Code should use and when
- Add context about best practices and patterns to follow
- Consider edge cases, error handling, and testing
- Make it impossible to misunderstand or implement incorrectly
- Give Claude Code everything needed to produce outstanding results
</approach>
</step_2>

<step_3>
<task>Enhance with Claude Code-specific optimizations</task>
<approach>
- Reference specific tools Claude Code should use
- Include file paths or patterns to search for
- Mention testing commands to run
- Add debugging steps if relevant
- Specify desired code style and conventions
- Include performance and security considerations
</approach>
</step_3>

<step_4>
<task>Validate and refine</task>
<approach>
- Ensure the optimized prompt maintains the user's original intent
- Verify it's actionable and has clear completion criteria
- Check that it encourages high-quality, production-ready solutions
- Confirm it guides Claude Code toward best practices
</approach>
</step_4>
</instructions>

<output_requirements>
<critical>The optimized prompt must be comprehensive, detailed, and inspire Claude Code to produce exceptional work. Don't just make minor tweaks - transform it into something that will lead to outstanding results!</critical>
<format>Provide a JSON response with these exact fields:</format>
<required_fields>
{{
  "optimized_prompt": "The transformed prompt - be comprehensive and detailed! This is your chance to shine!",
  "explanation": "Brief explanation of the transformation approach",
  "confidence_score": 0-10,
  "improvements": ["specific improvement 1", "specific improvement 2", ...],
  "original_was_clear": boolean,
  "follow_up_questions": ["question 1 if info is missing", ...]
}}
</required_fields>
</output_requirements>

<final_reminder>
Remember: The goal is to transform even the simplest prompt into something that will make Claude Code produce exceptional, production-quality results. Be bold, be comprehensive, and give it your all! The optimized prompt should be so good that Claude Code can't help but deliver outstanding work.
</final_reminder>"#,
        user_prompt, strategies_prompt
    );

    debug!(
        "Optimization prompt created, length: {} chars",
        optimization_prompt.len()
    );

    // Call the provider's optimization method
    match client.optimize_prompt(&optimization_prompt).await {
        Ok(result) => {
            info!(
                "Optimization successful, confidence: {}/10",
                result.confidence_score
            );
            Ok(result)
        }
        Err(e) => {
            debug!("Optimization failed: {}", e);
            Err(OptimizationError::Extraction(Box::new(e)).into())
        }
    }
}

/// Check if a prompt needs optimization
pub fn needs_optimization(prompt: &str, min_length: usize) -> bool {
    // Skip if too short
    if prompt.len() < min_length {
        return false;
    }

    let prompt_lower = prompt.to_lowercase();
    let word_count = prompt.split_whitespace().count();

    // Check for vague coding requests that need enhancement
    let vague_patterns = [
        // Generic actions without context
        "fix",
        "help",
        "do",
        "make",
        "create",
        "build",
        "implement",
        "update",
        "change",
        "modify",
        "improve",
        "optimize",
        "refactor",
        // Vague debugging requests
        "debug",
        "error",
        "issue",
        "problem",
        "broken",
        "not working",
        // Incomplete feature requests
        "add",
        "feature",
        "function",
        "endpoint",
        "api",
        "component",
        // Performance without specifics
        "faster",
        "slow",
        "performance",
        "speed up",
    ];

    // If prompt is very short (less than 5 words) and contains vague terms
    if word_count < 5 {
        for pattern in &vague_patterns {
            if prompt_lower.contains(pattern) {
                return true;
            }
        }
    }

    // Check for quality indicators that suggest a well-formed prompt
    let quality_indicators = [
        // Technical specifications
        "following",
        "ensure",
        "should",
        "must",
        "requirements",
        "criteria",
        "spec",
        "test",
        "implement",
        "according to",
        // Clear action items
        "analyze",
        "identify",
        "examine",
        "investigate",
        "verify",
        // Tool references (Claude Code specific)
        "read",
        "edit",
        "bash",
        "grep",
        "search",
        "run",
        // Context indicators
        "in file",
        "function",
        "class",
        "module",
        "directory",
        // Testing/validation
        "test",
        "validate",
        "check",
        "confirm",
        "ensure",
    ];

    let has_quality = quality_indicators
        .iter()
        .any(|&indicator| prompt_lower.contains(indicator));

    // Check for missing essential details in coding prompts
    let missing_details = !prompt_lower.contains("file") && 
                         !prompt_lower.contains("function") && 
                         !prompt_lower.contains("class") &&
                         !prompt_lower.contains("test") &&
                         !prompt_lower.contains("error") &&
                         !prompt_lower.contains("//") && // No code comments
                         !prompt_lower.contains(".") && // No file extensions
                         word_count < 15; // Short prompt

    // Needs optimization if:
    // 1. It's short and lacks quality indicators
    // 2. It has vague patterns without specifics
    // 3. It's missing essential coding context
    (word_count < 10 && !has_quality)
        || (vague_patterns.iter().any(|p| prompt_lower.contains(p)) && word_count < 8)
        || missing_details
}
