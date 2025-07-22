//! Enhanced hook runner with debug logging support
//!
//! This module provides the execution engine for hooks with
//! per-session debug logging and improved error handling.

use crate::debug::{DebugConfig, DebugLogger};
use crate::event::Event;
use crate::response::Response;
use crate::{Hook, HookInput};
use std::io::{self, Read};
use tracing::{debug, error, info};

/// Configuration for hook runner
#[derive(Debug, Clone)]
pub struct HookConfig {
    /// Whether to enable debug logging
    pub debug: bool,
    /// Debug logging configuration
    pub debug_config: DebugConfig,
}

impl Default for HookConfig {
    fn default() -> Self {
        Self {
            debug: std::env::var("ARGUS_DEBUG").is_ok() || std::env::var("HOOK_DEBUG").is_ok(),
            debug_config: DebugConfig::default(),
        }
    }
}

/// Enhanced hook runner with logger injection
pub struct HookRunner<H: Hook> {
    hook: H,
    config: HookConfig,
}

impl<H: Hook> HookRunner<H> {
    /// Create a new hook runner
    pub fn new(hook: H) -> Self {
        Self {
            hook,
            config: HookConfig::default(),
        }
    }

    /// Create with custom configuration
    pub fn with_config(hook: H, config: HookConfig) -> Self {
        Self { hook, config }
    }

    /// Run the hook with input from stdin
    pub async fn run(self) -> ! {
        self.run_with_input(io::stdin()).await
    }

    /// Run with custom input source (for testing)
    pub async fn run_with_input<R: Read>(self, mut input: R) -> ! {
        // Initialize tracing if debug is enabled
        if self.config.debug {
            let _ = tracing_subscriber::fmt()
                .with_target(false)
                .with_writer(io::stderr)
                .try_init();
        }

        let metadata = self.hook.metadata();
        debug!("Starting {} hook", metadata.name);

        // Read and parse input
        let mut input_buffer = String::new();
        if let Err(e) = input.read_to_string(&mut input_buffer) {
            error!("Failed to read input: {}", e);
            self.exit_with_error(format!("Failed to read input: {}", e));
        }

        let hook_input: HookInput = match serde_json::from_str(&input_buffer) {
            Ok(input) => input,
            Err(e) => {
                error!("Failed to parse input JSON: {}", e);
                self.exit_with_error(format!("Invalid input JSON: {}", e));
            }
        };

        // Convert to event
        let event = Event::from_hook_input(hook_input.clone());

        // Create debug logger if enabled
        let logger = if self.config.debug {
            match DebugLogger::new(
                event.session.id.clone(),
                metadata.name.clone(),
                self.config.debug_config.clone(),
            ) {
                Ok(logger) => {
                    if let Err(e) = logger
                        .info(format!(
                            "Hook started - Event: {:?}, Tool: {:?}",
                            event.kind, event.tool.as_ref().map(|t| &t.name)
                        ))
                        .await
                    {
                        eprintln!("Warning: Failed to write to debug log: {}", e);
                    }
                    Some(logger)
                }
                Err(e) => {
                    eprintln!("Warning: Failed to create debug logger: {}", e);
                    None
                }
            }
        } else {
            None
        };

        // Initialize hook
        if let Err(e) = self.hook.initialize().await {
            error!("Hook initialization failed: {}", e);
            if let Some(ref logger) = logger {
                logger
                    .error(format!("Initialization failed: {}", e))
                    .await
                    .ok();
            }
            self.exit_with_error(format!("Hook initialization failed: {}", e));
        }

        // Get event type and tool name from the enum
        let event_type = hook_input.event_type();
        let tool_name = match &hook_input {
            HookInput::PreToolUse { tool_name, .. } => Some(tool_name),
            HookInput::PostToolUse { tool_name, .. } => Some(tool_name),
            _ => None,
        };
        
        info!(
            "Processing {:?} event for tool: {:?}",
            event_type, tool_name
        );

        // Process the hook
        let response = self.hook.process(event, logger.as_ref()).await;

        // Log the response
        if let Some(ref logger) = logger {
            response.log_to(logger).await.ok();
        }

        debug!("Hook response: {:?}", response);

        // Cleanup
        if let Err(e) = self.hook.cleanup().await {
            error!("Hook cleanup failed: {}", e);
            if let Some(ref logger) = logger {
                logger.error(format!("Cleanup failed: {}", e)).await.ok();
            }
            // Continue anyway, don't fail on cleanup
        }

        // Output response and exit
        self.output_response(response);
    }

    /// Output response and exit with appropriate code
    fn output_response(&self, response: Response) -> ! {
        use crate::response::ExitCode;

        // Build JSON output
        let json_output = response.to_json();

        match response.exit_code {
            ExitCode::SUCCESS => {
                // Success - output JSON and exit 0
                match serde_json::to_string(&json_output) {
                    Ok(json) => {
                        println!("{}", json);
                        std::process::exit(0);
                    }
                    Err(e) => {
                        eprintln!("Failed to serialize response: {}", e);
                        std::process::exit(1);
                    }
                }
            }
            ExitCode::BLOCKING => {
                // Blocking - show message to agent via stderr, output JSON, exit 2
                if let Some(msg) = &response.agent_message {
                    eprintln!("{}", msg);
                }
                match serde_json::to_string(&json_output) {
                    Ok(json) => {
                        println!("{}", json);
                        std::process::exit(2);
                    }
                    Err(e) => {
                        eprintln!("Failed to serialize response: {}", e);
                        std::process::exit(2);
                    }
                }
            }
            ExitCode::ERROR => {
                // Debug error - show to user only via stderr, exit 1
                if let Some(msg) = &response.user_message {
                    eprintln!("{}", msg);
                }
                std::process::exit(1);
            }
            _ => {
                // Unknown exit code, treat as error
                eprintln!("Unknown exit code: {:?}", response.exit_code);
                std::process::exit(1);
            }
        }
    }

    /// Exit with an error message
    fn exit_with_error(&self, message: String) -> ! {
        eprintln!("cchook error: {}", message);
        std::process::exit(1);
    }
}

/// Builder for hook runner
pub struct HookRunnerBuilder<H: Hook> {
    hook: H,
    config: HookConfig,
}

impl<H: Hook> HookRunnerBuilder<H> {
    /// Create new builder
    pub fn new(hook: H) -> Self {
        Self {
            hook,
            config: HookConfig::default(),
        }
    }

    /// Enable or disable debug mode
    pub fn with_debug(mut self, debug: bool) -> Self {
        self.config.debug = debug;
        self
    }

    /// Set debug configuration
    pub fn with_debug_config(mut self, config: DebugConfig) -> Self {
        self.config.debug_config = config;
        self
    }

    /// Build the runner
    pub fn build(self) -> HookRunner<H> {
        HookRunner::with_config(self.hook, self.config)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Metadata, Response};
    use async_trait::async_trait;

    struct MockHook {
        response: Response,
    }

    #[async_trait]
    impl Hook for MockHook {
        async fn process(&self, _event: Event, _logger: Option<&DebugLogger>) -> Response {
            self.response.clone()
        }

        fn metadata(&self) -> Metadata {
            Metadata::new("mock-hook")
        }
    }

    #[test]
    fn test_builder() {
        let hook = MockHook {
            response: Response::approve(),
        };

        let runner = HookRunnerBuilder::new(hook).with_debug(true).build();

        assert!(runner.config.debug);
    }
}
