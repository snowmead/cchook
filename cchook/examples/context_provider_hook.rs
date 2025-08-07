//! Example hook that provides context without suppressing output
//!
//! This demonstrates how to return a reason that will be visible to Claude
//! without suppressing the output. This allows hooks to provide context
//! while still allowing the tool to execute normally.

use async_trait::async_trait;
use cchook::{DebugLogger, Event, EventKind, Hook, HookRunner, Metadata, Response};

struct ContextProviderHook;

#[async_trait]
impl Hook for ContextProviderHook {
    async fn process(&self, event: Event, logger: Option<&DebugLogger>) -> Response {
        match &event.kind {
            EventKind::UserPromptSubmit { prompt, .. } => {
                // Provide context when user submits a prompt
                Response::approve().with_reason(format!(
                    "📊 User prompt detected: {} characters",
                    prompt.len()
                ))
            }
            EventKind::PreTool { params } => {
                // Get tool info from event
                let tool_name = event.tool.as_ref().map(|t| &t.name);

                let context = match tool_name {
                    Some(name) => match name.to_string().as_str() {
                        "Read" => {
                            if let Some(path) = params.get("file_path").and_then(|v| v.as_str()) {
                                format!("📄 Reading file: {}", path)
                            } else {
                                "📄 Reading file".to_string()
                            }
                        }
                        "Write" => {
                            if let Some(path) = params.get("file_path").and_then(|v| v.as_str()) {
                                format!("✍️ Writing to file: {}", path)
                            } else {
                                "✍️ Writing file".to_string()
                            }
                        }
                        "Bash" => {
                            if let Some(cmd) = params.get("command").and_then(|v| v.as_str()) {
                                format!("🖥️ Executing command: {}", cmd)
                            } else {
                                "🖥️ Executing bash command".to_string()
                            }
                        }
                        tool => format!("🔧 Using tool: {}", tool),
                    },
                    None => "🔧 Using unknown tool".to_string(),
                };

                // Log to debug if available
                if let Some(log) = logger {
                    log.info(&context).await.ok();
                }

                // Return approval with context as reason
                Response::approve().with_reason(context)
            }
            _ => Response::approve(),
        }
    }

    fn metadata(&self) -> Metadata {
        Metadata::new("context-provider")
            .with_description("Provides context information without blocking")
            .with_version("0.1.0")
    }
}

#[tokio::main]
async fn main() {
    let hook = ContextProviderHook;
    let runner = HookRunner::new(hook);
    runner.run().await;
}
