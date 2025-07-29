use serde::{Deserialize, Serialize};
use std::fmt;

/// Optimization strategies for prompts
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OptimizationStrategy {
    /// Make vague prompts more specific
    Clarity,
    /// Add technical context and best practices
    Technical,
    /// Break complex requests into steps
    Decompose,
    /// Inject project-specific context
    Context,
    /// Ensure prompts follow security best practices
    Security,
    /// Add performance considerations
    Performance,
}

impl fmt::Display for OptimizationStrategy {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Clarity => write!(f, "clarity"),
            Self::Technical => write!(f, "technical"),
            Self::Decompose => write!(f, "decompose"),
            Self::Context => write!(f, "context"),
            Self::Security => write!(f, "security"),
            Self::Performance => write!(f, "performance"),
        }
    }
}

impl std::str::FromStr for OptimizationStrategy {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "clarity" => Ok(Self::Clarity),
            "technical" => Ok(Self::Technical),
            "decompose" => Ok(Self::Decompose),
            "context" => Ok(Self::Context),
            "security" => Ok(Self::Security),
            "performance" => Ok(Self::Performance),
            _ => Err(format!("Unknown strategy: {}", s)),
        }
    }
}

impl OptimizationStrategy {
    /// Get the prompt enhancement for this strategy
    pub fn get_prompt_guidance(&self) -> &'static str {
        match self {
            Self::Clarity => {
                "Transform vague requests into crystal-clear instructions. Add specific file paths, \
                 exact function names, concrete success criteria, and step-by-step actions. \
                 Replace ambiguous words like 'fix' or 'improve' with precise technical requirements."
            }
            Self::Technical => {
                "Inject technical excellence into every prompt. Specify coding standards to follow, \
                 design patterns to implement, error handling approaches, testing strategies, \
                 and which Claude Code tools to use (Read, Edit, Bash, etc.). Include commands to run."
            }
            Self::Decompose => {
                "Break complex requests into manageable, sequential steps that Claude Code can execute. \
                 Structure as: 1) Analyze/search phase using Grep/Read, 2) Planning phase, \
                 3) Implementation using Edit/Write, 4) Testing with Bash, 5) Verification steps."
            }
            Self::Context => {
                "Enrich prompts with project-specific context. Reference existing files to examine, \
                 patterns to follow, dependencies to use, and conventions to maintain. \
                 Tell Claude Code exactly where to look and what to emulate."
            }
            Self::Security => {
                "Embed security-first thinking into every prompt. Explicitly request input validation, \
                 authentication checks, SQL injection prevention, XSS protection, secure password handling, \
                 and proper error messages that don't leak sensitive information."
            }
            Self::Performance => {
                "Add performance consciousness to prompts. Request Big-O analysis, caching strategies, \
                 database query optimization, lazy loading, pagination for large datasets, \
                 and benchmarking commands to measure improvements."
            }
        }
    }
}

/// Build a strategies string for the optimization prompt
pub fn build_strategies_prompt(strategies: &[OptimizationStrategy]) -> String {
    if strategies.is_empty() {
        return String::from("Optimize for clarity and completeness.");
    }

    let strategy_descriptions: Vec<String> = strategies
        .iter()
        .map(|s| format!("- {}: {}", s, s.get_prompt_guidance()))
        .collect();

    format!(
        "Apply these optimization strategies:\n{}",
        strategy_descriptions.join("\n")
    )
}
