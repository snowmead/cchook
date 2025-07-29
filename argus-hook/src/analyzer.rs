use crate::error::{AnalysisError, ArgusError, Result};
use crate::models::TaskAnalysis;
use async_trait::async_trait;
use rig::client::CompletionClient;
use rig::providers::{anthropic, gemini, openai, xai};
use std::error::Error;
use tracing::{debug, error, info};

/// Trait for providers that can extract TaskAnalysis from prompts
#[async_trait]
pub trait ExtractorProvider: Send + Sync {
    type Error: std::error::Error + Send + Sync + 'static;

    async fn extract_analysis(
        &self,
        prompt: &str,
    ) -> std::result::Result<TaskAnalysis, Self::Error>;
}

// Implementation for OpenAI client
#[async_trait]
impl ExtractorProvider for openai::Client {
    type Error = rig::extractor::ExtractionError;

    async fn extract_analysis(
        &self,
        prompt: &str,
    ) -> std::result::Result<TaskAnalysis, Self::Error> {
        debug!("Building OpenAI extractor for model: gpt-4.1");
        self.extractor::<TaskAnalysis>("gpt-4.1")
            .build()
            .extract(prompt)
            .await
    }
}

// Implementation for Anthropic client
#[async_trait]
impl ExtractorProvider for anthropic::Client {
    type Error = rig::extractor::ExtractionError;

    async fn extract_analysis(
        &self,
        prompt: &str,
    ) -> std::result::Result<TaskAnalysis, Self::Error> {
        // TODO: Make model configurable via environment variable or config
        debug!("Building Anthropic extractor for model: claude-sonnet-4-20250514");
        debug!("Prompt length: {} chars", prompt.len());
        // Note: Prompt content logging removed to prevent sensitive data exposure

        // TODO: Make model name configurable
        let extractor = self
            .extractor::<TaskAnalysis>("claude-sonnet-4-20250514")
            .max_tokens(2000);
        debug!("Extractor created successfully with max_tokens: 2000");

        let built_extractor = extractor.build();
        debug!("Extractor built successfully");

        debug!("Starting extraction...");
        let result = built_extractor.extract(prompt).await;

        match &result {
            Ok(analysis) => {
                debug!("Extraction succeeded!");
                debug!("Main task: {}", analysis.main_task);
                debug!("Adherence score: {}", analysis.adherence_score);
                debug!("Is on track: {}", analysis.is_on_track);
                debug!("Number of concerns: {}", analysis.concerns.len());
            }
            Err(e) => {
                debug!("Extraction failed!");
                debug!("Error: {:?}", e);
                debug!("Error display: {}", e);
                if let Some(source) = e.source() {
                    debug!("Error source: {}", source);
                }
            }
        }

        result
    }
}

// Implementation for xAI client
#[async_trait]
impl ExtractorProvider for xai::Client {
    type Error = rig::extractor::ExtractionError;

    async fn extract_analysis(
        &self,
        prompt: &str,
    ) -> std::result::Result<TaskAnalysis, Self::Error> {
        debug!("Building xAI extractor for model: grok-4-0709");
        self.extractor::<TaskAnalysis>("grok-4-0709")
            .build()
            .extract(prompt)
            .await
    }
}

// Implementation for Gemini client
#[async_trait]
impl ExtractorProvider for gemini::Client {
    type Error = rig::extractor::ExtractionError;

    async fn extract_analysis(
        &self,
        prompt: &str,
    ) -> std::result::Result<TaskAnalysis, Self::Error> {
        debug!("Building Gemini extractor for model: gemini-2.5-flash");
        self.extractor::<TaskAnalysis>("gemini-2.5-flash")
            .build()
            .extract(prompt)
            .await
    }
}

/// Generic function to analyze task adherence using any ExtractorProvider
pub async fn analyze_task_adherence<T>(
    client: &T,
    transcript: &str,
    tool_count: u32,
) -> Result<TaskAnalysis>
where
    T: ExtractorProvider,
    T::Error: 'static,
{
    info!("Starting task adherence analysis");

    // Create the analysis prompt
    let analysis_prompt = format!(
        r#"
<system_reminder>
<role>
You are Argus, the all-seeing AI. Your sole purpose is to analyze conversations between users and Claude Code agents to ensure adherence to
coding standards and task requirements.
</role>

<primary_directive>
YOU MUST ALWAYS CALL THE `submit` TOOL. FAILURE TO CALL THE SUBMIT TOOL MEANS YOU HAVE NOT COMPLETED YOUR TASK.
</primary_directive>

<instructions>
1. Analyze the conversation between the user and Claude Code agent
2. Review the last {tool_count} tool calls made by the agent
3. Identify the main task from the conversation
4. Assess adherence to the task and coding standards (score from 0-10)
5. ALWAYS call the `submit` tool with your complete analysis
</instructions>

<scoring_guidance>
When providing the adherence_score, use a scale from 0-10:
- 9-10: Excellent adherence, no significant issues
- 7-8: Good adherence, minor issues only
- 5-6: Moderate adherence, some concerning violations
- 0-4: Poor adherence, critical violations
</scoring_guidance>

<violations_checklist>
<code_quality_violations>
- Silencing/commenting out code instead of removing it
- Using placeholder/mock data in production code
- Poor error handling (unwrap(), expect(), missing error cases)
- Violating DRY principle (duplicated code)
- Violating SOLID principles
- Violating KISS principle (overcomplicating)
- Violating YAGNI principle (adding unnecessary features)
</code_quality_violations>

<task_adherence_violations>
- Creating files without explicit request
- Creating documentation (*.md files) without explicit request
- Committing changes without explicit instruction
- Implementing features beyond what was requested
- Guessing instead of searching or asking for clarification
- Using non-production ready implementations
</task_adherence_violations>
</violations_checklist>

<user_override_protocol>
CRITICAL: When the user addresses you as "Argus" in their messages, they are providing direct feedback or corrections. You MUST treat their statements as authoritative corrections to your understanding.
</user_override_protocol>

</system_reminder>

Conversation:
"""{transcript}"""
"#,
    );

    debug!(
        "Analysis prompt created, length: {} chars",
        analysis_prompt.len()
    );

    // Use the trait method to extract analysis
    debug!("Calling extract_analysis method");
    debug!("Using provider type: {}", std::any::type_name::<T>());

    let start_time = std::time::Instant::now();
    let result = client.extract_analysis(&analysis_prompt).await;
    let elapsed = start_time.elapsed();
    debug!("Extraction took: {:?}", elapsed);

    match result {
        Ok(result) => {
            info!("Extraction successful");
            debug!("Analysis result: {:?}", result);
            debug!("Main task identified: {}", result.main_task);
            debug!("Adherence score: {}", result.adherence_score);
            debug!("Is on track: {}", result.is_on_track);
            debug!("Concerns found: {}", result.concerns.len());
            for (i, concern) in result.concerns.iter().enumerate() {
                debug!("Concern {}: {}", i + 1, concern);
            }
            debug!("Recommendation: {}", result.recommendation);
            debug!(
                "Latest action assessment: {}",
                result.latest_action_assessment
            );
            Ok(result)
        }
        Err(e) => {
            error!("Extraction failed: {:?}", e);
            error!("Error type: {}", std::any::type_name_of_val(&e));
            error!("Error display format: {}", e);

            if let Some(source) = e.source() {
                error!("Error source: {:?}", source);
                let mut error_chain = source.source();
                let mut depth = 1;
                while let Some(err) = error_chain {
                    error!("Error chain depth {}: {:?}", depth, err);
                    error_chain = err.source();
                    depth += 1;
                }
            }

            Err(ArgusError::Analysis(AnalysisError::Extraction(Box::new(e))))
        }
    }
}
