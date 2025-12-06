use crate::plugin::{Intent, Plugin};
use crate::subprocess::SubprocessRunner;
use anyhow::{Result, anyhow};
use serde_json::{Value, json};

/// Execute plugin introspection sequentially
pub struct PluginIntrospector {
    runner: SubprocessRunner,
}

impl PluginIntrospector {
    /// Create a new introspector with the specified timeout (in seconds)
    pub fn new(timeout_secs: u64) -> Self {
        PluginIntrospector {
            runner: SubprocessRunner::new(timeout_secs),
        }
    }

    /// Introspect a single plugin, executing its introspect intent
    pub fn introspect_plugin(&self, plugin: &Plugin) -> Result<Value> {
        let introspect_intent = plugin
            .intents
            .get("introspect")
            .ok_or_else(|| anyhow!("Plugin '{}' has no introspect intent", plugin.id))?;

        self.execute_intent(&plugin.id, introspect_intent)
    }

    /// Execute a specific intent and return the result
    pub fn execute_intent(&self, plugin_id: &str, intent: &Intent) -> Result<Value> {
        if intent.command.is_empty() {
            return Err(anyhow!("Intent command is empty"));
        }

        let cmd = &intent.command[0];
        let args: Vec<&str> = intent.command[1..].iter().map(|s| s.as_str()).collect();

        // Use intent-specific timeout if provided, otherwise use default
        let timeout = intent.timeout_seconds.unwrap_or(30);

        let output = self
            .runner
            .execute_with_timeout(cmd, &args, timeout)
            .map_err(|e| anyhow!("Failed to execute intent for plugin '{}': {}", plugin_id, e))?;

        let stdout = String::from_utf8_lossy(&output.stdout);

        // Parse output based on strategy
        let result = match &intent.parse {
            crate::plugin::ParseStrategy::Json => {
                let parsed = serde_json::from_str::<Value>(&stdout)
                    .unwrap_or_else(|_| {
                        json!({
                            "plugin_id": plugin_id,
                            "raw_output": stdout.to_string()
                        })
                    });
                
                // Special handling for Rust cargo metadata: extract only key fields
                if plugin_id == "rust" && parsed.is_object() {
                    self.extract_rust_metadata(&parsed)
                } else {
                    parsed
                }
            }
            crate::plugin::ParseStrategy::Lines => {
                let lines: Vec<&str> = stdout.lines().collect();
                json!({
                    "plugin_id": plugin_id,
                    "lines": lines
                })
            }
            crate::plugin::ParseStrategy::None => {
                let stdout_str = stdout.to_string();
                let stderr_str = String::from_utf8_lossy(&output.stderr);
                
                if !stdout_str.trim().is_empty() {
                    print!("{}", stdout_str);
                }
                if !stderr_str.trim().is_empty() {
                    eprint!("{}", stderr_str);
                }
                
                json!({
                    "plugin_id": plugin_id,
                    "exit_code": output.status.code().unwrap_or(-1)
                })
            }
        };

        Ok(result)
    }

    /// Extract clean Rust metadata from cargo metadata output
    fn extract_rust_metadata(&self, metadata: &Value) -> Value {
        let mut clean = json!({});
        
        // Extract main package info
        if let Some(packages) = metadata.get("packages").and_then(|p| p.as_array()) {
            if let Some(main_pkg) = packages.first() {
                if let Some(name) = main_pkg.get("name") {
                    clean["name"] = name.clone();
                }
                if let Some(version) = main_pkg.get("version") {
                    clean["version"] = version.clone();
                }
                if let Some(edition) = main_pkg.get("edition") {
                    clean["edition"] = edition.clone();
                }
                if let Some(description) = main_pkg.get("description") {
                    if !description.is_null() {
                        clean["description"] = description.clone();
                    }
                }
                // Count dependencies
                if let Some(deps) = main_pkg.get("dependencies").and_then(|d| d.as_array()) {
                    clean["dependency_count"] = json!(deps.len());
                }
            }
        }
        
        // Extract workspace info if present
        if let Some(workspace_root) = metadata.get("workspace_root") {
            clean["workspace_root"] = workspace_root.clone();
        }
        
        clean
    }

    /// Introspect multiple plugins in parallel
    pub fn introspect_plugins(&self, plugins: &[Plugin]) -> Result<Vec<(String, Value)>> {
        use rayon::prelude::*;

        let results: Result<Vec<(String, Value)>> = plugins
            .par_iter()
            .map(|plugin| {
                let result = self.introspect_plugin(plugin)?;
                Ok((plugin.id.clone(), result))
            })
            .collect();

        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin::{DetectionRules, Intent, ParseStrategy};
    use std::collections::HashMap;

    fn create_test_plugin(id: &str, command: Vec<&str>) -> Plugin {
        let mut intents = HashMap::new();
        intents.insert(
            "introspect".to_string(),
            Intent {
                command: command.iter().map(|s| s.to_string()).collect(),
                description: None,
                parse: ParseStrategy::None,
                timeout_seconds: Some(5),
                env: None,
            },
        );

        Plugin {
            id: id.to_string(),
            name: id.to_string(),
            language: id.to_string(),
            detection: DetectionRules {
                files: vec![id.to_string()],
                patterns: None,
            },
            intents,
        }
    }

    #[test]
    fn test_introspect_single_plugin() {
        let introspector = PluginIntrospector::new(5);
        let plugin = create_test_plugin("test", vec!["echo", "hello"]);

        let result = introspector
            .introspect_plugin(&plugin)
            .expect("Introspection failed");
        assert!(result.is_object());
    }

    #[test]
    fn test_introspect_multiple_plugins_sequentially() {
        let introspector = PluginIntrospector::new(5);
        let plugins = vec![
            create_test_plugin("test1", vec!["echo", "output1"]),
            create_test_plugin("test2", vec!["echo", "output2"]),
        ];

        let results = introspector
            .introspect_plugins(&plugins)
            .expect("Introspection failed");
        assert_eq!(results.len(), 2);
        assert_eq!(results[0].0, "test1");
        assert_eq!(results[1].0, "test2");
    }

    #[test]
    fn test_introspect_plugin_without_introspect_intent() {
        let introspector = PluginIntrospector::new(5);
        let plugin = Plugin {
            id: "test".to_string(),
            name: "test".to_string(),
            language: "test".to_string(),
            detection: DetectionRules {
                files: vec!["test".to_string()],
                patterns: None,
            },
            intents: HashMap::new(),
        };

        let result = introspector.introspect_plugin(&plugin);
        assert!(result.is_err());
        assert!(
            result
                .unwrap_err()
                .to_string()
                .contains("no introspect intent")
        );
    }

    #[test]
    fn test_introspect_plugin_with_timeout() {
        let introspector = PluginIntrospector::new(1);
        let plugin = create_test_plugin("test", vec!["sleep", "10"]);

        let result = introspector.introspect_plugin(&plugin);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("timed out"));
    }

    #[test]
    fn test_parse_json_output() {
        let introspector = PluginIntrospector::new(5);
        let mut intents = HashMap::new();
        intents.insert(
            "introspect".to_string(),
            Intent {
                command: vec!["echo".to_string(), r#"{"test": "value"}"#.to_string()],
                description: None,
                parse: ParseStrategy::Json,
                timeout_seconds: Some(5),
                env: None,
            },
        );

        let plugin = Plugin {
            id: "test".to_string(),
            name: "test".to_string(),
            language: "test".to_string(),
            detection: DetectionRules {
                files: vec!["test".to_string()],
                patterns: None,
            },
            intents,
        };

        let result = introspector
            .introspect_plugin(&plugin)
            .expect("Introspection failed");
        // The result should be parsed as JSON
        assert!(result.is_object());
    }

    #[test]
    fn test_parse_lines_output() {
        let introspector = PluginIntrospector::new(5);
        let mut intents = HashMap::new();
        intents.insert(
            "introspect".to_string(),
            Intent {
                command: vec!["echo".to_string(), "line1\nline2".to_string()],
                description: None,
                parse: ParseStrategy::Lines,
                timeout_seconds: Some(5),
                env: None,
            },
        );

        let plugin = Plugin {
            id: "test".to_string(),
            name: "test".to_string(),
            language: "test".to_string(),
            detection: DetectionRules {
                files: vec!["test".to_string()],
                patterns: None,
            },
            intents,
        };

        let result = introspector
            .introspect_plugin(&plugin)
            .expect("Introspection failed");
        // The result should contain lines
        assert!(result.is_object());
        assert!(result.get("lines").is_some());
    }
}
