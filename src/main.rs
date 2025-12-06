mod cli;
mod error;

use cli::{Args, CacheCommand, Command, ExportFormat, GenerateCommand, OutputFormat, PluginCommand, parse_args};
use error::CliError;
use see_el_eye::{
    cache::CacheManager, detect::Detector, env_scanner::EnvScanner, interactive::InteractiveMode, 
    introspect::PluginIntrospector, plugin_loader::PluginLoader, 
    schema::{IntrospectionStatus, DetectionTrace, ExplainOutput},
};
use serde_json::{json, Value};
use std::path::PathBuf;
use tracing_subscriber::fmt::format::FmtSpan;

/// Main orchestrator that coordinates the entire pipeline
struct Orchestrator {
    args: Args,
}

impl Orchestrator {
    fn new(args: Args) -> Self {
        Self { args }
    }

    /// Run the full analysis pipeline
    fn run(&self) -> Result<(), CliError> {
        // Handle subcommands first
        if let Some(cmd) = &self.args.command {
            return match cmd {
                Command::Schema => self.handle_schema(),
                Command::ListPlugins => self.handle_list_plugins(),
                Command::InspectPlugin { name } => self.handle_inspect_plugin(name),
                Command::HealthCheck => self.handle_health_check(),
                Command::Cache { command } => self.handle_cache(command),
                Command::Batch { file, compare, paths } => self.handle_batch(file.as_deref(), *compare, paths.clone()),
                Command::Export { output, format, path } => self.handle_export(output, *format, path.as_ref()),
                Command::Import { input, compare, path } => self.handle_import(input, *compare, path.as_ref()),
                Command::Diff { file1, file2 } => self.handle_diff(file1, file2),
                Command::Plugin { command } => self.handle_plugin(command),
                Command::Generate { command } => self.handle_generate(command),
            };
        }

        // Path defaults to current directory
        let path = self.args.path.as_ref().unwrap();

        tracing::info!("Starting analysis pipeline for: {}", path.display());
        tracing::debug!(
            "Verbose: {}, Cache: {}, Timeout: {}s, Format: {}",
            self.args.verbose,
            self.args.cache,
            self.args.timeout,
            self.args.format
        );

        // Validate path exists
        if !path.exists() {
            return Err(CliError::InvalidPath(format!(
                "path does not exist: {}",
                path.display()
            )));
        }

        if self.args.timeout == 0 {
            return Err(CliError::InvalidTimeout(
                "timeout must be greater than 0".to_string(),
            ));
        }

        // Step 1: Load plugins
        tracing::info!("Loading plugins...");
        let plugins = PluginLoader::load_builtin_plugins()
            .map_err(|e| CliError::Serialization(format!("Failed to load plugins: {}", e)))?;
        tracing::debug!("Loaded {} plugins", plugins.len());

        let plugin_ids: Vec<String> = plugins.iter().map(|p| p.id.clone()).collect();

        // Step 2: Detect ecosystems in the path
        tracing::info!("Detecting ecosystems...");
        let detector = Detector::new(path);
        let mut project_metadata = if self.args.explain {
            detector.detect_with_plugins(&plugins).map_err(|e| {
                CliError::Io(std::io::Error::other(e.to_string()))
            })?
        } else {
            detector.detect().map_err(|e| {
                CliError::Io(std::io::Error::other(e.to_string()))
            })?
        };
        tracing::info!(
            "Detected {} ecosystem(s)",
            project_metadata.ecosystems.len()
        );

        // Step 3: Initialize cache if enabled
        let cache_dir = PathBuf::from(".kiro");
        let cache_manager = if self.args.cache {
            tracing::info!("Initializing cache at: {}", cache_dir.display());
            Some(CacheManager::new(&cache_dir).map_err(|e| CliError::CacheError(e.to_string()))?)
        } else {
            None
        };

        // Collect trace data for explain mode
        let mut detection_traces: Vec<DetectionTrace> = Vec::new();
        let mut cache_statuses: Vec<String> = Vec::new();

        // Step 4: Introspect detected ecosystems
        tracing::info!(
            "Starting introspection for {} ecosystem(s)...",
            project_metadata.ecosystems.len()
        );
        let introspector = PluginIntrospector::new(self.args.timeout);
        
        let dotenv_files = EnvScanner::scan_project(path);

        for ecosystem_meta in &mut project_metadata.ecosystems {
            tracing::debug!("Processing ecosystem: {}", ecosystem_meta.name);

            // Find matching plugins
            let matching_plugins: Vec<_> = plugins
                .iter()
                .filter(|p| p.language.to_lowercase() == ecosystem_meta.name.to_lowercase())
                .cloned()
                .collect();

            if matching_plugins.is_empty() {
                tracing::warn!("No plugins found for ecosystem: {}", ecosystem_meta.name);
                ecosystem_meta.status = IntrospectionStatus::Partial;
                if self.args.explain {
                    detection_traces.push(DetectionTrace {
                        detector: ecosystem_meta.name.clone(),
                        status: "partial".to_string(),
                        files_found: ecosystem_meta.manifests.iter()
                            .map(|p| p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string())
                            .collect(),
                        confidence: 0.5,
                        reason: format!("No plugins found for ecosystem: {}", ecosystem_meta.name),
                    });
                }
                continue;
            }

            // Try cache first if enabled
            if let Some(ref cache) = cache_manager {
                let cache_key = format!("{:?}", ecosystem_meta.manifests);
                if let Ok(Some(cached)) = cache.get(&ecosystem_meta.name, &cache_key) {
                    tracing::debug!("Cache hit for ecosystem: {}", ecosystem_meta.name);
                    if self.args.explain {
                        cache_statuses.push(format!("hit (ecosystem: {})", ecosystem_meta.name));
                    }
                    if let Some(obj) = cached.as_object() {
                        for (k, v) in obj {
                            ecosystem_meta.properties.insert(k.clone(), v.clone());
                        }
                        ecosystem_meta.status = IntrospectionStatus::Complete;
                        if self.args.explain {
                            let files: Vec<String> = ecosystem_meta.manifests.iter()
                                .map(|p| p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string())
                                .collect();
                            detection_traces.push(DetectionTrace {
                                detector: ecosystem_meta.name.clone(),
                                status: "success".to_string(),
                                files_found: files,
                                confidence: 0.95,
                                reason: format!("Found {} manifest file(s)", ecosystem_meta.manifest_count),
                            });
                        }
                        continue;
                    }
                    false
                } else {
                    if self.args.explain {
                        cache_statuses.push(format!("miss (ecosystem: {})", ecosystem_meta.name));
                    }
                    false
                }
            } else {
                if self.args.explain {
                    cache_statuses.push("disabled".to_string());
                }
                false
            };

            // Run introspection
            match introspector.introspect_plugins(&matching_plugins) {
                Ok(results) => {
                    let mut collected_data = json!({});
                    for (plugin_id, result) in results {
                        collected_data[&plugin_id] = result;
                    }

                    // Cache result if enabled (skip in dry-run mode)
                    if let Some(ref cache) = cache_manager {
                        if !self.args.dry_run {
                            let cache_key = format!("{:?}", ecosystem_meta.manifests);
                            let _ = cache.set(&ecosystem_meta.name, &cache_key, collected_data.clone());
                        } else {
                            tracing::debug!("Dry-run mode: skipping cache write for {}", ecosystem_meta.name);
                        }
                    }

                    // Update metadata
                    if let Some(obj) = collected_data.as_object() {
                        for (k, v) in obj {
                            ecosystem_meta.properties.insert(k.clone(), v.clone());
                        }
                    }
                    
                    // Collect and store environment variables
                    Self::collect_env_variables(ecosystem_meta, &matching_plugins, &dotenv_files);
                    
                    ecosystem_meta.status = IntrospectionStatus::Complete;
                    tracing::info!(
                        "Successfully introspected ecosystem: {}",
                        ecosystem_meta.name
                    );
                    if self.args.explain {
                        let files: Vec<String> = ecosystem_meta.manifests.iter()
                            .map(|p| p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string())
                            .collect();
                        detection_traces.push(DetectionTrace {
                            detector: ecosystem_meta.name.clone(),
                            status: "success".to_string(),
                            files_found: files,
                            confidence: 0.95,
                            reason: format!("Found {} manifest file(s) and successfully introspected", ecosystem_meta.manifest_count),
                        });
                    }
                }
                Err(e) => {
                    tracing::warn!(
                        "Failed to introspect ecosystem {}: {}",
                        ecosystem_meta.name,
                        e
                    );
                    ecosystem_meta.status = IntrospectionStatus::Failed;
                    if self.args.explain {
                        let files: Vec<String> = ecosystem_meta.manifests.iter()
                            .map(|p| p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_string())
                            .collect();
                        detection_traces.push(DetectionTrace {
                            detector: ecosystem_meta.name.clone(),
                            status: "fail".to_string(),
                            files_found: files,
                            confidence: 0.5,
                            reason: format!("Introspection failed: {}", e),
                        });
                    }
                }
            }
        }

        // If validate-only mode, skip introspection and output detection results
        if self.args.validate_only {
            // Apply filters if specified
            self.apply_filters(&mut project_metadata.ecosystems)?;
            
            // Output validation results
            let validation_output = match self.args.format {
                OutputFormat::Json => {
                    serde_json::to_string_pretty(&project_metadata)
                        .map_err(|e| CliError::Serialization(format!("Failed to serialize output: {}", e)))?
                }
                OutputFormat::Text => {
                    let mut text = String::new();
                    text.push_str(&format!("Validation Results:\n"));
                    text.push_str(&format!("Path: {}\n", project_metadata.path.display()));
                    text.push_str(&format!("Detected {} ecosystem(s):\n", project_metadata.ecosystems.len()));
                    for eco in &project_metadata.ecosystems {
                        text.push_str(&format!("  - {} ({} manifest(s))\n", eco.name, eco.manifest_count));
                    }
                    text
                }
            };
            println!("{}", validation_output);
            return Ok(());
        }

        // If explain mode, output explain format and skip interactive mode
        if self.args.explain {
            let command = std::env::args().collect::<Vec<_>>().join(" ");
            let version = env!("CARGO_PKG_VERSION");
            let cache_status = if cache_statuses.is_empty() {
                "disabled".to_string()
            } else {
                cache_statuses.join(", ")
            };

            let explain_output = ExplainOutput {
                command,
                version: version.to_string(),
                plugins_loaded: plugin_ids,
                cache_status,
                detection_trace: detection_traces,
            };

            let output = serde_json::to_string_pretty(&explain_output)
                .map_err(|e| CliError::Serialization(format!("Failed to serialize explain output: {}", e)))?;
            println!("{}", output);
            return Ok(());
        }

        // Apply output filters
        self.apply_filters(&mut project_metadata.ecosystems)?;

        // Apply query/transform if specified
        if self.args.query.is_some() || self.args.select.is_some() {
            let json_output = serde_json::to_value(&project_metadata)
                .map_err(|e| CliError::Serialization(format!("Failed to serialize: {}", e)))?;
            
            let transformed = self.apply_query_transform(json_output)?;
            let output = serde_json::to_string_pretty(&transformed)
                .map_err(|e| CliError::Serialization(format!("Failed to format output: {}", e)))?;
            println!("{}", output);
            return Ok(());
        }

        // Step 5: Handle watch mode or run interactive mode
        if self.args.watch {
            self.run_watch_mode(path, &plugins, &introspector)?;
        } else {
            InteractiveMode::run(&project_metadata.ecosystems, &plugins, &introspector, path)
                .map_err(|e| CliError::Io(std::io::Error::other(e.to_string())))?;
        }
        
        tracing::info!("Analysis pipeline completed successfully");

        Ok(())
    }

    /// Handle the schema subcommand
    fn handle_schema(&self) -> Result<(), CliError> {
        tracing::info!("Outputting JSON schema");

        let schema = json!({
            "$schema": "http://json-schema.org/draft-07/schema#",
            "title": "Project Metadata",
            "type": "object",
            "properties": {
                "path": {
                    "type": "string",
                    "description": "Project root path"
                },
                "ecosystems": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "name": {
                                "type": "string",
                                "description": "Ecosystem name (e.g., rust, nodejs)"
                            },
                            "status": {
                                "type": "string",
                                "enum": ["complete", "partial", "pending", "failed"]
                            },
                            "manifests": {
                                "type": "array",
                                "items": { "type": "string" }
                            },
                            "manifest_count": { "type": "integer" },
                            "properties": { "type": "object" }
                        }
                    }
                },
                "detected_at": {
                    "type": "string",
                    "description": "ISO 8601 timestamp"
                }
            }
        });

        let output = match self.args.format {
            OutputFormat::Json => serde_json::to_string_pretty(&schema)
                .map_err(|e| CliError::Serialization(format!("Failed to format output: {}", e)))?,
            OutputFormat::Text => serde_json::to_string_pretty(&schema)
                .map_err(|e| CliError::Serialization(format!("Failed to format output: {}", e)))?,
        };

        println!("{}", output);

        Ok(())
    }

    /// Handle the list-plugins subcommand
    fn handle_list_plugins(&self) -> Result<(), CliError> {
        tracing::info!("Loading plugins for listing...");
        let plugins = PluginLoader::load_builtin_plugins()
            .map_err(|e| CliError::Serialization(format!("Failed to load plugins: {}", e)))?;

        let plugin_list: Vec<serde_json::Value> = plugins
            .iter()
            .map(|p| {
                json!({
                    "id": p.id,
                    "name": p.name,
                    "language": p.language,
                    "detection": {
                        "files": p.detection.files,
                        "patterns": p.detection.patterns
                    },
                    "intents": p.intents.keys().collect::<Vec<_>>()
                })
            })
            .collect();

        let output = match self.args.format {
            OutputFormat::Json => serde_json::to_string_pretty(&plugin_list)
                .map_err(|e| CliError::Serialization(format!("Failed to format output: {}", e)))?,
            OutputFormat::Text => {
                let mut text = String::new();
                for plugin in &plugins {
                    text.push_str(&format!("Plugin: {} (ID: {})\n", plugin.name, plugin.id));
                    text.push_str(&format!("  Language: {}\n", plugin.language));
                    text.push_str(&format!("  Detection files: {}\n", plugin.detection.files.join(", ")));
                    if let Some(patterns) = &plugin.detection.patterns {
                        text.push_str(&format!("  Detection patterns: {}\n", patterns.join(", ")));
                    }
                    let intent_names: Vec<String> = plugin.intents.keys().cloned().collect();
                    text.push_str(&format!("  Intents: {}\n", intent_names.join(", ")));
                    text.push('\n');
                }
                text
            }
        };

        println!("{}", output);
        Ok(())
    }

    /// Handle the inspect-plugin subcommand
    fn handle_inspect_plugin(&self, name: &str) -> Result<(), CliError> {
        tracing::info!("Loading plugins to find: {}", name);
        let plugins = PluginLoader::load_builtin_plugins()
            .map_err(|e| CliError::Serialization(format!("Failed to load plugins: {}", e)))?;

        let plugin = plugins
            .iter()
            .find(|p| p.id.eq_ignore_ascii_case(name) || p.name.eq_ignore_ascii_case(name) || p.language.eq_ignore_ascii_case(name))
            .ok_or_else(|| CliError::InvalidPath(format!("Plugin '{}' not found", name)))?;

        let plugin_json = serde_json::to_value(plugin)
            .map_err(|e| CliError::Serialization(format!("Failed to serialize plugin: {}", e)))?;

        let output = match self.args.format {
            OutputFormat::Json => serde_json::to_string_pretty(&plugin_json)
                .map_err(|e| CliError::Serialization(format!("Failed to format output: {}", e)))?,
            OutputFormat::Text => {
                let mut text = String::new();
                text.push_str(&format!("Plugin Details:\n"));
                text.push_str(&format!("  ID: {}\n", plugin.id));
                text.push_str(&format!("  Name: {}\n", plugin.name));
                text.push_str(&format!("  Language: {}\n", plugin.language));
                text.push_str(&format!("  Detection:\n"));
                text.push_str(&format!("    Files: {}\n", plugin.detection.files.join(", ")));
                if let Some(patterns) = &plugin.detection.patterns {
                    text.push_str(&format!("    Patterns: {}\n", patterns.join(", ")));
                }
                text.push_str(&format!("  Intents:\n"));
                for (intent_name, intent) in &plugin.intents {
                    text.push_str(&format!("    {}:\n", intent_name));
                    text.push_str(&format!("      Command: {}\n", intent.command.join(" ")));
                    if let Some(desc) = &intent.description {
                        text.push_str(&format!("      Description: {}\n", desc));
                    }
                    text.push_str(&format!("      Parse strategy: {:?}\n", intent.parse));
                    if let Some(timeout) = intent.timeout_seconds {
                        text.push_str(&format!("      Timeout: {}s\n", timeout));
                    }
                    if let Some(env) = &intent.env {
                        text.push_str(&format!("      Environment variables: {}\n", env.len()));
                    }
                }
                text
            }
        };

        println!("{}", output);
        Ok(())
    }

    /// Apply output filters to ecosystems
    fn apply_filters(&self, ecosystems: &mut Vec<see_el_eye::schema::EcosystemMetadata>) -> Result<(), CliError> {
        // Filter by ecosystem name
        if let Some(ref filter_name) = self.args.filter_ecosystem {
            ecosystems.retain(|e| {
                e.name.eq_ignore_ascii_case(filter_name) ||
                e.name.to_lowercase().contains(&filter_name.to_lowercase())
            });
        }

        // Filter to only failures
        if self.args.only_failures {
            ecosystems.retain(|e| e.status == IntrospectionStatus::Failed);
        }

        // Filter by minimum confidence
        // Note: Confidence tracking is not yet implemented in EcosystemMetadata
        // This is a placeholder for future enhancement
        if let Some(min_conf) = self.args.min_confidence {
            if min_conf < 0.0 || min_conf > 1.0 {
                return Err(CliError::InvalidTimeout(
                    "min-confidence must be between 0.0 and 1.0".to_string(),
                ));
            }
            // For now, we derive confidence from status:
            // Complete = 0.95, Partial = 0.5, Failed = 0.1, Pending = 0.3
            ecosystems.retain(|e| {
                let confidence = match e.status {
                    IntrospectionStatus::Complete => 0.95,
                    IntrospectionStatus::Partial => 0.5,
                    IntrospectionStatus::Failed => 0.1,
                    IntrospectionStatus::Pending => 0.3,
                };
                confidence >= min_conf
            });
        }

        Ok(())
    }

    /// Apply query and transform operations to JSON output
    fn apply_query_transform(&self, mut data: Value) -> Result<Value, CliError> {
        if let Some(ref query_path) = self.args.query {
            data = self.query_json(&data, query_path)?;
        }

        if let Some(ref select_fields) = self.args.select {
            data = self.select_fields(&data, select_fields)?;
        }

        Ok(data)
    }

    /// Query JSON using simple dot-notation path
    fn query_json(&self, data: &Value, path: &str) -> Result<Value, CliError> {
        let parts: Vec<&str> = path.split('.').collect();
        let mut current = data;

        for part in parts {
            if part.is_empty() {
                continue;
            }

            if part.contains('[') && part.contains(']') {
                let bracket_start = part.find('[').unwrap();
                let key = &part[..bracket_start];
                let index_str = &part[bracket_start + 1..part.len() - 1];
                
                if !key.is_empty() {
                    current = current.get(key)
                        .ok_or_else(|| CliError::Serialization(format!("Path not found: {}", key)))?;
                }

                let index: usize = index_str.parse()
                    .map_err(|_| CliError::Serialization(format!("Invalid array index: {}", index_str)))?;
                
                current = current.get(index)
                    .ok_or_else(|| CliError::Serialization(format!("Array index out of bounds: {}", index)))?;
            } else {
                current = current.get(part)
                    .ok_or_else(|| CliError::Serialization(format!("Path not found: {}", part)))?;
            }
        }

        Ok(current.clone())
    }

    /// Select specific fields from JSON
    fn select_fields(&self, data: &Value, fields: &str) -> Result<Value, CliError> {
        let field_list: Vec<&str> = fields.split(',').map(|f| f.trim()).collect();
        
        if let Some(obj) = data.as_object() {
            let mut result = serde_json::Map::new();
            for field in field_list {
                if let Some(value) = obj.get(field) {
                    result.insert(field.to_string(), value.clone());
                }
            }
            Ok(Value::Object(result))
        } else if let Some(arr) = data.as_array() {
            let filtered: Vec<Value> = arr.iter().map(|item| {
                if let Some(obj) = item.as_object() {
                    let mut result = serde_json::Map::new();
                    for field in &field_list {
                        if let Some(value) = obj.get(*field) {
                            result.insert(field.to_string(), value.clone());
                        }
                    }
                    Value::Object(result)
                } else {
                    item.clone()
                }
            }).collect();
            Ok(Value::Array(filtered))
        } else {
            Ok(data.clone())
        }
    }

    /// Handle the health-check subcommand
    fn handle_health_check(&self) -> Result<(), CliError> {
        let mut status = "ok".to_string();
        let mut errors: Vec<String> = Vec::new();
        let mut plugin_info = json!({});

        // Check plugin loading
        match PluginLoader::load_builtin_plugins() {
            Ok(plugins) => {
                let plugin_list: Vec<serde_json::Value> = plugins
                    .iter()
                    .map(|p| {
                        json!({
                            "id": p.id,
                            "name": p.name,
                            "language": p.language,
                            "status": "loaded"
                        })
                    })
                    .collect();
                plugin_info = json!({
                    "count": plugins.len(),
                    "plugins": plugin_list
                });
            }
            Err(e) => {
                status = "degraded".to_string();
                errors.push(format!("Failed to load plugins: {}", e));
            }
        }

        // Check cache directory accessibility
        let cache_dir = PathBuf::from(".kiro");
        if self.args.cache {
            match std::fs::metadata(&cache_dir) {
                Ok(_) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                    // Cache directory doesn't exist, try to create it
                    if let Err(create_err) = std::fs::create_dir_all(&cache_dir) {
                        status = "degraded".to_string();
                        errors.push(format!("Cache directory not accessible: {}", create_err));
                    }
                }
                Err(e) => {
                    status = "degraded".to_string();
                    errors.push(format!("Cache directory not accessible: {}", e));
                }
            }
        }

        // Validate schema structure (basic check)
        let schema_valid = true; // Schema is defined in code, so it's always valid
        if !schema_valid {
            status = "degraded".to_string();
            errors.push("Schema validation failed".to_string());
        }

        let health_output = json!({
            "status": status,
            "plugins": plugin_info,
            "cache": {
                "enabled": self.args.cache,
                "directory": cache_dir.to_string_lossy().to_string(),
                "accessible": if self.args.cache {
                    cache_dir.exists() || std::fs::create_dir_all(&cache_dir).is_ok()
                } else {
                    true
                }
            },
            "errors": errors
        });

        let output = match self.args.format {
            OutputFormat::Json => serde_json::to_string_pretty(&health_output)
                .map_err(|e| CliError::Serialization(format!("Failed to format output: {}", e)))?,
            OutputFormat::Text => {
                let mut text = String::new();
                text.push_str(&format!("Health Check Status: {}\n\n", status));
                text.push_str(&format!("Plugins:\n"));
                if let Some(count) = health_output["plugins"]["count"].as_u64() {
                    text.push_str(&format!("  Loaded: {}\n", count));
                }
                if let Some(plugins) = health_output["plugins"]["plugins"].as_array() {
                    for plugin in plugins {
                        if let (Some(id), Some(name)) = (plugin["id"].as_str(), plugin["name"].as_str()) {
                            text.push_str(&format!("    - {} ({})\n", name, id));
                        }
                    }
                }
                text.push_str(&format!("\nCache:\n"));
                text.push_str(&format!("  Enabled: {}\n", health_output["cache"]["enabled"]));
                text.push_str(&format!("  Directory: {}\n", health_output["cache"]["directory"]));
                text.push_str(&format!("  Accessible: {}\n", health_output["cache"]["accessible"]));
                if let Some(errs) = health_output["errors"].as_array() {
                    if !errs.is_empty() {
                        text.push_str(&format!("\nErrors:\n"));
                        for err in errs {
                            if let Some(err_str) = err.as_str() {
                                text.push_str(&format!("  - {}\n", err_str));
                            }
                        }
                    }
                }
                text
            }
        };

        println!("{}", output);

        // Exit with error code if status is degraded
        if status == "degraded" {
            return Err(CliError::Serialization("Health check failed".to_string()));
        }

        Ok(())
    }

    /// Handle cache subcommands
    fn handle_cache(&self, cmd: &CacheCommand) -> Result<(), CliError> {
        let cache_dir = PathBuf::from(".kiro");
        let cache_manager = CacheManager::new(&cache_dir)
            .map_err(|e| CliError::CacheError(e.to_string()))?;

        match cmd {
            CacheCommand::Stats => self.handle_cache_stats(&cache_manager),
            CacheCommand::Inspect { ecosystem } => self.handle_cache_inspect(&cache_manager, ecosystem.as_deref()),
            CacheCommand::Clear { ecosystem } => self.handle_cache_clear(&cache_manager, ecosystem.as_deref()),
            CacheCommand::Prune { older_than } => self.handle_cache_prune(&cache_manager, *older_than),
        }
    }

    /// Handle cache stats subcommand
    fn handle_cache_stats(&self, cache_manager: &CacheManager) -> Result<(), CliError> {
        let stats = cache_manager.stats()
            .map_err(|e| CliError::CacheError(e.to_string()))?;

        let stats_json = json!({
            "total_entries": stats.total_entries,
            "ecosystems_count": stats.ecosystems_count,
            "total_size_bytes": stats.total_size,
            "cache_file_size_bytes": stats.cache_file_size,
            "ecosystems": stats.ecosystem_counts
        });

        let output = match self.args.format {
            OutputFormat::Json => serde_json::to_string_pretty(&stats_json)
                .map_err(|e| CliError::Serialization(format!("Failed to format output: {}", e)))?,
            OutputFormat::Text => {
                let mut text = String::new();
                text.push_str(&format!("Cache Statistics:\n\n"));
                text.push_str(&format!("  Total entries: {}\n", stats.total_entries));
                text.push_str(&format!("  Ecosystems: {}\n", stats.ecosystems_count));
                text.push_str(&format!("  Total size: {} bytes\n", stats.total_size));
                text.push_str(&format!("  Cache file size: {} bytes\n\n", stats.cache_file_size));
                text.push_str(&format!("Entries per ecosystem:\n"));
                for (ecosystem, count) in &stats.ecosystem_counts {
                    text.push_str(&format!("  {}: {}\n", ecosystem, count));
                }
                text
            }
        };

        println!("{}", output);
        Ok(())
    }

    /// Handle cache inspect subcommand
    fn handle_cache_inspect(&self, cache_manager: &CacheManager, ecosystem: Option<&str>) -> Result<(), CliError> {
        let cache_data = cache_manager.inspect(ecosystem)
            .map_err(|e| CliError::CacheError(e.to_string()))?;

        let output = match self.args.format {
            OutputFormat::Json => serde_json::to_string_pretty(&cache_data)
                .map_err(|e| CliError::Serialization(format!("Failed to format output: {}", e)))?,
            OutputFormat::Text => {
                let mut text = String::new();
                if let Some(ecosystems) = cache_data.get("ecosystems").and_then(|e| e.as_object()) {
                    if ecosystems.is_empty() {
                        text.push_str("No cached entries found");
                        if let Some(eco) = ecosystem {
                            text.push_str(&format!(" for ecosystem: {}", eco));
                        }
                        text.push('\n');
                    } else {
                        text.push_str(&format!("Cached entries:\n\n"));
                        for (ecosystem_name, entries) in ecosystems {
                            if let Some(entry_map) = entries.as_object() {
                                text.push_str(&format!("{} ({} entries):\n", ecosystem_name, entry_map.len()));
                                for (hash, entry) in entry_map {
                                    let cached_at = entry.get("_cached_at")
                                        .and_then(|v| v.as_str())
                                        .unwrap_or("unknown");
                                    text.push_str(&format!("  {}: cached at {}\n", &hash[..8], cached_at));
                                }
                                text.push('\n');
                            }
                        }
                    }
                } else {
                    text.push_str("No cached entries found\n");
                }
                text
            }
        };

        println!("{}", output);
        Ok(())
    }

    /// Handle cache clear subcommand
    fn handle_cache_clear(&self, cache_manager: &CacheManager, ecosystem: Option<&str>) -> Result<(), CliError> {
        match ecosystem {
            Some(eco) => {
                cache_manager.invalidate(eco)
                    .map_err(|e| CliError::CacheError(e.to_string()))?;
                let output = match self.args.format {
                    OutputFormat::Json => json!({"status": "cleared", "ecosystem": eco}).to_string(),
                    OutputFormat::Text => format!("Cleared cache for ecosystem: {}\n", eco),
                };
                println!("{}", output);
            }
            None => {
                cache_manager.clear()
                    .map_err(|e| CliError::CacheError(e.to_string()))?;
                let output = match self.args.format {
                    OutputFormat::Json => json!({"status": "cleared", "ecosystem": "all"}).to_string(),
                    OutputFormat::Text => "Cleared all cache entries\n".to_string(),
                };
                println!("{}", output);
            }
        }
        Ok(())
    }

    /// Handle cache prune subcommand
    fn handle_cache_prune(&self, cache_manager: &CacheManager, older_than: Option<u64>) -> Result<(), CliError> {
        let result = cache_manager.prune(older_than)
            .map_err(|e| CliError::CacheError(e.to_string()))?;

        let output = match self.args.format {
            OutputFormat::Json => json!({
                "entries_removed": result.entries_removed,
                "ecosystems_removed": result.ecosystems_removed,
                "ecosystems": result.ecosystems
            }).to_string(),
            OutputFormat::Text => {
                let mut text = String::new();
                text.push_str(&format!("Pruned cache:\n"));
                text.push_str(&format!("  Entries removed: {}\n", result.entries_removed));
                text.push_str(&format!("  Ecosystems removed: {}\n", result.ecosystems_removed));
                if !result.ecosystems.is_empty() {
                    text.push_str(&format!("  Ecosystems: {}\n", result.ecosystems.join(", ")));
                }
                text
            }
        };

        println!("{}", output);
        Ok(())
    }

    /// Handle batch operations
    fn handle_batch(&self, file: Option<&str>, compare: bool, paths: Vec<PathBuf>) -> Result<(), CliError> {
        let mut paths_to_analyze: Vec<PathBuf> = paths;

        if let Some(file_path) = file {
            if file_path == "-" {
                use std::io::{BufRead, BufReader};
                let stdin = std::io::stdin();
                let reader = BufReader::new(stdin.lock());
                for line in reader.lines() {
                    let line = line.map_err(|e| CliError::Io(std::io::Error::other(format!("Failed to read stdin: {}", e))))?;
                    let trimmed = line.trim();
                    if !trimmed.is_empty() {
                        paths_to_analyze.push(PathBuf::from(trimmed));
                    }
                }
            } else {
                let content = std::fs::read_to_string(file_path)
                    .map_err(|e| CliError::Io(std::io::Error::other(format!("Failed to read file: {}", e))))?;
                for line in content.lines() {
                    let trimmed = line.trim();
                    if !trimmed.is_empty() {
                        paths_to_analyze.push(PathBuf::from(trimmed));
                    }
                }
            }
        }

        if paths_to_analyze.is_empty() {
            return Err(CliError::InvalidPath("No paths provided for batch analysis".to_string()));
        }

        let plugins = PluginLoader::load_builtin_plugins()
            .map_err(|e| CliError::Serialization(format!("Failed to load plugins: {}", e)))?;

        let introspector = PluginIntrospector::new(self.args.timeout);
        let cache_dir = PathBuf::from(".kiro");
        let cache_manager = if self.args.cache {
            Some(CacheManager::new(&cache_dir).map_err(|e| CliError::CacheError(e.to_string()))?)
        } else {
            None
        };

        let mut results: Vec<(PathBuf, see_el_eye::schema::ProjectMetadata)> = Vec::new();

        for path in &paths_to_analyze {
            if !path.exists() {
                tracing::warn!("Path does not exist: {}, skipping", path.display());
                continue;
            }

            let detector = Detector::new(path);
            let mut project_metadata = detector.detect()
                .map_err(|e| CliError::Io(std::io::Error::other(e.to_string())))?;

            for ecosystem_meta in &mut project_metadata.ecosystems {
                let matching_plugins: Vec<_> = plugins
                    .iter()
                    .filter(|p| p.language.to_lowercase() == ecosystem_meta.name.to_lowercase())
                    .cloned()
                    .collect();

                if matching_plugins.is_empty() {
                    ecosystem_meta.status = IntrospectionStatus::Partial;
                    continue;
                }

                if let Some(ref cache) = cache_manager {
                    let cache_key = format!("{:?}", ecosystem_meta.manifests);
                    if let Ok(Some(cached)) = cache.get(&ecosystem_meta.name, &cache_key) {
                        if let Some(obj) = cached.as_object() {
                            for (k, v) in obj {
                                ecosystem_meta.properties.insert(k.clone(), v.clone());
                            }
                            ecosystem_meta.status = IntrospectionStatus::Complete;
                            continue;
                        }
                    }
                }

                match introspector.introspect_plugins(&matching_plugins) {
                    Ok(introspect_results) => {
                        let mut collected_data = json!({});
                        for (plugin_id, result) in introspect_results {
                            collected_data[&plugin_id] = result;
                        }

                        if let Some(ref cache) = cache_manager {
                            if !self.args.dry_run {
                                let cache_key = format!("{:?}", ecosystem_meta.manifests);
                                let _ = cache.set(&ecosystem_meta.name, &cache_key, collected_data.clone());
                            }
                        }

                        if let Some(obj) = collected_data.as_object() {
                            for (k, v) in obj {
                                ecosystem_meta.properties.insert(k.clone(), v.clone());
                            }
                        }

                        ecosystem_meta.status = IntrospectionStatus::Complete;
                    }
                    Err(_) => {
                        ecosystem_meta.status = IntrospectionStatus::Failed;
                    }
                }
            }

            results.push((path.clone(), project_metadata));
        }

        if compare {
            self.output_batch_comparison(&results)?;
        } else {
            self.output_batch_summary(&results)?;
        }

        Ok(())
    }

    /// Output batch summary
    fn output_batch_summary(&self, results: &[(PathBuf, see_el_eye::schema::ProjectMetadata)]) -> Result<(), CliError> {
        let summary = json!({
            "total_paths": results.len(),
            "results": results.iter().map(|(path, metadata)| {
                json!({
                    "path": path.to_string_lossy(),
                    "ecosystems_count": metadata.ecosystems.len(),
                    "ecosystems": metadata.ecosystems.iter().map(|e| {
                        json!({
                            "name": e.name,
                            "status": format!("{:?}", e.status),
                            "manifest_count": e.manifest_count
                        })
                    }).collect::<Vec<_>>()
                })
            }).collect::<Vec<_>>()
        });

        let output = match self.args.format {
            OutputFormat::Json => serde_json::to_string_pretty(&summary)
                .map_err(|e| CliError::Serialization(format!("Failed to format output: {}", e)))?,
            OutputFormat::Text => {
                let mut text = String::new();
                text.push_str(&format!("Batch Analysis Summary:\n\n"));
                text.push_str(&format!("Total paths analyzed: {}\n\n", results.len()));
                for (path, metadata) in results {
                    text.push_str(&format!("{}\n", path.display()));
                    text.push_str(&format!("  Ecosystems: {}\n", metadata.ecosystems.len()));
                    for eco in &metadata.ecosystems {
                        text.push_str(&format!("    - {} ({}) - {} manifest(s)\n", 
                            eco.name, format!("{:?}", eco.status), eco.manifest_count));
                    }
                    text.push('\n');
                }
                text
            }
        };

        println!("{}", output);
        Ok(())
    }

    /// Output batch comparison
    fn output_batch_comparison(&self, results: &[(PathBuf, see_el_eye::schema::ProjectMetadata)]) -> Result<(), CliError> {
        if results.len() < 2 {
            return Err(CliError::InvalidPath("Comparison requires at least 2 paths".to_string()));
        }

        let mut all_ecosystems: std::collections::HashSet<String> = std::collections::HashSet::new();
        for (_, metadata) in results {
            for eco in &metadata.ecosystems {
                all_ecosystems.insert(eco.name.clone());
            }
        }

        let comparison = json!({
            "paths": results.iter().map(|(path, _)| path.to_string_lossy().to_string()).collect::<Vec<_>>(),
            "ecosystems": all_ecosystems.iter().map(|eco_name| {
                let presence: Vec<bool> = results.iter().map(|(_, metadata)| {
                    metadata.ecosystems.iter().any(|e| e.name == *eco_name)
                }).collect();
                json!({
                    "name": eco_name,
                    "present_in": presence
                })
            }).collect::<Vec<_>>()
        });

        let output = match self.args.format {
            OutputFormat::Json => serde_json::to_string_pretty(&comparison)
                .map_err(|e| CliError::Serialization(format!("Failed to format output: {}", e)))?,
            OutputFormat::Text => {
                let mut text = String::new();
                text.push_str(&format!("Batch Comparison:\n\n"));
                text.push_str(&format!("Paths:\n"));
                for (idx, (path, _)) in results.iter().enumerate() {
                    text.push_str(&format!("  {}: {}\n", idx + 1, path.display()));
                }
                text.push_str(&format!("\nEcosystems:\n"));
                for eco_name in &all_ecosystems {
                    text.push_str(&format!("  {}:\n", eco_name));
                    for (idx, (_, metadata)) in results.iter().enumerate() {
                        let present = metadata.ecosystems.iter().any(|e| e.name == *eco_name);
                        text.push_str(&format!("    Path {}: {}\n", idx + 1, if present { "✓" } else { "✗" }));
                    }
                }
                text
            }
        };

        println!("{}", output);
        Ok(())
    }

    /// Handle export subcommand
    fn handle_export(&self, output_path: &PathBuf, format: ExportFormat, path: Option<&PathBuf>) -> Result<(), CliError> {
        let default_path = PathBuf::from(".");
        let analyze_path = path.unwrap_or(&default_path);
        
        if !analyze_path.exists() {
            return Err(CliError::InvalidPath(format!("Path does not exist: {}", analyze_path.display())));
        }

        let plugins = PluginLoader::load_builtin_plugins()
            .map_err(|e| CliError::Serialization(format!("Failed to load plugins: {}", e)))?;

        let detector = Detector::new(analyze_path);
        let mut project_metadata = detector.detect()
            .map_err(|e| CliError::Io(std::io::Error::other(e.to_string())))?;

        let introspector = PluginIntrospector::new(self.args.timeout);
        let cache_dir = PathBuf::from(".kiro");
        let cache_manager = if self.args.cache {
            Some(CacheManager::new(&cache_dir).map_err(|e| CliError::CacheError(e.to_string()))?)
        } else {
            None
        };

        for ecosystem_meta in &mut project_metadata.ecosystems {
            let matching_plugins: Vec<_> = plugins
                .iter()
                .filter(|p| p.language.to_lowercase() == ecosystem_meta.name.to_lowercase())
                .cloned()
                .collect();

            if matching_plugins.is_empty() {
                ecosystem_meta.status = IntrospectionStatus::Partial;
                continue;
            }

            if let Some(ref cache) = cache_manager {
                let cache_key = format!("{:?}", ecosystem_meta.manifests);
                if let Ok(Some(cached)) = cache.get(&ecosystem_meta.name, &cache_key) {
                    if let Some(obj) = cached.as_object() {
                        for (k, v) in obj {
                            ecosystem_meta.properties.insert(k.clone(), v.clone());
                        }
                        ecosystem_meta.status = IntrospectionStatus::Complete;
                        continue;
                    }
                }
            }

            match introspector.introspect_plugins(&matching_plugins) {
                Ok(results) => {
                    let mut collected_data = json!({});
                    for (plugin_id, result) in results {
                        collected_data[&plugin_id] = result;
                    }

                    if let Some(ref cache) = cache_manager {
                        if !self.args.dry_run {
                            let cache_key = format!("{:?}", ecosystem_meta.manifests);
                            let _ = cache.set(&ecosystem_meta.name, &cache_key, collected_data.clone());
                        }
                    }

                    if let Some(obj) = collected_data.as_object() {
                        for (k, v) in obj {
                            ecosystem_meta.properties.insert(k.clone(), v.clone());
                        }
                    }

                    ecosystem_meta.status = IntrospectionStatus::Complete;
                }
                Err(_) => {
                    ecosystem_meta.status = IntrospectionStatus::Failed;
                }
            }
        }

        let content = match format {
            ExportFormat::Json => {
                serde_json::to_string_pretty(&project_metadata)
                    .map_err(|e| CliError::Serialization(format!("Failed to serialize JSON: {}", e)))?
            }
            ExportFormat::Yaml => {
                serde_yaml::to_string(&project_metadata)
                    .map_err(|e| CliError::Serialization(format!("Failed to serialize YAML: {}", e)))?
            }
            ExportFormat::Csv => {
                self.export_to_csv(&project_metadata)?
            }
        };

        std::fs::write(output_path, content)
            .map_err(|e| CliError::Io(std::io::Error::other(format!("Failed to write file: {}", e))))?;

        println!("Exported analysis to: {}", output_path.display());
        Ok(())
    }

    /// Export to CSV format
    fn export_to_csv(&self, metadata: &see_el_eye::schema::ProjectMetadata) -> Result<String, CliError> {
        let mut csv = String::from("path,ecosystem,status,manifest_count,manifests\n");
        
        for eco in &metadata.ecosystems {
            let manifests_str = eco.manifests.iter()
                .map(|p| p.to_string_lossy().to_string())
                .collect::<Vec<_>>()
                .join(";");
            csv.push_str(&format!(
                "{},{},{},{},\"{}\"\n",
                metadata.path.display(),
                eco.name,
                format!("{:?}", eco.status),
                eco.manifest_count,
                manifests_str
            ));
        }

        Ok(csv)
    }

    /// Handle import subcommand
    fn handle_import(&self, input_path: &PathBuf, compare: bool, path: Option<&PathBuf>) -> Result<(), CliError> {
        let content = std::fs::read_to_string(input_path)
            .map_err(|e| CliError::Io(std::io::Error::other(format!("Failed to read file: {}", e))))?;

        let imported: see_el_eye::schema::ProjectMetadata = if input_path.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("yaml") || e.eq_ignore_ascii_case("yml"))
            .unwrap_or(false) {
            serde_yaml::from_str(&content)
                .map_err(|e| CliError::Serialization(format!("Failed to parse YAML: {}", e)))?
        } else {
            serde_json::from_str(&content)
                .map_err(|e| CliError::Serialization(format!("Failed to parse JSON: {}", e)))?
        };

        if compare {
            let default_path = PathBuf::from(".");
            let analyze_path = path.unwrap_or(&default_path);
            if !analyze_path.exists() {
                return Err(CliError::InvalidPath(format!("Path does not exist: {}", analyze_path.display())));
            }

            let detector = Detector::new(analyze_path);
            let current = detector.detect()
                .map_err(|e| CliError::Io(std::io::Error::other(e.to_string())))?;

            self.output_comparison(&imported, &current)?;
        } else {
            let output = match self.args.format {
                OutputFormat::Json => serde_json::to_string_pretty(&imported)
                    .map_err(|e| CliError::Serialization(format!("Failed to format output: {}", e)))?,
                OutputFormat::Text => {
                    let mut text = String::new();
                    text.push_str(&format!("Imported Analysis:\n"));
                    text.push_str(&format!("Path: {}\n", imported.path.display()));
                    text.push_str(&format!("Ecosystems: {}\n", imported.ecosystems.len()));
                    for eco in &imported.ecosystems {
                        text.push_str(&format!("  - {} ({})\n", eco.name, format!("{:?}", eco.status)));
                    }
                    text
                }
            };
            println!("{}", output);
        }

        Ok(())
    }

    /// Handle diff subcommand
    fn handle_diff(&self, file1: &PathBuf, file2: &PathBuf) -> Result<(), CliError> {
        let content1 = std::fs::read_to_string(file1)
            .map_err(|e| CliError::Io(std::io::Error::other(format!("Failed to read file1: {}", e))))?;
        let content2 = std::fs::read_to_string(file2)
            .map_err(|e| CliError::Io(std::io::Error::other(format!("Failed to read file2: {}", e))))?;

        let metadata1: see_el_eye::schema::ProjectMetadata = if file1.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("yaml") || e.eq_ignore_ascii_case("yml"))
            .unwrap_or(false) {
            serde_yaml::from_str(&content1)
                .map_err(|e| CliError::Serialization(format!("Failed to parse file1 YAML: {}", e)))?
        } else {
            serde_json::from_str(&content1)
                .map_err(|e| CliError::Serialization(format!("Failed to parse file1 JSON: {}", e)))?
        };

        let metadata2: see_el_eye::schema::ProjectMetadata = if file2.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("yaml") || e.eq_ignore_ascii_case("yml"))
            .unwrap_or(false) {
            serde_yaml::from_str(&content2)
                .map_err(|e| CliError::Serialization(format!("Failed to parse file2 YAML: {}", e)))?
        } else {
            serde_json::from_str(&content2)
                .map_err(|e| CliError::Serialization(format!("Failed to parse file2 JSON: {}", e)))?
        };

        self.output_comparison(&metadata1, &metadata2)?;
        Ok(())
    }

    /// Output comparison between two metadata sets
    fn output_comparison(&self, metadata1: &see_el_eye::schema::ProjectMetadata, metadata2: &see_el_eye::schema::ProjectMetadata) -> Result<(), CliError> {
        let mut ecosystems1: std::collections::HashMap<String, &see_el_eye::schema::EcosystemMetadata> = std::collections::HashMap::new();
        let mut ecosystems2: std::collections::HashMap<String, &see_el_eye::schema::EcosystemMetadata> = std::collections::HashMap::new();

        for eco in &metadata1.ecosystems {
            ecosystems1.insert(eco.name.clone(), eco);
        }
        for eco in &metadata2.ecosystems {
            ecosystems2.insert(eco.name.clone(), eco);
        }

        let mut added: Vec<String> = Vec::new();
        let mut removed: Vec<String> = Vec::new();
        let mut changed: Vec<String> = Vec::new();

        for name in ecosystems2.keys() {
            if !ecosystems1.contains_key(name) {
                added.push(name.clone());
            }
        }

        for name in ecosystems1.keys() {
            if !ecosystems2.contains_key(name) {
                removed.push(name.clone());
            } else {
                let eco1 = ecosystems1[name];
                let eco2 = ecosystems2[name];
                if eco1.status != eco2.status || eco1.manifest_count != eco2.manifest_count {
                    changed.push(name.clone());
                }
            }
        }

        let diff_result = json!({
            "file1": metadata1.path.to_string_lossy(),
            "file2": metadata2.path.to_string_lossy(),
            "added_ecosystems": added,
            "removed_ecosystems": removed,
            "changed_ecosystems": changed
        });

        let output = match self.args.format {
            OutputFormat::Json => serde_json::to_string_pretty(&diff_result)
                .map_err(|e| CliError::Serialization(format!("Failed to format output: {}", e)))?,
            OutputFormat::Text => {
                let mut text = String::new();
                text.push_str(&format!("Comparison:\n\n"));
                text.push_str(&format!("File 1: {}\n", metadata1.path.display()));
                text.push_str(&format!("File 2: {}\n\n", metadata2.path.display()));
                if !added.is_empty() {
                    text.push_str(&format!("Added ecosystems: {}\n", added.join(", ")));
                }
                if !removed.is_empty() {
                    text.push_str(&format!("Removed ecosystems: {}\n", removed.join(", ")));
                }
                if !changed.is_empty() {
                    text.push_str(&format!("Changed ecosystems: {}\n", changed.join(", ")));
                }
                if added.is_empty() && removed.is_empty() && changed.is_empty() {
                    text.push_str("No differences found.\n");
                }
                text
            }
        };

        println!("{}", output);
        Ok(())
    }

    /// Handle plugin subcommands
    fn handle_plugin(&self, cmd: &PluginCommand) -> Result<(), CliError> {
        match cmd {
            PluginCommand::Validate { file } => self.handle_plugin_validate(file),
            PluginCommand::Test { plugin_file, project_path } => self.handle_plugin_test(plugin_file, project_path),
            PluginCommand::Template { ecosystem } => self.handle_plugin_template(ecosystem.as_deref()),
        }
    }

    /// Handle plugin validate subcommand
    fn handle_plugin_validate(&self, file: &PathBuf) -> Result<(), CliError> {
        let content = std::fs::read_to_string(file)
            .map_err(|e| CliError::Io(std::io::Error::other(format!("Failed to read file: {}", e))))?;

        match see_el_eye::plugin_loader::PluginLoader::load_plugin_from_yaml(&content) {
            Ok(plugin) => {
                let output = match self.args.format {
                    OutputFormat::Json => json!({
                        "valid": true,
                        "plugin": {
                            "id": plugin.id,
                            "name": plugin.name,
                            "language": plugin.language
                        }
                    }).to_string(),
                    OutputFormat::Text => {
                        format!("Plugin is valid:\n  ID: {}\n  Name: {}\n  Language: {}\n", 
                            plugin.id, plugin.name, plugin.language)
                    }
                };
                println!("{}", output);
                Ok(())
            }
            Err(e) => {
                let output = match self.args.format {
                    OutputFormat::Json => json!({
                        "valid": false,
                        "error": e.to_string()
                    }).to_string(),
                    OutputFormat::Text => format!("Plugin validation failed: {}\n", e),
                };
                eprintln!("{}", output);
                Err(CliError::Serialization(format!("Plugin validation failed: {}", e)))
            }
        }
    }

    /// Handle plugin test subcommand
    fn handle_plugin_test(&self, plugin_file: &PathBuf, project_path: &PathBuf) -> Result<(), CliError> {
        if !project_path.exists() {
            return Err(CliError::InvalidPath(format!("Project path does not exist: {}", project_path.display())));
        }

        let content = std::fs::read_to_string(plugin_file)
            .map_err(|e| CliError::Io(std::io::Error::other(format!("Failed to read plugin file: {}", e))))?;

        let plugin = see_el_eye::plugin_loader::PluginLoader::load_plugin_from_yaml(&content)
            .map_err(|e| CliError::Serialization(format!("Failed to load plugin: {}", e)))?;

        let detector = Detector::new(project_path);
        let metadata = detector.detect()
            .map_err(|e| CliError::Io(std::io::Error::other(e.to_string())))?;

        let detected = metadata.ecosystems.iter()
            .any(|e| e.name.to_lowercase() == plugin.language.to_lowercase());

        let introspector = PluginIntrospector::new(self.args.timeout);
        let test_results: Value;

        if detected {
            match introspector.introspect_plugins(&[plugin.clone()]) {
                Ok(results) => {
                    test_results = json!({
                        "detected": true,
                        "introspection": "success",
                        "results": results
                    });
                }
                Err(e) => {
                    test_results = json!({
                        "detected": true,
                        "introspection": "failed",
                        "error": e.to_string()
                    });
                }
            }
        } else {
            test_results = json!({
                "detected": false,
                "reason": format!("Ecosystem '{}' not detected in project", plugin.language)
            });
        }

        let output = match self.args.format {
            OutputFormat::Json => serde_json::to_string_pretty(&test_results)
                .map_err(|e| CliError::Serialization(format!("Failed to format output: {}", e)))?,
            OutputFormat::Text => {
                let mut text = String::new();
                text.push_str(&format!("Plugin Test Results:\n\n"));
                text.push_str(&format!("Plugin: {} ({})\n", plugin.name, plugin.id));
                text.push_str(&format!("Project: {}\n\n", project_path.display()));
                if let Some(detected) = test_results.get("detected").and_then(|v| v.as_bool()) {
                    text.push_str(&format!("Detected: {}\n", if detected { "Yes" } else { "No" }));
                }
                if let Some(introspection) = test_results.get("introspection").and_then(|v| v.as_str()) {
                    text.push_str(&format!("Introspection: {}\n", introspection));
                }
                if let Some(error) = test_results.get("error").and_then(|v| v.as_str()) {
                    text.push_str(&format!("Error: {}\n", error));
                }
                text
            }
        };

        println!("{}", output);
        Ok(())
    }

    /// Handle plugin template subcommand
    fn handle_plugin_template(&self, ecosystem: Option<&str>) -> Result<(), CliError> {
        let template = if let Some(eco) = ecosystem {
            format!(r#"id: {eco}-custom
name: {eco} Custom Plugin
language: {eco}
detection:
  files:
    - "manifest.{eco}"
  patterns: []
intents:
  introspect:
    command: ["echo", "introspect"]
    description: "Introspect {eco} project"
    parse: "json"
    timeout_seconds: 30
"#, eco = eco.to_lowercase())
        } else {
            r#"id: custom-plugin
name: Custom Plugin
language: Custom
detection:
  files:
    - "custom.manifest"
  patterns: []
intents:
  introspect:
    command: ["echo", "introspect"]
    description: "Introspect custom project"
    parse: "json"
    timeout_seconds: 30
"#.to_string()
        };

        println!("{}", template);
        Ok(())
    }

    /// Handle generate subcommands
    fn handle_generate(&self, cmd: &GenerateCommand) -> Result<(), CliError> {
        match cmd {
            GenerateCommand::Completions { shell } => self.handle_generate_completions(shell),
        }
    }

    /// Handle generate completions subcommand
    fn handle_generate_completions(&self, shell: &str) -> Result<(), CliError> {
        use clap::CommandFactory;
        let mut cmd = cli::Args::command();
        
        let shell_type = match shell.to_lowercase().as_str() {
            "bash" => clap_complete::Shell::Bash,
            "zsh" => clap_complete::Shell::Zsh,
            "fish" => clap_complete::Shell::Fish,
            _ => return Err(CliError::InvalidPath(format!("Unsupported shell: {}. Use bash, zsh, or fish", shell))),
        };

        clap_complete::generate(shell_type, &mut cmd, "see-el-eye", &mut std::io::stdout());
        Ok(())
    }

    /// Run watch mode: monitor for changes and reanalyze
    fn run_watch_mode(
        &self,
        path: &PathBuf,
        _plugins: &[see_el_eye::plugin::Plugin],
        _introspector: &PluginIntrospector,
    ) -> Result<(), CliError> {
        use std::time::Duration;
        use std::collections::HashMap;

        println!("Watching for changes in: {}", path.display());
        println!("Press Ctrl+C to stop\n");

        let mut last_manifest_hashes: HashMap<String, u64> = HashMap::new();

        loop {
            let detector = Detector::new(path);
            let metadata = match detector.detect() {
                Ok(m) => m,
                Err(e) => {
                    tracing::warn!("Detection error: {}", e);
                    std::thread::sleep(Duration::from_secs(2));
                    continue;
                }
            };

            let mut has_changes = false;
            let mut current_hashes: HashMap<String, u64> = HashMap::new();

            for eco in &metadata.ecosystems {
                for manifest in &eco.manifests {
                    if let Ok(metadata) = std::fs::metadata(manifest) {
                        if let Ok(modified) = metadata.modified() {
                            let hash = modified.duration_since(std::time::UNIX_EPOCH)
                                .unwrap_or_default()
                                .as_secs();
                            current_hashes.insert(manifest.to_string_lossy().to_string(), hash);

                            if let Some(&last_hash) = last_manifest_hashes.get(&manifest.to_string_lossy().to_string()) {
                                if hash != last_hash {
                                    has_changes = true;
                                }
                            } else {
                                has_changes = true;
                            }
                        }
                    }
                }
            }

            if has_changes || last_manifest_hashes.is_empty() {
                println!("\n[{}] Changes detected, reanalyzing...", 
                    chrono::Local::now().format("%H:%M:%S"));
                
                let output = match self.args.format {
                    OutputFormat::Json => {
                        let json_val = serde_json::to_value(&metadata)
                            .map_err(|e| CliError::Serialization(format!("Failed to serialize: {}", e)))?;
                        serde_json::to_string_pretty(&json_val)
                            .map_err(|e| CliError::Serialization(format!("Failed to format: {}", e)))?
                    }
                    OutputFormat::Text => {
                        let mut text = String::new();
                        text.push_str(&format!("Detected {} ecosystem(s):\n", metadata.ecosystems.len()));
                        for eco in &metadata.ecosystems {
                            text.push_str(&format!("  - {} ({} manifest(s))\n", eco.name, eco.manifest_count));
                        }
                        text
                    }
                };

                println!("{}", output);
                last_manifest_hashes = current_hashes;
            }

            std::thread::sleep(Duration::from_secs(2));
        }
    }
    
    fn collect_env_variables(
        ecosystem_meta: &mut see_el_eye::schema::EcosystemMetadata,
        plugins: &[see_el_eye::plugin::Plugin],
        dotenv_files: &[see_el_eye::env_scanner::EnvFileData],
    ) {
        let mut env_data = json!({
            "plugin": {},
            "dotenv": {}
        });
        
        for plugin in plugins {
            for (intent_name, intent) in &plugin.intents {
                if let Some(env_vars) = &intent.env {
                    if !env_vars.is_empty() {
                        let mut intent_env = json!({});
                        for (key, value) in env_vars {
                            intent_env[key] = json!(value);
                        }
                        env_data["plugin"][intent_name] = intent_env;
                    }
                }
            }
        }
        
        for env_file in dotenv_files {
            let file_name = env_file.file_path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown")
                .to_string();
            let mut file_env = json!({});
            for (key, value) in &env_file.variables {
                file_env[key] = json!(value);
            }
            if !file_env.as_object().unwrap().is_empty() {
                env_data["dotenv"][file_name] = file_env;
            }
        }
        
        ecosystem_meta.properties.insert("_env_variables".to_string(), env_data);
    }
}

fn init_logging(verbose: bool) {
    let level = if verbose {
        tracing::Level::DEBUG
    } else {
        tracing::Level::INFO
    };

    tracing_subscriber::fmt()
        .with_max_level(level)
        .with_span_events(FmtSpan::CLOSE)
        .with_writer(std::io::stderr)
        .init();
}

fn main() {
    let args = parse_args();
    init_logging(args.verbose);

    let orchestrator = Orchestrator::new(args);

    match orchestrator.run() {
        Ok(()) => {
            tracing::info!("Completed successfully");
            std::process::exit(0);
        }
        Err(e) => {
            eprintln!("Error: {}", e);
            let code = e.exit_code();
            std::process::exit(code);
        }
    }
}
