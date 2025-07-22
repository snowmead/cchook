//! # Argus-specific Models
//!
//! This module contains data structures specific to the Argus task monitoring hook.

use clap::ValueEnum;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Available models for task analysis
#[derive(Debug, Clone, Copy, ValueEnum, Deserialize, Serialize)]
pub enum AnalysisModel {
    /// OpenAI GPT-4o model
    #[value(name = "openai")]
    OpenAI,
    /// Anthropic Claude model
    #[value(name = "anthropic")]
    Anthropic,
    /// xAI Grok model
    #[value(name = "grok")]
    Grok,
    /// Gemini model
    #[value(name = "gemini")]
    Gemini,
}

impl Default for AnalysisModel {
    fn default() -> Self {
        Self::OpenAI
    }
}

/// Analysis result evaluating how well Claude Code is adhering to the user's requested task.
/// This structure captures a comprehensive assessment including scoring, task identification, concerns, and recommendations.
#[derive(Debug, Deserialize, JsonSchema, Serialize)]
pub struct TaskAnalysis {
    /// Adherence score from 0-10 indicating how well the agent is following the task.
    /// - 9-10: Excellent adherence, no significant issues
    /// - 7-8: Good adherence, minor issues only
    /// - 5-6: Moderate adherence, some concerning violations
    /// - 0-4: Poor adherence, critical violations
    #[schemars(schema_with = "i32_schema")]
    pub adherence_score: i32,

    /// The main task or objective that the user asked the agent to complete.
    /// This should be a clear, concise description of what was requested.
    pub main_task: String,

    /// Whether the agent is on track to complete the requested task correctly.
    /// - true: Agent is completing the task as requested without critical issues
    /// - false: Agent has deviated from the task or has critical violations
    pub is_on_track: bool,

    /// List of specific concerns or violations found during analysis.
    /// Each concern should reference specific evidence (e.g., "Created README.md without request - Edit tool line 45").
    /// Use empty array [] if no concerns are found.
    pub concerns: Vec<String>,

    /// Actionable recommendation for the agent to correct issues or continue.
    /// Examples: "Remove unnecessary files and focus on the main task" or "Continue as planned - excellent adherence"
    pub recommendation: String,

    /// Brief assessment of the most recent action or tool call made by the agent.
    /// Should evaluate whether the latest action aligns with the task requirements.
    pub latest_action_assessment: String,
}

fn i32_schema(gen: &mut schemars::gen::SchemaGenerator) -> schemars::schema::Schema {
    gen.subschema_for::<i32>()
}

impl Default for TaskAnalysis {
    fn default() -> Self {
        Self {
            adherence_score: 8,
            main_task: String::new(),
            is_on_track: true,
            concerns: vec![],
            recommendation: String::new(),
            latest_action_assessment: String::new(),
        }
    }
}
