use crate::error::ValidatorError;
#[allow(unused_imports)]
use crate::models::RuleConfig;
use crate::models::{ValidationConfig, ValidationRule};
use std::fs;
use std::path::Path;

pub struct BashValidator {
    rules: Vec<ValidationRule>,
}

impl BashValidator {
    pub fn new(config: ValidationConfig) -> Result<Self, ValidatorError> {
        let mut rules = Vec::new();

        for rule_config in config.rules {
            let rule = ValidationRule::new(
                &rule_config.pattern,
                rule_config.message,
                rule_config.suggestion,
            )?;
            rules.push(rule);
        }

        Ok(Self { rules })
    }

    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, ValidatorError> {
        let content = fs::read_to_string(path)?;
        let config: ValidationConfig = serde_json::from_str(&content)?;
        Self::new(config)
    }

    pub fn with_default_rules() -> Result<Self, ValidatorError> {
        Self::new(ValidationConfig::default())
    }

    pub fn validate(&self, command: &str) -> Result<(), ValidatorError> {
        for rule in &self.rules {
            if rule.matches(command) {
                return Err(ValidatorError::validation_failed(
                    &rule.message,
                    rule.suggestion.clone(),
                ));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_rules_block_grep() {
        let validator = BashValidator::with_default_rules().unwrap();

        assert!(validator.validate("grep pattern file.txt").is_err());
        assert!(validator.validate("cat file.txt | grep pattern").is_err());
        assert!(validator.validate("rg pattern file.txt").is_ok());
    }

    #[test]
    fn test_default_rules_block_find_name() {
        let validator = BashValidator::with_default_rules().unwrap();

        assert!(validator.validate("find . -name '*.txt'").is_err());
        assert!(validator.validate("find /path -name pattern").is_err());
        assert!(validator.validate("find . -type f").is_ok());
        assert!(validator.validate("rg --files | rg '.txt$'").is_ok());
    }

    #[test]
    fn test_custom_rule() {
        let config = ValidationConfig {
            rules: vec![RuleConfig {
                pattern: r"\bls\b".to_string(),
                message: "Use 'exa' instead of 'ls'".to_string(),
                suggestion: Some("Try 'exa' for better output".to_string()),
            }],
        };

        let validator = BashValidator::new(config).unwrap();
        assert!(validator.validate("ls -la").is_err());
        assert!(validator.validate("exa -la").is_ok());
    }
}
