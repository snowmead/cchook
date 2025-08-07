//! # Argus Hook Implementation
//!
//! This module implements the Claude Code Hook trait for the Argus task monitor.

use crate::error::{ConfigError, Result};
use crate::{analyzer, cli, logger, models};
use anyhow::Context;
use async_trait::async_trait;
use cchook::{
    approve, block_policy, parse_messages, DebugLogger, DynamicStore, Event, Hook, Metadata,
    Response, StateStore, StateStoreBuilder,
};
use std::sync::Arc;

/// The Argus task monitoring hook
pub struct ArgusHook {
    pub args: cli::Args,
    state_store: Arc<DynamicStore>,
}

impl ArgusHook {
    /// Create a new Argus hook with the given configuration
    pub fn new(args: cli::Args) -> Result<Self> {
        let state_dir = std::env::temp_dir().join("argus_task_monitor");
        let state_store = StateStoreBuilder::file(state_dir)
            .with_ttl(std::time::Duration::from_secs(86400)) // 24h TTL
            .build()
            .context("Failed to create state store")?;

        Ok(Self {
            args,
            state_store: Arc::new(state_store),
        })
    }

    /// Check if monitoring is enabled
    fn is_monitoring_enabled(&self) -> bool {
        self.args.monitoring_enabled
    }

    /// Process the tool call and decide whether to approve or block
    async fn process_tool_call(
        &self,
        event: &Event,
        logger: Option<&DebugLogger>,
    ) -> Result<Response> {
        // Only process PreTool events
        if !event.is_pre_tool() {
            return Ok(approve!());
        }

        // Update tool count for this session
        let session_id = &event.session.id;
        let session_key = format!("tool_count:{}", session_id);

        // Load tool count (default to 0 if not exists)
        let mut tool_count: u32 = self
            .state_store
            .get(&session_key)
            .await
            .context("Failed to load tool count")?
            .unwrap_or(0);

        tool_count += 1;

        // Save updated count
        self.state_store
            .set(&session_key, &tool_count)
            .await
            .context(format!(
                "Failed to save tool call count for session {}",
                session_id
            ))?;

        logger::log_tool_count(
            tool_count,
            self.args.min_tool_calls_threshold,
            self.args.debug,
        );

        if let Some(log) = logger {
            log.info(format!(
                "Tool count for session {}: {}/{}",
                session_id, tool_count, self.args.min_tool_calls_threshold
            ))
            .await
            .ok();
        }

        // Check if we've reached the threshold for analysis
        if tool_count < self.args.min_tool_calls_threshold {
            logger::log_exit(0, "Tool count below threshold", self.args.debug);
            return Ok(approve!());
        }

        // Read transcript
        let transcript =
            match parse_messages(std::path::Path::new(&event.session.transcript_path)).await {
                Ok(messages) => {
                    // Convert structured messages to formatted string for analyzer
                    messages
                        .iter()
                        .map(|msg| format!("{}: {}", msg.role, msg.content))
                        .collect::<Vec<_>>()
                        .join("\n\n")
                }
                Err(e) => {
                    logger::log_exit(
                        0,
                        &format!("No transcript available: {}", e),
                        self.args.debug,
                    );
                    if let Some(log) = logger {
                        log.warn(format!("Cannot read transcript: {}", e))
                            .await
                            .ok();
                    }
                    return Ok(approve!());
                }
            };

        logger::log_analysis_start(self.args.debug);

        if let Some(log) = logger {
            log.info("Starting task adherence analysis").await.ok();
        }

        // Perform analysis
        let analysis = if self.args.test {
            models::TaskAnalysis {
                main_task: "Test mode - mock task analysis".to_string(),
                recommendation: "Test mode - no real analysis performed".to_string(),
                latest_action_assessment: format!(
                    "Test mode - tool {} invoked",
                    event
                        .tool
                        .as_ref()
                        .map(|t| &t.name)
                        .unwrap_or(&cchook::ToolName::Other("unknown".to_string()))
                ),
                ..Default::default()
            }
        } else {
            // Create the appropriate client and call the generic analyzer
            match self.args.model {
                crate::models::AnalysisModel::OpenAI => {
                    let api_key = self
                        .args
                        .openai_api_key
                        .as_ref()
                        .ok_or(ConfigError::MissingOpenAIApiKey)?;
                    let client = rig::providers::openai::Client::new(api_key);
                    analyzer::analyze_task_adherence(&client, &transcript, tool_count)
                        .await
                        .context("Failed to analyze task adherence using OpenAI")?
                }
                crate::models::AnalysisModel::Anthropic => {
                    let api_key = self
                        .args
                        .api_key
                        .as_ref()
                        .ok_or(ConfigError::MissingApiKey)?;
                    let client = rig::providers::anthropic::ClientBuilder::new(api_key).build();
                    analyzer::analyze_task_adherence(&client, &transcript, tool_count)
                        .await
                        .context("Failed to analyze task adherence using Anthropic")?
                }
                crate::models::AnalysisModel::Grok => {
                    let api_key = self
                        .args
                        .xai_api_key
                        .as_ref()
                        .ok_or(ConfigError::MissingXAIApiKey)?;
                    let client = rig::providers::xai::Client::new(api_key);
                    analyzer::analyze_task_adherence(&client, &transcript, tool_count)
                        .await
                        .context("Failed to analyze task adherence using xAI")?
                }
                crate::models::AnalysisModel::Gemini => {
                    let api_key = self
                        .args
                        .gemini_api_key
                        .as_ref()
                        .ok_or(ConfigError::MissingGeminiApiKey)?;
                    let client = rig::providers::gemini::Client::new(api_key);
                    analyzer::analyze_task_adherence(&client, &transcript, tool_count)
                        .await
                        .context("Failed to analyze task adherence using Gemini")?
                }
            }
        };

        if let Some(log) = logger {
            log.info(format!(
                "Analysis complete - adherence score: {}/10",
                analysis.adherence_score
            ))
            .await
            .ok();
        }

        // Check if we should block
        if analysis.adherence_score < self.args.pre_tool_threshold {
            let tool_name = event
                .tool
                .as_ref()
                .map(|t| t.name.to_string())
                .unwrap_or_else(|| "unknown".to_string());
            logger::log_blocking_message(&analysis, &self.args, &tool_name);

            if let Some(log) = logger {
                log.warn(format!(
                    "Blocking tool execution - score {} below threshold {}",
                    analysis.adherence_score, self.args.pre_tool_threshold
                ))
                .await
                .ok();
            }

            let reason = format!(
                "Task deviation detected (score: {}/10). {}",
                analysis.adherence_score, analysis.recommendation
            );
            return Ok(block_policy!("{}", reason));
        }

        // Reset counter for this session after successful analysis
        let session_key = format!("tool_count:{}", event.session.id);
        self.state_store
            .delete(&session_key)
            .await
            .map_err(|e| {
                tracing::warn!(
                    "Failed to reset tool counter for session {}: {}",
                    event.session.id,
                    e
                );
                e
            })
            .ok(); // Explicitly ignore after logging

        if self.args.debug {
            eprintln!("[DEBUG] Tool call counter reset for session");
        }

        // Return approval with optional reason
        if self.args.debug {
            Ok(approve!(format!(
                "Task adherence: {}/10",
                analysis.adherence_score
            )))
        } else {
            Ok(approve!())
        }
    }
}

#[async_trait]
impl Hook for ArgusHook {
    async fn process(&self, event: Event, logger: Option<&DebugLogger>) -> Response {
        logger::log_startup(&self.args);

        if !self.is_monitoring_enabled() {
            logger::log_exit(0, "Monitoring disabled", self.args.debug);
            return approve!();
        }

        logger::log_hook_input(
            &event
                .tool
                .as_ref()
                .map(|t| t.name.to_string())
                .unwrap_or_else(|| "unknown".to_string()),
            self.args.debug,
        );

        if let Some(log) = logger {
            log.debug(format!(
                "Processing {} event for tool {}",
                match event.is_pre_tool() {
                    true => "PreTool",
                    false => "Other",
                },
                event
                    .tool
                    .as_ref()
                    .map(|t| t.name.to_string())
                    .unwrap_or_else(|| "unknown".to_string())
            ))
            .await
            .ok();
        }

        match self.process_tool_call(&event, logger).await {
            Ok(response) => response,
            Err(e) => {
                if let Some(log) = logger {
                    log.error(format!("Error processing tool call: {}", e))
                        .await
                        .ok();
                }
                // On error, approve to avoid blocking on internal errors
                approve!().with_user_message(format!("Argus error: {}", e))
            }
        }
    }

    fn metadata(&self) -> Metadata {
        Metadata::new("argus-task-monitor")
            .with_description("AI-powered task adherence monitor")
            .with_version(env!("CARGO_PKG_VERSION"))
    }

    async fn initialize(&self) -> anyhow::Result<()> {
        // Initialize dotenv
        dotenv::dotenv().ok();

        // Initialize tracing if debug is enabled and not already initialized
        if std::env::var("ARGUS_DEBUG").is_ok() || self.args.debug {
            use tracing_subscriber::EnvFilter;
            // Try to initialize the subscriber, ignore error if already set
            let _ = tracing_subscriber::fmt()
                .with_env_filter(EnvFilter::new("argus_hook=debug"))
                .try_init();
        }

        Ok(())
    }
}
