use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Available AI models for optimization
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OptimizationModel {
    OpenAI,
    Anthropic,
    Grok,
    Gemini,
}

impl fmt::Display for OptimizationModel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OpenAI => write!(f, "openai"),
            Self::Anthropic => write!(f, "anthropic"),
            Self::Grok => write!(f, "grok"),
            Self::Gemini => write!(f, "gemini"),
        }
    }
}

impl std::str::FromStr for OptimizationModel {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "openai" => Ok(Self::OpenAI),
            "anthropic" => Ok(Self::Anthropic),
            "grok" | "xai" => Ok(Self::Grok),
            "gemini" | "google" => Ok(Self::Gemini),
            _ => Err(format!("Unknown model: {}", s)),
        }
    }
}

/// Result of prompt optimization analysis
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct OptimizationResult {
    /// The optimized prompt
    pub optimized_prompt: String,

    /// Explanation of changes made
    pub explanation: String,

    /// Confidence score (0-10) in the optimization
    pub confidence_score: u8,

    /// List of improvements made
    pub improvements: Vec<String>,

    /// Whether the original prompt was clear enough
    pub original_was_clear: bool,

    /// Suggested follow-up questions
    pub follow_up_questions: Vec<String>,
}

impl Default for OptimizationResult {
    fn default() -> Self {
        Self {
            optimized_prompt: String::new(),
            explanation: String::new(),
            confidence_score: 0,
            improvements: Vec::new(),
            original_was_clear: true,
            follow_up_questions: Vec::new(),
        }
    }
}
