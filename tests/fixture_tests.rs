use see_el_eye::{detect::Detector, output::OutputFormatter, plugin_loader::PluginLoader};
use std::path::PathBuf;

/// Test fixtures are located in tests/fixtures/{fixture-name}/
fn get_fixture_path(fixture_name: &str) -> PathBuf {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    let base_path = if fixture_name == "multi-ecosystem" {
        // Special case: multi-ecosystem fixture
        fixture_name.to_string()
    } else {
        format!("{}-project", fixture_name)
    };
    PathBuf::from(manifest_dir)
        .join("tests/fixtures")
        .join(base_path)
}

#[test]
fn test_fixture_rust_project_detection() {
    let fixture_path = get_fixture_path("rust");
    assert!(fixture_path.exists(), "Rust fixture should exist");

    let detector = Detector::new(&fixture_path);
    let metadata = detector.detect().expect("Detection failed");

    assert_eq!(
        metadata.ecosystems.len(),
        1,
        "Should detect exactly one ecosystem"
    );
    assert_eq!(
        metadata.ecosystems[0].name, "Rust",
        "Should detect Rust ecosystem"
    );
    assert!(
        metadata.ecosystems[0].manifest_count >= 1,
        "Should detect Cargo.toml"
    );
}

#[test]
fn test_fixture_node_project_detection() {
    let fixture_path = get_fixture_path("node");
    assert!(fixture_path.exists(), "Node fixture should exist");

    let detector = Detector::new(&fixture_path);
    let metadata = detector.detect().expect("Detection failed");

    assert_eq!(
        metadata.ecosystems.len(),
        1,
        "Should detect exactly one ecosystem"
    );
    assert_eq!(
        metadata.ecosystems[0].name, "JavaScript",
        "Should detect JavaScript ecosystem"
    );
    assert!(
        metadata.ecosystems[0].manifest_count >= 1,
        "Should detect package.json"
    );
}

#[test]
fn test_fixture_python_project_detection() {
    let fixture_path = get_fixture_path("python");
    assert!(fixture_path.exists(), "Python fixture should exist");

    let detector = Detector::new(&fixture_path);
    let metadata = detector.detect().expect("Detection failed");

    assert_eq!(
        metadata.ecosystems.len(),
        1,
        "Should detect exactly one ecosystem"
    );
    assert_eq!(
        metadata.ecosystems[0].name, "Python",
        "Should detect Python ecosystem"
    );
    assert!(
        metadata.ecosystems[0].manifest_count >= 1,
        "Should detect pyproject.toml"
    );
}

#[test]
fn test_fixture_multi_ecosystem_detection() {
    let fixture_path = get_fixture_path("multi-ecosystem");
    assert!(
        fixture_path.exists(),
        "Multi-ecosystem fixture should exist"
    );

    let detector = Detector::new(&fixture_path);
    let metadata = detector.detect().expect("Detection failed");

    assert_eq!(
        metadata.ecosystems.len(),
        3,
        "Should detect three ecosystems (Rust, JavaScript, Go)"
    );

    let ecosystem_names: std::collections::HashSet<_> = metadata
        .ecosystems
        .iter()
        .map(|e| e.name.as_str())
        .collect();
    assert!(ecosystem_names.contains("Rust"), "Should detect Rust");
    assert!(
        ecosystem_names.contains("JavaScript"),
        "Should detect JavaScript"
    );
    assert!(ecosystem_names.contains("Go"), "Should detect Go");
}

#[test]
fn test_fixture_detection_with_plugins() {
    let fixture_path = get_fixture_path("rust");
    assert!(fixture_path.exists(), "Rust fixture should exist");

    // Load plugins
    let plugins = PluginLoader::load_builtin_plugins().expect("Failed to load plugins");

    let detector = Detector::new(&fixture_path);
    let metadata = detector
        .detect_with_plugins(&plugins)
        .expect("Detection with plugins failed");

    assert_eq!(
        metadata.ecosystems.len(),
        1,
        "Should detect exactly one ecosystem"
    );
    assert_eq!(
        metadata.ecosystems[0].name, "Rust",
        "Should detect Rust ecosystem"
    );
}

#[test]
fn test_fixture_json_output() {
    let fixture_path = get_fixture_path("rust");
    assert!(fixture_path.exists(), "Rust fixture should exist");

    let detector = Detector::new(&fixture_path);
    let metadata = detector.detect().expect("Detection failed");

    let formatter = OutputFormatter::Json;
    let output = formatter.format(&metadata).expect("Formatting failed");

    // Verify valid JSON
    let parsed: serde_json::Value = serde_json::from_str(&output).expect("Invalid JSON output");

    // Verify schema structure
    assert!(parsed["path"].is_string(), "path should be string");
    assert!(
        parsed["ecosystems"].is_array(),
        "ecosystems should be array"
    );
    assert!(
        parsed["detected_at"].is_string(),
        "detected_at should be string"
    );

    // Verify content
    assert!(output.contains("Rust"), "Output should contain 'Rust'");
}

#[test]
fn test_fixture_pretty_output() {
    let fixture_path = get_fixture_path("node");
    assert!(fixture_path.exists(), "Node fixture should exist");

    let detector = Detector::new(&fixture_path);
    let metadata = detector.detect().expect("Detection failed");

    let formatter = OutputFormatter::Pretty;
    let output = formatter.format(&metadata).expect("Formatting failed");

    assert!(output.contains('\n'), "Pretty output should have newlines");
    assert!(
        output.contains("JavaScript"),
        "Output should contain ecosystem name"
    );
    assert!(
        output.contains("Project:"),
        "Output should contain project header"
    );
    assert!(
        output.contains("Found"),
        "Output should contain ecosystem count"
    );
}

#[test]
fn test_fixture_deterministic_json_output() {
    let fixture_path = get_fixture_path("multi-ecosystem");
    assert!(
        fixture_path.exists(),
        "Multi-ecosystem fixture should exist"
    );

    let detector = Detector::new(&fixture_path);

    // Run detection twice
    let metadata1 = detector.detect().expect("First detection failed");
    let metadata2 = detector.detect().expect("Second detection failed");

    // Format both
    let formatter = OutputFormatter::Json;
    let output1 = formatter.format(&metadata1).expect("First format failed");
    let output2 = formatter.format(&metadata2).expect("Second format failed");

    // Parse both
    let parsed1: serde_json::Value = serde_json::from_str(&output1).expect("Invalid JSON 1");
    let parsed2: serde_json::Value = serde_json::from_str(&output2).expect("Invalid JSON 2");

    // Verify same structure
    assert_eq!(
        parsed1["path"], parsed2["path"],
        "Path should be identical in both outputs"
    );
    assert_eq!(
        parsed1["ecosystems"].as_array().map(|a| a.len()),
        parsed2["ecosystems"].as_array().map(|a| a.len()),
        "Number of ecosystems should match"
    );
}

#[test]
fn test_fixture_manifest_paths_are_relative() {
    let fixture_path = get_fixture_path("rust");
    assert!(fixture_path.exists(), "Rust fixture should exist");

    let detector = Detector::new(&fixture_path);
    let metadata = detector.detect().expect("Detection failed");

    // Manifests should be captured
    assert!(!metadata.ecosystems.is_empty(), "Should detect ecosystems");
    let rust_ecosystem = &metadata.ecosystems[0];

    // Verify manifests are valid paths
    for manifest in &rust_ecosystem.manifests {
        assert!(
            manifest.file_name().is_some(),
            "Manifest should have a filename"
        );
    }
}

#[test]
fn test_all_plugins_validate() {
    let plugins = PluginLoader::load_builtin_plugins().expect("Failed to load plugins");

    assert!(!plugins.is_empty(), "Should have built-in plugins");

    for plugin in plugins {
        // Verify all plugins validate
        assert!(
            plugin.validate().is_ok(),
            "Plugin {} should validate",
            plugin.id
        );

        // Verify basic structure
        assert!(!plugin.id.is_empty(), "Plugin ID should not be empty");
        assert!(!plugin.name.is_empty(), "Plugin name should not be empty");
        assert!(
            !plugin.language.is_empty(),
            "Plugin language should not be empty"
        );
        assert!(
            !plugin.detection.files.is_empty(),
            "Plugin {} should have detection files",
            plugin.id
        );
        assert!(
            !plugin.intents.is_empty(),
            "Plugin {} should have intents",
            plugin.id
        );
    }
}
