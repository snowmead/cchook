use crate::error::ValidatorError;
use crate::validator::BashValidator;
use async_trait::async_trait;
use cchook::{approve, block_policy, DebugLogger, Event, Hook, Metadata, Response};
use tracing::{debug, info, warn};

pub struct BashValidatorHook {
    validator: BashValidator,
    enabled: bool,
    fail_open: bool,
}

impl BashValidatorHook {
    pub fn new(validator: BashValidator, enabled: bool, fail_open: bool) -> Self {
        Self {
            validator,
            enabled,
            fail_open,
        }
    }
}

#[async_trait]
impl Hook for BashValidatorHook {
    async fn process(&self, event: Event, logger: Option<&DebugLogger>) -> Response {
        // Log if debug logger available
        if let Some(log) = logger {
            if let Some(tool) = &event.tool {
                log.debug(format!("Processing event for tool: {:?}", tool.name))
                    .await
                    .ok();
            }
        }

        // Skip validation if disabled
        if !self.enabled {
            debug!("Bash validator is disabled, continuing");
            return approve!();
        }

        // Only process Bash tool calls in PreTool events
        let tool = match &event.tool {
            Some(t) => t,
            None => {
                debug!("No tool info in event, continuing");
                return approve!();
            }
        };
        
        if !event.is_pre_tool() || tool.name != cchook::ToolName::Bash {
            debug!(
                "Tool is not Bash ({:?}) or not PreTool event, continuing",
                tool.name
            );
            return approve!();
        }

        // Extract command from tool parameters
        let params = match event.tool_params() {
            Some(p) => p,
            None => {
                warn!("No parameters in PreTool event");
                return approve!();
            }
        };

        let command = match params.get("command").and_then(|v| v.as_str()) {
            Some(cmd) => cmd,
            None => {
                warn!("No command found in Bash tool params");
                if let Some(log) = logger {
                    log.warn("Bash tool called without command parameter")
                        .await
                        .ok();
                }
                return approve!();
            }
        };

        debug!("Validating bash command: {}", command);
        if let Some(log) = logger {
            log.info(format!("Validating command: {}", command))
                .await
                .ok();
        }

        // Validate the command
        match self.validator.validate(command) {
            Ok(()) => {
                debug!("Command passed validation");
                if let Some(log) = logger {
                    log.debug("Command validation passed").await.ok();
                }
                approve!()
            }
            Err(ValidatorError::ValidationFailed {
                message,
                suggestion,
            }) => {
                info!("Command blocked: {}", message);

                let mut block_message = format!("❌ {}", message);
                if let Some(suggest) = suggestion {
                    block_message.push_str(&format!("\n\n💡 {}", suggest));
                }

                if let Some(log) = logger {
                    log.warn(format!("Blocking command: {}", message))
                        .await
                        .ok();
                }

                block_policy!("{}", block_message)
            }
            Err(e) => {
                warn!("Validation error: {}", e);

                if let Some(log) = logger {
                    log.error(format!("Validation error: {}", e)).await.ok();
                }

                if self.fail_open {
                    warn!("Fail-open mode enabled, allowing command despite error");
                    approve!().with_user_message(format!("Validation error (fail-open): {}", e))
                } else {
                    block_policy!("Validation error: {}", e)
                }
            }
        }
    }

    fn metadata(&self) -> Metadata {
        Metadata::new("bash-validator-hook")
            .with_description("Validates bash commands for best practices")
            .with_version(env!("CARGO_PKG_VERSION"))
    }
}
