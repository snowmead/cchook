use regex::Regex;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct ValidationRule {
    pub pattern: Regex,
    pub message: String,
    pub suggestion: Option<String>,
}

impl ValidationRule {
    pub fn new(
        pattern: &str,
        message: String,
        suggestion: Option<String>,
    ) -> Result<Self, regex::Error> {
        Ok(Self {
            pattern: Regex::new(pattern)?,
            message,
            suggestion,
        })
    }

    pub fn matches(&self, command: &str) -> bool {
        self.pattern.is_match(command)
    }
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ValidationConfig {
    pub rules: Vec<RuleConfig>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RuleConfig {
    pub pattern: String,
    pub message: String,
    pub suggestion: Option<String>,
}

impl Default for ValidationConfig {
    fn default() -> Self {
        Self {
            rules: vec![
                RuleConfig {
                    pattern: r"\bgrep\b".to_string(),
                    message: "Use 'rg' (ripgrep) instead of 'grep' for better performance and features.".to_string(),
                    suggestion: Some("Replace 'grep' with 'rg' in your command.".to_string()),
                },
                RuleConfig {
                    pattern: r"find\s+.*-name".to_string(),
                    message: "Use ripgrep for finding files: 'rg --files | rg pattern' instead of 'find -name'.".to_string(),
                    suggestion: Some("Try 'rg --files | rg <pattern>' for better performance.".to_string()),
                },
            ],
        }
    }
}
