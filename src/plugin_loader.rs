use crate::builtin_plugins;
use crate::plugin::Plugin;
use anyhow::{Result, anyhow};
use serde_yaml;

pub struct PluginLoader;

impl PluginLoader {
    /// Load all built-in plugins, validating YAML on load
    pub fn load_builtin_plugins() -> Result<Vec<Plugin>> {
        let mut plugins = Vec::new();

        for yaml_str in builtin_plugins::builtin_plugins() {
            let plugin = Self::load_plugin_from_yaml(yaml_str)?;
            plugins.push(plugin);
        }

        Ok(plugins)
    }

    /// Load a single plugin from YAML string, with validation
    pub fn load_plugin_from_yaml(yaml: &str) -> Result<Plugin> {
        let plugin: Plugin = serde_yaml::from_str(yaml)
            .map_err(|e| anyhow!("Failed to parse plugin YAML: {}", e))?;

        plugin
            .validate()
            .map_err(|e| anyhow!("Plugin validation failed: {}", e))?;

        Ok(plugin)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_builtin_plugins() {
        let plugins = PluginLoader::load_builtin_plugins().expect("Failed to load plugins");

        assert_eq!(plugins.len(), 5);

        let ids: Vec<String> = plugins.iter().map(|p| p.id.clone()).collect();
        assert!(ids.contains(&"rust".to_string()));
        assert!(ids.contains(&"node".to_string()));
        assert!(ids.contains(&"python".to_string()));
        assert!(ids.contains(&"swift".to_string()));
        assert!(ids.contains(&"go".to_string()));
    }

    #[test]
    fn test_load_rust_plugin() {
        let yaml = r#"
id: rust
name: Rust
language: Rust
detection:
  files:
    - Cargo.toml
  patterns: null
intents:
  introspect:
    command:
      - cargo
      - metadata
    description: Get Rust metadata
    parse: json
    timeout_seconds: 30
    env: null
"#;

        let plugin = PluginLoader::load_plugin_from_yaml(yaml).expect("Failed to load plugin");
        assert_eq!(plugin.id, "rust");
        assert_eq!(plugin.name, "Rust");
        assert_eq!(plugin.language, "Rust");
    }

    #[test]
    fn test_invalid_yaml_fails() {
        let yaml = r#"
id: test
name: 123
this: is: invalid: yaml
"#;

        let result = PluginLoader::load_plugin_from_yaml(yaml);
        assert!(result.is_err());
    }

    #[test]
    fn test_missing_required_fields_fails() {
        let yaml = r#"
id: test
name: Test
"#;

        let result = PluginLoader::load_plugin_from_yaml(yaml);
        assert!(result.is_err());
    }

    #[test]
    fn test_empty_id_fails() {
        let yaml = r#"
id: ""
name: Test
language: Test
detection:
  files:
    - test.manifest
  patterns: null
intents:
  introspect:
    command:
      - test
    description: Test intent
    parse: none
    timeout_seconds: null
    env: null
"#;

        let result = PluginLoader::load_plugin_from_yaml(yaml);
        assert!(result.is_err());
    }

    #[test]
    fn test_empty_files_fails() {
        let yaml = r#"
id: test
name: Test
language: Test
detection:
  files: []
intents:
  introspect:
    command: test
"#;

        let result = PluginLoader::load_plugin_from_yaml(yaml);
        assert!(result.is_err());
    }

    #[test]
    fn test_all_builtin_plugins_valid() {
        let plugins = PluginLoader::load_builtin_plugins().expect("Failed to load plugins");

        for plugin in plugins {
            assert!(!plugin.id.is_empty());
            assert!(!plugin.name.is_empty());
            assert!(!plugin.language.is_empty());
            assert!(!plugin.detection.files.is_empty());
            assert!(!plugin.intents.is_empty());
        }
    }
}
