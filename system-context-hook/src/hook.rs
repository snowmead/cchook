//! Main hook implementation for system context monitoring

use crate::{
    cli::{Args, MonitorEvent, OutputFormat},
    error::{Error, Result},
    logger,
};
use async_trait::async_trait;
use cchook::{approve, parse_messages, DebugLogger, Event, EventKind, Hook, Metadata, Response};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Model context window sizes (in tokens)
const MODEL_CONTEXT_WINDOWS: &[(&str, usize)] = &[
    ("claude-opus-4-20250514", 200_000),
    ("claude-3-opus-20240229", 200_000),
    ("claude-3-5-sonnet-20241022", 200_000),
    ("claude-3-5-sonnet-20240620", 200_000),
    ("claude-3-sonnet-20240229", 200_000),
    ("claude-3-haiku-20240307", 200_000),
    ("claude-3-5-haiku-20241022", 200_000),
];

/// Anthropic API endpoint
const ANTHROPIC_API_URL: &str = "https://api.anthropic.com/v1/messages/count_tokens";

/// Cache entry for token counts
#[derive(Debug, Clone, Serialize, Deserialize)]
struct CacheEntry {
    /// Hash of the transcript content
    content_hash: String,
    /// Token count from API
    token_count: usize,
    /// When this entry was created
    timestamp: DateTime<Utc>,
    /// Breakdown by role (optional)
    role_counts: Option<HashMap<String, usize>>,
}

/// Token count request to Anthropic API
#[derive(Debug, Serialize)]
struct CountTokensRequest {
    model: String,
    messages: Vec<Message>,
}

/// Message format for Anthropic API
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Message {
    role: String,
    content: String,
}

/// Response from Anthropic token counting API
#[derive(Debug, Deserialize)]
struct CountTokensResponse {
    input_tokens: usize,
}

/// Context usage information
#[derive(Debug, Serialize)]
struct ContextUsage {
    tokens_used: usize,
    tokens_remaining: usize,
    window_size: usize,
    percentage_used: f64,
    percentage_remaining: f64,
    role_breakdown: Option<HashMap<String, usize>>,
}

/// System context hook implementation
pub struct SystemContextHook {
    args: Args,
    client: reqwest::Client,
}

impl SystemContextHook {
    /// Create a new system context hook
    pub fn new(args: Args) -> Self {
        let client = reqwest::Client::new();
        Self { args, client }
    }

    /// Get the context window size for the model
    fn get_context_window(&self) -> usize {
        // Check if user provided override
        if let Some(size) = self.args.context_window_size {
            return size;
        }

        // Look up model-specific window
        MODEL_CONTEXT_WINDOWS
            .iter()
            .find(|(model, _)| self.args.model.contains(model))
            .map(|(_, size)| *size)
            .unwrap_or(200_000) // Default to 200k
    }

    /// Get cache file path
    fn get_cache_path(&self, session_id: &str) -> PathBuf {
        let cache_dir = PathBuf::from(format!("/tmp/claude-system-context-{}", session_id));
        cache_dir.join("cache.json")
    }

    /// Load cache entry
    async fn load_cache(&self, session_id: &str) -> Option<CacheEntry> {
        let cache_path = self.get_cache_path(session_id);
        if !cache_path.exists() {
            return None;
        }

        match std::fs::read_to_string(&cache_path) {
            Ok(contents) => match serde_json::from_str(&contents) {
                Ok(entry) => Some(entry),
                Err(e) => {
                    logger::log_error(&format!("Failed to parse cache: {}", e), self.args.debug);
                    None
                }
            },
            Err(e) => {
                logger::log_error(&format!("Failed to read cache: {}", e), self.args.debug);
                None
            }
        }
    }

    /// Save cache entry
    async fn save_cache(&self, session_id: &str, entry: &CacheEntry) -> Result<()> {
        let cache_path = self.get_cache_path(session_id);

        // Create cache directory
        if let Some(parent) = cache_path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        let json = serde_json::to_string_pretty(entry)?;
        std::fs::write(cache_path, json)?;
        Ok(())
    }

    /// Calculate content hash
    fn calculate_hash(content: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(content.as_bytes());
        hex::encode(hasher.finalize())
    }

    /// Read context file content
    fn read_context_file(&self, path: &Path) -> Result<String> {
        match std::fs::read_to_string(path) {
            Ok(content) => {
                let trimmed = content.trim();
                if self.args.debug {
                    eprintln!("DEBUG: Read context file: {} ({} chars)", path.display(), trimmed.len());
                }
                Ok(trimmed.to_string())
            }
            Err(err) => {
                if self.args.debug {
                    eprintln!("DEBUG: Failed to read context file {}: {}", path.display(), err);
                }
                Err(Error::ContextFileError {
                    path: path.to_path_buf(),
                    source: err,
                })
            }
        }
    }

    /// Get context text for UserPromptSubmit events
    fn get_user_prompt_context(&self) -> String {
        if let Some(ref path) = self.args.user_prompt_context_file {
            match self.read_context_file(path) {
                Ok(content) => return content,
                Err(_) => {
                    // File error - fall through to default behavior
                    // Error already logged in read_context_file
                }
            }
        }
        
        // Default hardcoded context when no file is specified or file read fails
        "Ask me any clarifying questions first before proceeding.\nReminder: Use your sub-agents and plan accordingly. For example, a list of TODOs could be: \n 1. Research [user topic] using web-research-agent and find relevant project files using project-information-agent in parallel. 2. Implement the feature using implementation-agent. 3. Review the implementation using the review-agent. 4. Test the feature using executor-agent.".to_string()
    }

    /// Get context text for PreToolUse events  
    fn get_pre_tool_context(&self) -> String {
        if let Some(ref path) = self.args.pre_tool_context_file {
            match self.read_context_file(path) {
                Ok(content) => return content,
                Err(_) => {
                    // File error - fall through to default behavior
                    // Error already logged in read_context_file
                }
            }
        }

        // Default hardcoded context when no file is specified or file read fails
        "Reminder: Use your sub-agents".to_string()
    }

    /// Parse transcript file (JSONL format)
    async fn parse_transcript(&self, path: &Path) -> Result<Vec<Message>> {
        let messages = parse_messages(path)
            .await
            .map_err(|_e| Error::InvalidTranscript)?;

        // Convert cchook::Message to our Message format
        let converted_messages: Vec<Message> = messages
            .into_iter()
            .map(|msg| Message {
                role: msg.role,
                content: msg.content,
            })
            .collect();

        if converted_messages.is_empty() {
            return Err(Error::InvalidTranscript);
        }

        Ok(converted_messages)
    }

    /// Count tokens using Anthropic API
    async fn count_tokens_api(&self, messages: &[Message]) -> Result<usize> {
        let api_key = self
            .args
            .anthropic_api_key
            .as_ref()
            .ok_or(Error::MissingApiKey)?;

        let request = CountTokensRequest {
            model: self.args.model.clone(),
            messages: messages.to_vec(),
        };

        let response = self
            .client
            .post(ANTHROPIC_API_URL)
            .header("x-api-key", api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&request)
            .send()
            .await?;

        if !response.status().is_success() {
            let status = response.status();
            let text = response.text().await.unwrap_or_default();
            return Err(Error::TokenCounting(format!(
                "API returned {}: {}",
                status, text
            )));
        }

        let count_response: CountTokensResponse = response.json().await?;
        Ok(count_response.input_tokens)
    }

    /// Format output based on settings
    fn format_output(&self, usage: &ContextUsage) -> String {
        match self.args.format {
            OutputFormat::ProgressBar => {
                let mut output = String::new();

                let bar_width = 30;
                let filled =
                    ((usage.percentage_used / 100.0 * bar_width as f64) as usize).min(bar_width);
                let empty = bar_width.saturating_sub(filled);

                // Choose status indicator based on usage level
                let (indicator, status_hint) =
                    if usage.percentage_used >= self.args.critical_threshold as f64 {
                        ("▲", "[CRITICAL]")
                    } else if usage.percentage_used >= self.args.warning_threshold as f64 {
                        ("!", "[WARNING]")
                    } else {
                        ("•", "")
                    };

                // Format: • Context Window Usage [████░░░░░░░░░░░░░░░░] 3% (6,443/200,000)
                if status_hint.is_empty() {
                    output.push_str(&format!(
                        "\n{} Context Window Usage [{}{}] {:.0}% ({}/{})\n",
                        indicator,
                        "█".repeat(filled),
                        "░".repeat(empty),
                        usage.percentage_used,
                        Self::format_number(usage.tokens_used),
                        Self::format_number(usage.window_size)
                    ));
                } else {
                    output.push_str(&format!(
                        "\n{} Context Window Usage [{}{}] {:.0}% ({}/{}) {}\n",
                        indicator,
                        "█".repeat(filled),
                        "░".repeat(empty),
                        usage.percentage_used,
                        Self::format_number(usage.tokens_used),
                        Self::format_number(usage.window_size),
                        status_hint
                    ));
                }

                // Add professional warning messages if needed
                if usage.percentage_used >= self.args.critical_threshold as f64 {
                    output.push_str("→ Ask me if we should mark anything down in an md file to remember anything important as we are reaching critical context window thresholds.\n");
                } else if usage.percentage_used >= self.args.warning_threshold as f64 {
                    output.push_str("→ Context usage is approaching limits\n");
                }

                output
            }
            OutputFormat::Json => serde_json::to_string(&usage).unwrap_or_default() + "\n",
        }
    }

    /// Format number with thousand separators
    fn format_number(n: usize) -> String {
        let s = n.to_string();
        let mut result = String::new();
        let mut count = 0;

        for c in s.chars().rev() {
            if count == 3 {
                result.push(',');
                count = 0;
            }
            result.push(c);
            count += 1;
        }

        result.chars().rev().collect()
    }

    /// Check if we should process this event type
    fn should_process_event(&self, event: &Event) -> bool {
        match self.args.monitor_events {
            MonitorEvent::UserPrompt => event.is_user_prompt_submit(),
            MonitorEvent::PreTool => matches!(&event.kind, EventKind::PreTool { .. }),
            MonitorEvent::All => match &event.kind {
                EventKind::UserPromptSubmit { .. } | EventKind::PreTool { .. } => true,
                _ => false,
            },
        }
    }

    /// Get event type name for logging
    fn get_event_type_name(&self, event: &Event) -> &'static str {
        match &event.kind {
            EventKind::UserPromptSubmit { .. } => "UserPromptSubmit",
            EventKind::PreTool { .. } => "PreTool",
            _ => "Other",
        }
    }

    /// Process the event
    async fn process_event(&self, event: &Event, logger: Option<&DebugLogger>) -> Result<()> {
        // Diagnostic mode - output event structure
        if self.args.diagnostic {
            logger::log_diagnostic("=== DIAGNOSTIC MODE ENABLED ===", self.args.debug);
            logger::log_diagnostic(&format!("Event Type: {:?}", event.kind), self.args.debug);
            logger::log_diagnostic(
                &format!("Session ID: {}", event.session.id),
                self.args.debug,
            );
            logger::log_diagnostic(
                &format!("Transcript Path: {}", event.session.transcript_path),
                self.args.debug,
            );

            // Diagnostic info logged to stderr only, not stdout
        }

        // Check if we should process this event type
        if !self.should_process_event(event) {
            let event_type = self.get_event_type_name(event);
            logger::log_skip_reason(
                &format!("Not monitoring {} events", event_type),
                self.args.debug,
            );
            if let Some(log) = logger {
                log.debug(format!(
                    "Skipping {} event (monitor_events = {:?})",
                    event_type, self.args.monitor_events
                ))
                .await
                .ok();
            }
            return Ok(());
        }

        let session_id = &event.session.id;
        let event_type = self.get_event_type_name(event);
        logger::log_processing_start(session_id, self.args.debug);

        if let Some(log) = logger {
            log.info(format!(
                "Processing {} for session: {}",
                event_type, session_id
            ))
            .await
            .ok();
        }

        let transcript_path = Path::new(&event.session.transcript_path);

        logger::log_diagnostic(
            &format!(
                "Transcript path from event: {:?}",
                &event.session.transcript_path
            ),
            self.args.debug,
        );
        logger::log_diagnostic(
            &format!("Transcript path exists: {}", transcript_path.exists()),
            self.args.debug,
        );

        // The transcript file might not exist yet when UserPromptSubmit runs
        // This is expected behavior - we should handle it gracefully
        if !transcript_path.exists() {
            // Only expected for UserPromptSubmit events
            if event.is_user_prompt_submit() {
                logger::log_diagnostic(
                    "Transcript not found - this is normal for UserPromptSubmit hooks",
                    self.args.debug,
                );
                if let Some(log) = logger {
                    log.info("Transcript not yet available, using prompt-based estimation")
                        .await
                        .ok();
                }

                // Estimate tokens from the prompt itself since transcript isn't available yet
                let prompt_tokens = match &event.kind {
                    EventKind::UserPromptSubmit { prompt, .. } => {
                        // More accurate token estimation
                        // Rough approximation: ~1 token per 4 characters for English text
                        let base_tokens = prompt.len() / 4;
                        // Add some buffer for system context
                        base_tokens + 100
                    }
                    _ => 100, // Default estimate
                };

                let window_size = self.get_context_window();
                let usage = ContextUsage {
                    tokens_used: prompt_tokens,
                    tokens_remaining: window_size.saturating_sub(prompt_tokens),
                    window_size,
                    percentage_used: (prompt_tokens as f64 / window_size as f64) * 100.0,
                    percentage_remaining: 100.0
                        - (prompt_tokens as f64 / window_size as f64) * 100.0,
                    role_breakdown: None,
                };

                let mut output = self.format_output(&usage);
                // Add context text for UserPromptSubmit events
                let context = self.get_user_prompt_context();
                if !context.is_empty() {
                    output.push_str(&format!("\n{}", context));
                }

                logger::log_sending_output(
                    &format!("{:?}", self.args.format),
                    prompt_tokens,
                    self.args.debug,
                );

                // Output to stdout
                print!("{}", output);
                std::io::Write::flush(&mut std::io::stdout()).ok();

                return Ok(());
            } else {
                // For PreToolUse, transcript should exist
                logger::log_error(
                    &format!(
                        "Transcript not found for {} event at: {}",
                        event_type,
                        transcript_path.display()
                    ),
                    self.args.debug,
                );
                if let Some(log) = logger {
                    log.error(format!(
                        "Expected transcript file missing for {} event",
                        event_type
                    ))
                    .await
                    .ok();
                }
                return Err(Error::TranscriptNotFound(transcript_path.to_path_buf()));
            }
        }

        // Parse transcript
        let messages = self.parse_transcript(&transcript_path).await?;
        logger::log_transcript_parsing(
            &event.session.transcript_path,
            messages.len(),
            self.args.debug,
        );

        if let Some(log) = logger {
            log.debug(format!(
                "Parsed {} messages from transcript",
                messages.len()
            ))
            .await
            .ok();
        }

        let content_str = serde_json::to_string(&messages)?;
        let content_hash = Self::calculate_hash(&content_str);

        // Check cache
        let mut token_count = None;
        let mut _from_cache = false;

        if let Some(cache_entry) = self.load_cache(session_id).await {
            let age = Utc::now() - cache_entry.timestamp;
            if cache_entry.content_hash == content_hash
                && age.num_seconds() < self.args.cache_duration as i64
            {
                logger::log_cache_hit(session_id, self.args.debug);
                if let Some(log) = logger {
                    log.debug(format!(
                        "Cache hit: {} tokens (age: {}s)",
                        cache_entry.token_count,
                        age.num_seconds()
                    ))
                    .await
                    .ok();
                }
                token_count = Some(cache_entry.token_count);
                _from_cache = true;
            } else {
                logger::log_cache_miss(session_id, self.args.debug);
                if let Some(log) = logger {
                    log.debug("Cache miss: content changed or expired")
                        .await
                        .ok();
                }
            }
        }

        // Count tokens if not cached
        if token_count.is_none() {
            if let Some(log) = logger {
                log.info("Calling Anthropic API for token count").await.ok();
            }

            match self.count_tokens_api(&messages).await {
                Ok(count) => {
                    logger::log_api_request(count, self.args.debug);
                    if let Some(log) = logger {
                        log.info(format!("API returned {} tokens", count))
                            .await
                            .ok();
                    }
                    token_count = Some(count);

                    // Save to cache
                    let cache_entry = CacheEntry {
                        content_hash,
                        token_count: count,
                        timestamp: Utc::now(),
                        role_counts: None, // TODO: Add role breakdown
                    };
                    self.save_cache(session_id, &cache_entry).await.ok();
                }
                Err(e) => {
                    logger::log_error(&format!("API error: {}", e), self.args.debug);
                    if let Some(log) = logger {
                        log.error(format!("Token counting failed: {}", e))
                            .await
                            .ok();
                    }

                    // Output error message to stdout for Claude to see
                    // Errors are logged to stderr, not stdout
                }
            }
        }

        // Calculate and output usage
        if let Some(tokens) = token_count {
            let window_size = self.get_context_window();
            let tokens_remaining = window_size.saturating_sub(tokens);
            let percentage_used = (tokens as f64 / window_size as f64) * 100.0;
            let percentage_remaining = 100.0 - percentage_used;

            let usage = ContextUsage {
                tokens_used: tokens,
                tokens_remaining,
                window_size,
                percentage_used,
                percentage_remaining,
                role_breakdown: None, // TODO: Add role breakdown
            };

            let mut output = self.format_output(&usage);
            // Add context text based on event type
            let context = match &event.kind {
                EventKind::UserPromptSubmit { .. } => self.get_user_prompt_context(),
                EventKind::PreTool { .. } => self.get_pre_tool_context(),
                _ => String::new(),
            };
            if !context.is_empty() {
                output.push_str(&format!("\n{}", context));
            }

            // Diagnostic mode - show what we're outputting
            if self.args.diagnostic {
                logger::log_diagnostic(
                    &format!("Output length: {} chars", output.len()),
                    self.args.debug,
                );
                logger::log_diagnostic("=== BEGIN OUTPUT TO CLAUDE ===", self.args.debug);
                logger::log_diagnostic(&output.trim(), self.args.debug);
                logger::log_diagnostic("=== END OUTPUT TO CLAUDE ===", self.args.debug);

                // Diagnostic markers removed
            }

            // Log that we're sending output
            logger::log_sending_output(&format!("{:?}", self.args.format), tokens, self.args.debug);
            if let Some(log) = logger {
                log.info(format!(
                    "Sending context usage to stdout: {}% used",
                    percentage_used as u32
                ))
                .await
                .ok();
            }

            // Output to stdout - this will be seen by Claude
            print!("{}", output);
            std::io::Write::flush(&mut std::io::stdout()).ok();

            // Diagnostic end marker removed

            logger::log_output(&output, self.args.debug);

            if let Some(log) = logger {
                log.debug("Output sent to stdout successfully").await.ok();
            }
        }

        Ok(())
    }
}

#[async_trait]
impl Hook for SystemContextHook {
    async fn process(&self, event: Event, logger: Option<&DebugLogger>) -> Response {
        logger::log_startup(&self.args);

        if let Some(log) = logger {
            log.info("System Context Hook starting").await.ok();
            log.debug(format!("Session ID: {}", event.session.id))
                .await
                .ok();
        }

        if self.args.disabled {
            logger::log_skip_reason("Hook is disabled", self.args.debug);
            if let Some(log) = logger {
                log.info("Hook is disabled via --disabled flag").await.ok();
            }
            return approve!();
        }

        let event_type = match &event.kind {
            EventKind::UserPromptSubmit { .. } => "UserPromptSubmit",
            _ => "Other",
        };

        logger::log_event(
            event_type,
            None, // UserPromptSubmit doesn't have a tool name
            self.args.debug,
        );

        if let Some(log) = logger {
            log.debug(format!("Processing {} event", event_type))
                .await
                .ok();
        }

        // Process the event
        match self.process_event(&event, logger).await {
            Ok(_) => {
                logger::log_completion("success", self.args.debug);
                if let Some(log) = logger {
                    log.info("Hook completed successfully").await.ok();
                }
                approve!()
            }
            Err(e) => {
                logger::log_error(&format!("{}", e), self.args.debug);
                logger::log_completion("error", self.args.debug);

                if let Some(log) = logger {
                    log.error(format!("Error processing event: {}", e))
                        .await
                        .ok();
                }

                // Always approve even on error - we don't want to block Claude
                approve!()
            }
        }
    }

    fn metadata(&self) -> Metadata {
        Metadata::new("system-context")
            .with_description("Monitor Claude Code context window usage")
            .with_version(env!("CARGO_PKG_VERSION"))
    }

    async fn initialize(&self) -> anyhow::Result<()> {
        // Initialize dotenv
        dotenv::dotenv().ok();

        // Initialize tracing if debug is enabled
        if std::env::var("SYSTEM_CONTEXT_DEBUG").is_ok() || self.args.debug {
            use tracing_subscriber::EnvFilter;
            // Try to initialize the subscriber, ignore error if already set
            let _ = tracing_subscriber::fmt()
                .with_env_filter(EnvFilter::new("system_context_hook=debug"))
                .try_init();
        }

        Ok(())
    }
}
