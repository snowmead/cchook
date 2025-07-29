//! Example demonstrating SessionStart hook usage

use async_trait::async_trait;
use cchook::{approve, DebugLogger, Event, EventKind, Hook, HookRunner, Metadata, Response};

/// A hook that demonstrates handling SessionStart events
struct SessionStartLogger;

#[async_trait]
impl Hook for SessionStartLogger {
    async fn process(&self, event: Event, logger: Option<&DebugLogger>) -> Response {
        if let Some(log) = logger {
            log.info("Received SessionStart event").await.ok();
        }

        match event.kind {
            EventKind::SessionStart { ref source } => {
                if let Some(log) = logger {
                    log.info(&format!("Session start source: {}", source))
                        .await
                        .ok();
                }

                match source.as_str() {
                    "startup" => {
                        println!("🚀 Claude Code is starting up");
                        println!("Session ID: {}", event.session.id);
                        println!("Transcript: {}", event.session.transcript_path);
                    }
                    "resume" => {
                        println!("🔄 Resuming Claude Code session");
                        println!("Session ID: {}", event.session.id);
                    }
                    "clear" => {
                        println!("🧹 Clearing Claude Code session");
                        println!("Session ID: {}", event.session.id);
                    }
                    _ => {
                        println!("ℹ️ Unknown session start source: {}", source);
                    }
                }
            }
            _ => {
                println!("ℹ️ Non-SessionStart event: {:?}", event.kind);
            }
        }

        approve!()
    }

    fn metadata(&self) -> Metadata {
        Metadata::new("session-start-logger")
            .with_description("Demonstrates SessionStart event handling")
    }

    async fn initialize(&self) -> anyhow::Result<()> {
        println!("🚀 SessionStart hook initialized");
        Ok(())
    }

    async fn cleanup(&self) -> anyhow::Result<()> {
        println!("✅ SessionStart hook cleanup complete");
        Ok(())
    }
}

#[tokio::main]
async fn main() {
    println!("SessionStart hook example");
    println!("This example demonstrates handling SessionStart events");

    let hook = SessionStartLogger;
    HookRunner::new(hook).run().await;
}
