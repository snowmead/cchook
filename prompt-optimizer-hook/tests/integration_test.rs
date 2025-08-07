use cchook::{event::Context, Event, EventKind, Hook, SessionInfo, ToolInfo};
use prompt_optimizer_hook::cli::Args;
use prompt_optimizer_hook::hook::PromptOptimizerHook;
use prompt_optimizer_hook::models::OptimizationModel;
use prompt_optimizer_hook::strategies::OptimizationStrategy;

fn create_test_args() -> Args {
    Args {
        openai_api_key: None,
        anthropic_api_key: None,
        xai_api_key: None,
        gemini_api_key: None,
        model: OptimizationModel::OpenAI,
        min_prompt_length: 10,
        enabled: true,
        strategies: vec![
            OptimizationStrategy::Clarity,
            OptimizationStrategy::Technical,
        ],
        debug: false,
        fail_open: true,
        max_prompt_length: 1000,
        test: true, // Use test mode
    }
}

fn create_prompt_submit_event(prompt: &str) -> Event {
    let session = SessionInfo {
        id: "test-session".to_string(),
        transcript_path: "/tmp/test-transcript.jsonl".to_string(),
    };

    Event {
        kind: EventKind::UserPromptSubmit {
            prompt: prompt.to_string(),
            cwd: "/home/test".to_string(),
            additional_context: None,
        },
        tool: None,
        session,
        context: Context::default(),
    }
}

#[tokio::test]
async fn test_hook_processes_user_prompt_submit() {
    let args = create_test_args();
    let hook = PromptOptimizerHook::new(args);

    let event = create_prompt_submit_event("fix the bug");
    let response = hook.process(event, None).await;

    // Should approve and let prompt through
    let json = response.to_json();
    assert_eq!(
        json.get("decision").and_then(|v| v.as_str()),
        Some("approve")
    );
}

#[tokio::test]
async fn test_hook_ignores_other_events() {
    let args = create_test_args();
    let hook = PromptOptimizerHook::new(args);

    let session = SessionInfo {
        id: "test-session".to_string(),
        transcript_path: "/tmp/test-transcript.jsonl".to_string(),
    };

    let event = Event {
        kind: EventKind::PreTool {
            params: serde_json::Value::Object(serde_json::Map::new()),
        },
        tool: Some(ToolInfo {
            name: cchook::ToolName::Bash,
            params: serde_json::Value::Object(serde_json::Map::new()),
        }),
        session,
        context: Context::default(),
    };

    let response = hook.process(event, None).await;
    let json = response.to_json();
    // For non-UserPromptSubmit events, the hook returns approve
    assert_eq!(
        json.get("decision").and_then(|v| v.as_str()),
        Some("approve")
    );
}

#[tokio::test]
async fn test_hook_skips_short_prompts() {
    let args = create_test_args();
    let hook = PromptOptimizerHook::new(args);

    let event = create_prompt_submit_event("hi");
    let response = hook.process(event, None).await;

    // Should approve without optimization
    let json = response.to_json();
    assert_eq!(
        json.get("decision").and_then(|v| v.as_str()),
        Some("approve")
    );
}

#[tokio::test]
async fn test_hook_skips_long_prompts() {
    let mut args = create_test_args();
    args.max_prompt_length = 50;
    let hook = PromptOptimizerHook::new(args);

    let long_prompt = "a".repeat(100);
    let event = create_prompt_submit_event(&long_prompt);
    let response = hook.process(event, None).await;

    // Should approve without optimization
    let json = response.to_json();
    assert_eq!(
        json.get("decision").and_then(|v| v.as_str()),
        Some("approve")
    );
}

#[tokio::test]
async fn test_hook_disabled() {
    let mut args = create_test_args();
    args.enabled = false;
    let hook = PromptOptimizerHook::new(args);

    let event = create_prompt_submit_event("fix the bug");
    let response = hook.process(event, None).await;

    // Should approve without processing
    let json = response.to_json();
    assert_eq!(
        json.get("decision").and_then(|v| v.as_str()),
        Some("approve")
    );
}

#[tokio::test]
async fn test_optimization_strategies() {
    use prompt_optimizer_hook::strategies::build_strategies_prompt;

    let strategies = vec![
        OptimizationStrategy::Clarity,
        OptimizationStrategy::Technical,
        OptimizationStrategy::Security,
    ];

    let prompt = build_strategies_prompt(&strategies);
    assert!(prompt.contains("clarity"));
    assert!(prompt.contains("technical"));
    assert!(prompt.contains("security"));
}

#[tokio::test]
async fn test_needs_optimization() {
    use prompt_optimizer_hook::optimizer::needs_optimization;

    // Vague prompts should need optimization
    assert!(needs_optimization("fix it", 5));
    assert!(needs_optimization("help me", 5));
    assert!(needs_optimization("make it work", 5));

    // Clear prompts with sufficient detail should not need optimization
    // This has 14 words and contains specific context
    assert!(!needs_optimization(
        "Please implement a factorial function in the math module with proper error handling",
        5
    ));

    // This prompt has quality indicators and specific context
    assert!(!needs_optimization(
        "Implement error handling for the database connection module",
        5
    ));

    // Too short prompts should not be optimized
    assert!(!needs_optimization("hi", 10));
}
