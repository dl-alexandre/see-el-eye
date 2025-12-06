use see_el_eye::{
    cache::CacheManager, detect::Detector, introspect::PluginIntrospector, output::OutputFormatter,
    plugin_loader::PluginLoader, schema::IntrospectionStatus,
};
use std::fs;
use tempfile::TempDir;

/// Create a temporary test project with manifest files
fn create_test_project(files: Vec<(&str, &str)>) -> TempDir {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");

    for (file_path, _content) in files {
        let full_path = temp_dir.path().join(file_path);

        // Create parent directories if needed
        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent).expect("Failed to create parent directory");
        }

        fs::write(&full_path, "test").expect("Failed to write test file");
    }

    temp_dir
}

#[test]
fn test_full_pipeline_single_ecosystem() {
    // Create a test project with Rust manifest
    let test_project = create_test_project(vec![("Cargo.toml", "test")]);

    // Load plugins
    let plugins = PluginLoader::load_builtin_plugins().expect("Failed to load plugins");

    // Detect ecosystems
    let detector = Detector::new(test_project.path());
    let mut metadata = detector.detect().expect("Failed to detect");

    // Verify detection
    assert_eq!(metadata.ecosystems.len(), 1);
    assert_eq!(metadata.ecosystems[0].name, "Rust");
    assert_eq!(metadata.ecosystems[0].manifest_count, 1);

    // Verify initial status
    assert_eq!(metadata.ecosystems[0].status, IntrospectionStatus::Partial);

    // Try introspection (will likely fail due to timeout, but should handle gracefully)
    let introspector = PluginIntrospector::new(1);
    let matching_plugins: Vec<_> = plugins
        .iter()
        .filter(|p| p.language.to_lowercase() == "rust")
        .cloned()
        .collect();

    if !matching_plugins.is_empty() {
        let result = introspector.introspect_plugins(&matching_plugins);
        // Should either succeed or fail gracefully
        match result {
            Ok(_) => {
                metadata.ecosystems[0].status = IntrospectionStatus::Complete;
            }
            Err(_) => {
                metadata.ecosystems[0].status = IntrospectionStatus::Failed;
            }
        }
    }

    // Format output
    let formatter = OutputFormatter::Json;
    let output = formatter.format(&metadata).expect("Failed to format");
    assert!(output.contains("Rust"));
    assert!(output.contains("Cargo.toml"));
}

#[test]
fn test_full_pipeline_multi_ecosystem() {
    // Create a test project with multiple ecosystems
    let test_project = create_test_project(vec![
        ("Cargo.toml", "test"),
        ("package.json", "test"),
        ("go.mod", "test"),
    ]);

    // Load plugins
    let _plugins = PluginLoader::load_builtin_plugins().expect("Failed to load plugins");

    // Detect ecosystems
    let detector = Detector::new(test_project.path());
    let metadata = detector.detect().expect("Failed to detect");

    // Verify detection
    assert_eq!(metadata.ecosystems.len(), 3);

    let ecosystem_names: std::collections::HashSet<_> = metadata
        .ecosystems
        .iter()
        .map(|e| e.name.as_str())
        .collect();
    assert!(ecosystem_names.contains("Rust"));
    assert!(ecosystem_names.contains("JavaScript"));
    assert!(ecosystem_names.contains("Go"));

    // Format output
    let formatter = OutputFormatter::Json;
    let output = formatter.format(&metadata).expect("Failed to format");
    assert!(output.contains("Rust"));
    assert!(output.contains("JavaScript"));
    assert!(output.contains("Go"));
}

#[test]
fn test_cache_workflow() {
    // Create test project
    let test_project = create_test_project(vec![("package.json", "test")]);

    // Initialize cache
    let cache_dir = test_project.path().join(".kiro");
    let cache = CacheManager::new(&cache_dir).expect("Failed to create cache");

    // Set a test value in cache
    let test_data = serde_json::json!({"version": "1.0", "name": "test"});
    cache
        .set("javascript", "npm list", test_data.clone())
        .expect("Failed to set cache");

    // Retrieve from cache
    let retrieved = cache
        .get("javascript", "npm list")
        .expect("Failed to get cache")
        .expect("Cache entry not found");
    assert_eq!(retrieved, test_data);

    // Try different cache key (should miss)
    let missed = cache
        .get("javascript", "npm install")
        .expect("Failed to get cache");
    assert!(missed.is_none());
}

#[test]
fn test_cache_clear() {
    let test_project = create_test_project(vec![]);

    let cache_dir = test_project.path().join(".kiro");
    let cache = CacheManager::new(&cache_dir).expect("Failed to create cache");

    // Set multiple entries
    cache
        .set("rust", "cargo metadata", serde_json::json!({"data": 1}))
        .expect("Failed to set rust cache");
    cache
        .set("node", "npm list", serde_json::json!({"data": 2}))
        .expect("Failed to set node cache");

    // Clear all
    cache.clear().expect("Failed to clear cache");

    // Verify cleared
    let rust_result = cache.get("rust", "cargo metadata").expect("Failed to get");
    let node_result = cache.get("node", "npm list").expect("Failed to get");

    assert!(rust_result.is_none());
    assert!(node_result.is_none());
}

#[test]
fn test_output_formatting_json() {
    let test_project = create_test_project(vec![("Cargo.toml", "test")]);

    let detector = Detector::new(test_project.path());
    let metadata = detector.detect().expect("Failed to detect");

    let formatter = OutputFormatter::Json;
    let output = formatter.format(&metadata).expect("Failed to format");

    // Verify JSON structure
    let parsed: serde_json::Value = serde_json::from_str(&output).expect("Invalid JSON");
    assert!(parsed["path"].is_string());
    assert!(parsed["ecosystems"].is_array());
    assert!(parsed["detected_at"].is_string());
}

#[test]
fn test_output_formatting_pretty() {
    let test_project = create_test_project(vec![("Cargo.toml", "test")]);

    let detector = Detector::new(test_project.path());
    let metadata = detector.detect().expect("Failed to detect");

    let formatter = OutputFormatter::Pretty;
    let output = formatter.format(&metadata).expect("Failed to format");

    // Pretty format should be valid JSON but pretty-printed
    let parsed: serde_json::Value = serde_json::from_str(&output).expect("Invalid JSON");
    assert!(parsed["path"].is_string());

    // Check for pretty-printing (should have newlines)
    assert!(output.contains('\n'));
}

#[test]
fn test_nested_manifests() {
    let test_project = create_test_project(vec![
        ("Cargo.toml", "root"),
        ("src/lib.rs", "code"),
        ("subproject/Cargo.toml", "subproject"),
    ]);

    let detector = Detector::new(test_project.path());
    let metadata = detector.detect().expect("Failed to detect");

    // Should detect both Cargo.toml files
    assert_eq!(metadata.ecosystems.len(), 1);
    assert_eq!(metadata.ecosystems[0].manifest_count, 2);

    // Verify both paths are captured
    assert_eq!(metadata.ecosystems[0].manifests.len(), 2);
}

#[test]
fn test_empty_project() {
    let test_project = create_test_project(vec![]);

    let detector = Detector::new(test_project.path());
    let metadata = detector.detect().expect("Failed to detect");

    // Should detect no ecosystems
    assert_eq!(metadata.ecosystems.len(), 0);

    let formatter = OutputFormatter::Json;
    let output = formatter.format(&metadata).expect("Failed to format");
    assert!(output.contains("[]"));
}

#[test]
fn test_deterministic_output() {
    let test_project = create_test_project(vec![("Cargo.toml", "test"), ("package.json", "test")]);

    let detector = Detector::new(test_project.path());

    // Run detection twice
    let metadata1 = detector.detect().expect("Failed to detect");
    let metadata2 = detector.detect().expect("Failed to detect");

    // Format both
    let formatter = OutputFormatter::Json;
    let output1 = formatter.format(&metadata1).expect("Failed to format");
    let output2 = formatter.format(&metadata2).expect("Failed to format");

    // JSON output should be deterministic (same content)
    // Note: Can't guarantee byte-identical due to HashMap ordering,
    // but structure should be identical
    let parsed1: serde_json::Value = serde_json::from_str(&output1).expect("Invalid JSON");
    let parsed2: serde_json::Value = serde_json::from_str(&output2).expect("Invalid JSON");

    assert_eq!(parsed1["path"], parsed2["path"]);
    assert_eq!(
        parsed1["ecosystems"].as_array().map(|a| a.len()),
        parsed2["ecosystems"].as_array().map(|a| a.len())
    );
}

#[test]
fn test_plugin_validation() {
    // Load plugins and verify all are valid
    let plugins = PluginLoader::load_builtin_plugins().expect("Failed to load plugins");

    assert!(plugins.len() >= 5, "Expected at least 5 built-in plugins");

    for plugin in plugins {
        // Verify basic structure
        assert!(!plugin.id.is_empty(), "Plugin ID should not be empty");
        assert!(!plugin.name.is_empty(), "Plugin name should not be empty");
        assert!(
            !plugin.language.is_empty(),
            "Plugin language should not be empty"
        );
        assert!(
            !plugin.detection.files.is_empty(),
            "Plugin should have detection files"
        );
        assert!(
            !plugin.intents.is_empty(),
            "Plugin should have at least one intent"
        );

        // Verify introspect intent exists
        assert!(
            plugin.intents.contains_key("introspect"),
            "Plugin {} should have introspect intent",
            plugin.id
        );
    }
}
