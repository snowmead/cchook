//! # Rate Limiting Hook Example
//!
//! This example demonstrates a hook that limits the number of tool calls
//! within a time window.
//!
//! Run with: cargo run --example rate_limit_hook

use anyhow::{Context, Result};
use async_trait::async_trait;
use cchook::{
    approve, block_policy, DebugLogger, Event, Hook, HookRunnerBuilder, Metadata, Response,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{Duration, SystemTime};

/// State for tracking rate limits
#[derive(Debug, Serialize, Deserialize)]
struct RateLimitState {
    /// Number of calls in current window
    count: u32,
    /// Start of current window
    window_start: SystemTime,
}

impl Default for RateLimitState {
    fn default() -> Self {
        Self {
            count: 0,
            window_start: SystemTime::now(),
        }
    }
}

/// A hook that enforces rate limits on tool usage
struct RateLimitHook {
    /// Maximum calls allowed per window
    max_calls: u32,
    /// Duration of the rate limit window
    window_duration: Duration,
    /// Path to state file
    state_file: PathBuf,
}

impl RateLimitHook {
    fn new(max_calls: u32, window_minutes: u64) -> Self {
        Self {
            max_calls,
            window_duration: Duration::from_secs(window_minutes * 60),
            state_file: std::env::temp_dir().join("rate_limit_state.json"),
        }
    }

    fn load_state(&self) -> Result<RateLimitState> {
        if !self.state_file.exists() {
            return Ok(RateLimitState::default());
        }

        let content =
            std::fs::read_to_string(&self.state_file).context("Failed to read state file")?;

        serde_json::from_str(&content).context("Failed to parse state file")
    }

    fn save_state(&self, state: &RateLimitState) -> Result<()> {
        let content = serde_json::to_string_pretty(state)?;
        std::fs::write(&self.state_file, content).context("Failed to write state file")?;
        Ok(())
    }

    fn check_and_update_limit(&self) -> Result<(bool, u32, Duration)> {
        let mut state = self.load_state()?;
        let now = SystemTime::now();

        // Check if we need to reset the window
        if let Ok(elapsed) = now.duration_since(state.window_start) {
            if elapsed >= self.window_duration {
                // Reset window
                state.count = 0;
                state.window_start = now;
            }
        }

        // Increment count
        state.count += 1;

        // Calculate time remaining in window
        let time_remaining = self
            .window_duration
            .saturating_sub(now.duration_since(state.window_start).unwrap_or_default());

        // Save updated state
        self.save_state(&state)?;

        // Check if limit exceeded
        let allowed = state.count <= self.max_calls;

        Ok((allowed, state.count, time_remaining))
    }
}

#[async_trait]
impl Hook for RateLimitHook {
    async fn process(&self, event: Event, logger: Option<&DebugLogger>) -> Response {
        // Only check PreTool events
        if !event.is_pre_tool() {
            return approve!();
        }

        // Log the check
        if let Some(log) = logger {
            let tool_name = event
                .tool
                .as_ref()
                .map(|t| format!("{:?}", t.name))
                .unwrap_or_else(|| "none".to_string());
            log.debug(format!("Checking rate limit for tool: {}", tool_name))
                .await
                .ok();
        }

        match self.check_and_update_limit() {
            Ok((allowed, count, time_remaining)) => {
                if !allowed {
                    let minutes_remaining = time_remaining.as_secs() / 60;
                    let reason = format!(
                        "Rate limit exceeded: {} calls in window (max: {}). Reset in {} minutes.",
                        count, self.max_calls, minutes_remaining
                    );

                    eprintln!("🚫 {}", reason);

                    if let Some(log) = logger {
                        log.warn(&reason).await.ok();
                    }

                    block_policy!("{}", reason)
                } else {
                    // Log current usage
                    let tool_name = event
                        .tool
                        .as_ref()
                        .map(|t| format!("{:?}", t.name))
                        .unwrap_or_else(|| "none".to_string());
                    let msg = format!(
                        "Tool {} allowed. Usage: {}/{} (resets in {} minutes)",
                        tool_name,
                        count,
                        self.max_calls,
                        time_remaining.as_secs() / 60
                    );

                    eprintln!("✅ {}", msg);

                    if let Some(log) = logger {
                        log.info(&msg).await.ok();
                    }

                    approve!()
                }
            }
            Err(e) => {
                eprintln!("⚠️  Rate limit check failed: {}", e);

                if let Some(log) = logger {
                    log.error(format!("Rate limit check failed: {}", e))
                        .await
                        .ok();
                }

                // On error, allow the call but log warning
                approve!().with_user_message(format!("Rate limit check failed: {}", e))
            }
        }
    }

    fn metadata(&self) -> Metadata {
        Metadata::new("rate-limit-hook").with_description("Enforces rate limits on tool usage")
    }

    async fn initialize(&self) -> Result<()> {
        eprintln!("🚀 Rate limit hook initialized");
        eprintln!(
            "⚙️  Max calls: {} per {} minutes",
            self.max_calls,
            self.window_duration.as_secs() / 60
        );
        eprintln!("📄 State file: {}", self.state_file.display());
        Ok(())
    }
}

#[tokio::main]
async fn main() {
    // Create a rate limiter: max 10 calls per 5 minutes
    let hook = RateLimitHook::new(10, 5);

    // Run with debug mode enabled
    HookRunnerBuilder::new(hook)
        .with_debug(true)
        .build()
        .run()
        .await;
}
