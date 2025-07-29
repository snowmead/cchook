use crate::cli::Args;
use crate::error::{ConfigError, Result};
use crate::logger;
use crate::models::OptimizationResult;
use crate::optimizer::{needs_optimization, optimize_prompt};
use anyhow::Context;
use async_trait::async_trait;
use cchook::{approve, DebugLogger, Event, Hook, Metadata, Response};

/// The prompt optimizer hook
pub struct PromptOptimizerHook {
    pub args: Args,
}

impl PromptOptimizerHook {
    /// Create a new prompt optimizer hook
    pub fn new(args: Args) -> Self {
        Self { args }
    }

    /// Check if optimization is enabled
    fn is_enabled(&self) -> bool {
        self.args.enabled
    }

    /// Process a user prompt submission
    async fn process_prompt(
        &self,
        event: &Event,
        logger: Option<&DebugLogger>,
    ) -> Result<Response> {
        // Only process UserPromptSubmit events
        if !event.is_user_prompt_submit() {
            return Ok(approve!());
        }

        // Get the prompt text
        let prompt = match event.prompt_text() {
            Some(p) => p,
            None => {
                logger::log_skip_reason("No prompt text found", self.args.debug);
                return Ok(approve!());
            }
        };

        logger::log_input(prompt, self.args.debug);

        // Check prompt length constraints
        if prompt.len() < self.args.min_prompt_length {
            logger::log_skip_reason(
                &format!(
                    "Prompt too short ({} < {} chars)",
                    prompt.len(),
                    self.args.min_prompt_length
                ),
                self.args.debug,
            );
            return Ok(approve!());
        }

        if prompt.len() > self.args.max_prompt_length {
            logger::log_skip_reason(
                &format!(
                    "Prompt too long ({} > {} chars)",
                    prompt.len(),
                    self.args.max_prompt_length
                ),
                self.args.debug,
            );
            return Ok(approve!());
        }

        // Check if optimization is needed
        if !needs_optimization(prompt, self.args.min_prompt_length) {
            logger::log_skip_reason("Prompt is already clear and specific", self.args.debug);
            return Ok(approve!());
        }

        logger::log_optimization_start(self.args.debug);

        if let Some(log) = logger {
            log.info("Starting prompt optimization").await.ok();
        }

        // Perform optimization
        let result = if self.args.test {
            // Test mode - return mock result with realistic optimization
            OptimizationResult {
                optimized_prompt: format!(
                    "Please help me with the following task: {}\n\n\
                    To accomplish this effectively:\n\
                    1. First, use the Grep and Read tools to search for relevant code and understand the current implementation\n\
                    2. Analyze the codebase structure and identify the best approach\n\
                    3. Implement the solution following the project's coding standards and patterns\n\
                    4. Include comprehensive error handling and edge case considerations\n\
                    5. Add or update tests to ensure the solution works correctly\n\
                    6. Run existing tests with Bash to verify no regressions\n\
                    7. Document any significant changes or design decisions\n\n\
                    Please be thorough and consider security, performance, and maintainability throughout the implementation.",
                    prompt
                ),
                explanation: "Enhanced prompt with specific steps, tool usage, and quality considerations".to_string(),
                confidence_score: 8,
                improvements: vec![
                    "Added specific tool usage instructions".to_string(),
                    "Included step-by-step implementation approach".to_string(),
                    "Added testing and verification requirements".to_string(),
                    "Emphasized code quality considerations".to_string(),
                ],
                original_was_clear: false,
                follow_up_questions: vec![],
            }
        } else {
            // Real optimization using AI
            match self.args.model {
                crate::models::OptimizationModel::OpenAI => {
                    let api_key =
                        self.args
                            .openai_api_key
                            .as_ref()
                            .ok_or(ConfigError::MissingApiKey {
                                provider: "OpenAI".to_string(),
                            })?;
                    let client = rig::providers::openai::Client::new(api_key);
                    optimize_prompt(&client, prompt, &self.args.strategies)
                        .await
                        .context("Failed to optimize with OpenAI")?
                }
                crate::models::OptimizationModel::Anthropic => {
                    let api_key =
                        self.args
                            .anthropic_api_key
                            .as_ref()
                            .ok_or(ConfigError::MissingApiKey {
                                provider: "Anthropic".to_string(),
                            })?;
                    let client = rig::providers::anthropic::ClientBuilder::new(api_key).build();
                    optimize_prompt(&client, prompt, &self.args.strategies)
                        .await
                        .context("Failed to optimize with Anthropic")?
                }
                crate::models::OptimizationModel::Grok => {
                    let api_key =
                        self.args
                            .xai_api_key
                            .as_ref()
                            .ok_or(ConfigError::MissingApiKey {
                                provider: "xAI".to_string(),
                            })?;
                    let client = rig::providers::xai::Client::new(api_key);
                    optimize_prompt(&client, prompt, &self.args.strategies)
                        .await
                        .context("Failed to optimize with xAI")?
                }
                crate::models::OptimizationModel::Gemini => {
                    let api_key =
                        self.args
                            .gemini_api_key
                            .as_ref()
                            .ok_or(ConfigError::MissingApiKey {
                                provider: "Gemini".to_string(),
                            })?;
                    let client = rig::providers::gemini::Client::new(api_key);
                    optimize_prompt(&client, prompt, &self.args.strategies)
                        .await
                        .context("Failed to optimize with Gemini")?
                }
            }
        };

        logger::log_optimization_result(&result, self.args.debug);

        if let Some(log) = logger {
            log.info(format!(
                "Optimization complete - confidence: {}/10",
                result.confidence_score
            ))
            .await
            .ok();
        }

        // Check confidence threshold
        if result.confidence_score < 5 {
            logger::log_skip_reason(
                &format!("Low confidence score: {}/10", result.confidence_score),
                self.args.debug,
            );
            return Ok(approve!());
        }

        // Output the optimized prompt to stdout
        // This will be seen by Claude as additional context
        println!("[Prompt Optimizer]");
        println!("{}", result.optimized_prompt);
        if !result.follow_up_questions.is_empty() {
            println!("\n[Suggested clarifications:]");
            for question in &result.follow_up_questions {
                println!("- {}", question);
            }
        }
        println!("\n[Original prompt follows]");

        Ok(approve!())
    }
}

#[async_trait]
impl Hook for PromptOptimizerHook {
    async fn process(&self, event: Event, logger: Option<&DebugLogger>) -> Response {
        logger::log_startup(&self.args);

        if !self.is_enabled() {
            logger::log_exit(0, "Optimization disabled", self.args.debug);
            return approve!();
        }

        logger::log_input(
            event.prompt_text().unwrap_or("<no prompt>"),
            self.args.debug,
        );

        if let Some(log) = logger {
            log.debug(format!(
                "Processing {} event",
                if event.is_user_prompt_submit() {
                    "UserPromptSubmit"
                } else {
                    "Other"
                }
            ))
            .await
            .ok();
        }

        match self.process_prompt(&event, logger).await {
            Ok(response) => response,
            Err(e) => {
                logger::log_error(&format!("{}", e), self.args.debug);

                if let Some(log) = logger {
                    log.error(format!("Error processing prompt: {}", e))
                        .await
                        .ok();
                }

                // Handle based on fail_open setting
                if self.args.fail_open {
                    logger::log_exit(0, "Fail open - allowing original prompt", self.args.debug);
                    approve!()
                } else {
                    logger::log_exit(1, "Fail closed - blocking on error", self.args.debug);
                    Response::debug_error(format!("Prompt optimization error: {}", e))
                }
            }
        }
    }

    fn metadata(&self) -> Metadata {
        Metadata::new("prompt-optimizer")
            .with_description("AI-powered prompt optimization for Claude Code")
            .with_version(env!("CARGO_PKG_VERSION"))
    }

    async fn initialize(&self) -> anyhow::Result<()> {
        // Initialize dotenv
        dotenv::dotenv().ok();

        // Initialize tracing if debug is enabled
        if std::env::var("PROMPT_OPTIMIZER_DEBUG").is_ok() || self.args.debug {
            use tracing_subscriber::EnvFilter;
            // Try to initialize the subscriber, ignore error if already set
            let _ = tracing_subscriber::fmt()
                .with_env_filter(EnvFilter::new("prompt_optimizer_hook=debug"))
                .try_init();
        }

        Ok(())
    }
}
