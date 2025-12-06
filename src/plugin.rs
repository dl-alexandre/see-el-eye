use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Strategy for parsing introspection command output
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ParseStrategy {
    /// Parse output as JSON
    Json,
    /// Parse output as newline-separated lines
    Lines,
    /// No parsing required
    #[default]
    None,
}

/// Configuration for a single intent (build, test, run, etc.)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Intent {
    /// Command and arguments as a single Vec (e.g., ["cargo", "build"])
    pub command: Vec<String>,
    /// Optional description of what this intent does
    pub description: Option<String>,
    /// Strategy for parsing command output
    #[serde(default)]
    pub parse: ParseStrategy,
    /// Timeout in seconds for this command
    #[serde(default)]
    pub timeout_seconds: Option<u64>,
    /// Environment variables to set for this command
    #[serde(default)]
    pub env: Option<HashMap<String, String>>,
}

impl Intent {
    pub fn validate(&self) -> Result<(), String> {
        if self.command.is_empty() {
            return Err("Intent command cannot be empty".to_string());
        }
        if self.command[0].is_empty() {
            return Err("Intent command executable name cannot be empty".to_string());
        }
        Ok(())
    }
}

/// Detection rules for identifying projects of this ecosystem type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectionRules {
    /// Manifest filenames to detect (e.g., "Cargo.toml", "package.json")
    pub files: Vec<String>,
    /// Optional file patterns (glob-style)
    pub patterns: Option<Vec<String>>,
}

impl DetectionRules {
    pub fn validate(&self) -> Result<(), String> {
        if self.files.is_empty() {
            return Err("DetectionRules files cannot be empty".to_string());
        }
        for file in &self.files {
            if file.is_empty() {
                return Err("DetectionRules file entry cannot be empty".to_string());
            }
        }
        Ok(())
    }
}

/// A plugin that defines how to detect and introspect an ecosystem
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plugin {
    /// Unique identifier for the plugin
    pub id: String,
    /// Human-readable name
    pub name: String,
    /// Ecosystem/language name (e.g., "Rust", "JavaScript", "Python")
    pub language: String,
    /// Rules for detecting projects of this ecosystem type
    pub detection: DetectionRules,
    /// Intents (named operations) for this ecosystem
    pub intents: HashMap<String, Intent>,
}

impl Plugin {
    pub fn validate(&self) -> Result<(), String> {
        if self.id.is_empty() {
            return Err("Plugin id cannot be empty".to_string());
        }
        if self.name.is_empty() {
            return Err("Plugin name cannot be empty".to_string());
        }
        if self.language.is_empty() {
            return Err("Plugin language cannot be empty".to_string());
        }

        self.detection.validate()?;

        if self.intents.is_empty() {
            return Err("Plugin intents cannot be empty".to_string());
        }

        for (intent_name, intent) in &self.intents {
            if intent_name.is_empty() {
                return Err("Intent name cannot be empty".to_string());
            }
            intent.validate()?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_intent() -> Intent {
        Intent {
            command: vec!["cargo".to_string(), "metadata".to_string()],
            description: None,
            parse: ParseStrategy::Json,
            timeout_seconds: None,
            env: None,
        }
    }

    #[test]
    fn test_valid_intent() {
        let intent = create_test_intent();
        assert!(intent.validate().is_ok());
    }

    #[test]
    fn test_invalid_intent_empty_command() {
        let intent = Intent {
            command: vec![],
            description: None,
            parse: ParseStrategy::Json,
            timeout_seconds: None,
            env: None,
        };
        assert!(intent.validate().is_err());
    }

    #[test]
    fn test_intent_with_env_and_timeout() {
        let mut env = HashMap::new();
        env.insert("RUST_BACKTRACE".to_string(), "1".to_string());

        let intent = Intent {
            command: vec!["cargo".to_string(), "test".to_string()],
            description: Some("Run tests".to_string()),
            parse: ParseStrategy::Lines,
            timeout_seconds: Some(60),
            env: Some(env),
        };

        assert!(intent.validate().is_ok());
        assert_eq!(intent.timeout_seconds, Some(60));
        assert_eq!(intent.description, Some("Run tests".to_string()));
    }

    #[test]
    fn test_valid_detection_rules() {
        let rules = DetectionRules {
            files: vec!["Cargo.toml".to_string()],
            patterns: None,
        };
        assert!(rules.validate().is_ok());
    }

    #[test]
    fn test_invalid_detection_rules_empty_files() {
        let rules = DetectionRules {
            files: vec![],
            patterns: None,
        };
        assert!(rules.validate().is_err());
    }

    #[test]
    fn test_valid_plugin() {
        let mut intents = HashMap::new();
        intents.insert("introspect".to_string(), create_test_intent());

        let plugin = Plugin {
            id: "rust".to_string(),
            name: "Rust".to_string(),
            language: "Rust".to_string(),
            detection: DetectionRules {
                files: vec!["Cargo.toml".to_string()],
                patterns: None,
            },
            intents,
        };

        assert!(plugin.validate().is_ok());
    }

    #[test]
    fn test_invalid_plugin_empty_id() {
        let mut intents = HashMap::new();
        intents.insert("introspect".to_string(), create_test_intent());

        let plugin = Plugin {
            id: "".to_string(),
            name: "Test".to_string(),
            language: "Test".to_string(),
            detection: DetectionRules {
                files: vec!["test.txt".to_string()],
                patterns: None,
            },
            intents,
        };

        assert!(plugin.validate().is_err());
    }

    #[test]
    fn test_invalid_plugin_empty_intents() {
        let plugin = Plugin {
            id: "test".to_string(),
            name: "Test".to_string(),
            language: "Test".to_string(),
            detection: DetectionRules {
                files: vec!["test.txt".to_string()],
                patterns: None,
            },
            intents: HashMap::new(),
        };

        assert!(plugin.validate().is_err());
    }

    #[test]
    fn test_plugin_with_multiple_intents() {
        let mut intents = HashMap::new();
        intents.insert(
            "introspect".to_string(),
            Intent {
                command: vec!["cargo".to_string(), "metadata".to_string()],
                description: Some("Get metadata".to_string()),
                parse: ParseStrategy::Json,
                timeout_seconds: Some(30),
                env: None,
            },
        );
        intents.insert(
            "build".to_string(),
            Intent {
                command: vec!["cargo".to_string(), "build".to_string()],
                description: Some("Build project".to_string()),
                parse: ParseStrategy::None,
                timeout_seconds: Some(300),
                env: None,
            },
        );

        let plugin = Plugin {
            id: "rust".to_string(),
            name: "Rust".to_string(),
            language: "Rust".to_string(),
            detection: DetectionRules {
                files: vec!["Cargo.toml".to_string()],
                patterns: None,
            },
            intents,
        };

        assert!(plugin.validate().is_ok());
        assert_eq!(plugin.intents.len(), 2);
    }
}
