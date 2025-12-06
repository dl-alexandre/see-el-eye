use std::process::Command;

#[test]
fn test_explain_flag() {
    let output = Command::new("cargo")
        .args(&["run", "--", "--explain", "tests/fixtures/rust-project"])
        .output()
        .expect("Failed to execute CLI");
    assert!(output.status.success(), "Explain command should succeed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(json.is_ok(), "Explain output should be valid JSON. Got: {}", stdout);
    
    let json_val = json.unwrap();
    assert!(json_val.get("command").is_some(), "Should have 'command' field");
    assert!(json_val.get("version").is_some(), "Should have 'version' field");
    assert!(json_val.get("plugins_loaded").is_some(), "Should have 'plugins_loaded' field");
    assert!(json_val.get("cache_status").is_some(), "Should have 'cache_status' field");
    assert!(json_val.get("detection_trace").is_some(), "Should have 'detection_trace' field");
    
    let trace = json_val.get("detection_trace").unwrap();
    assert!(trace.is_array(), "detection_trace should be an array");
}

#[test]
fn test_list_plugins_subcommand() {
    let output = Command::new("cargo")
        .args(&["run", "--", "--format", "json", "list-plugins"])
        .output()
        .expect("Failed to execute CLI");
    assert!(output.status.success(), "List plugins should succeed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(json.is_ok(), "List plugins output should be valid JSON. Got: {}", stdout);
    
    let json_val = json.unwrap();
    assert!(json_val.is_array(), "Should return an array of plugins");
    
    if let Some(plugins) = json_val.as_array() {
        assert!(!plugins.is_empty(), "Should have at least one plugin");
        if let Some(first_plugin) = plugins.first() {
            assert!(first_plugin.get("id").is_some(), "Plugin should have 'id'");
            assert!(first_plugin.get("name").is_some(), "Plugin should have 'name'");
            assert!(first_plugin.get("language").is_some(), "Plugin should have 'language'");
        }
    }
}

#[test]
fn test_list_plugins_text_format() {
    let output = Command::new("cargo")
        .args(&["run", "--", "--format", "text", "list-plugins"])
        .output()
        .expect("Failed to execute CLI");
    assert!(output.status.success(), "List plugins text format should succeed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Plugin:"), "Text output should contain plugin info. Got: {}", stdout);
}

#[test]
fn test_inspect_plugin_subcommand() {
    let output = Command::new("cargo")
        .args(&["run", "--", "--format", "json", "inspect-plugin", "rust"])
        .output()
        .expect("Failed to execute CLI");
    assert!(output.status.success(), "Inspect plugin should succeed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(json.is_ok(), "Inspect plugin output should be valid JSON. Got: {}", stdout);
    
    let json_val = json.unwrap();
    assert_eq!(json_val.get("id").and_then(|v| v.as_str()), Some("rust"));
    assert!(json_val.get("detection").is_some(), "Should have 'detection' field");
    assert!(json_val.get("intents").is_some(), "Should have 'intents' field");
}

#[test]
fn test_inspect_plugin_not_found() {
    let output = Command::new("cargo")
        .args(&["run", "--", "inspect-plugin", "nonexistent-plugin"])
        .output()
        .expect("Failed to execute CLI");
    assert!(!output.status.success(), "Should fail for nonexistent plugin");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("not found") || stderr.contains("Error"), "Should indicate plugin not found. Got: {}", stderr);
}

#[test]
fn test_filter_ecosystem_flag() {
    let output = Command::new("cargo")
        .args(&["run", "--", "--filter-ecosystem", "Rust", "--validate-only", "tests/fixtures/multi-ecosystem"])
        .output()
        .expect("Failed to execute CLI");
    assert!(output.status.success(), "Filter ecosystem should succeed");
}

#[test]
fn test_only_failures_flag() {
    let output = Command::new("cargo")
        .args(&["run", "--", "--only-failures", "--validate-only", "tests/fixtures/rust-project"])
        .output()
        .expect("Failed to execute CLI");
    assert!(output.status.success(), "Only failures flag should succeed");
}

#[test]
fn test_min_confidence_flag() {
    let output = Command::new("cargo")
        .args(&["run", "--", "--min-confidence", "0.5", "--validate-only", "tests/fixtures/rust-project"])
        .output()
        .expect("Failed to execute CLI");
    assert!(output.status.success(), "Min confidence flag should succeed");
}

#[test]
fn test_min_confidence_invalid_range() {
    let output = Command::new("cargo")
        .args(&["run", "--", "--min-confidence", "1.5", "--validate-only", "tests/fixtures/rust-project"])
        .output()
        .expect("Failed to execute CLI");
    assert!(!output.status.success(), "Should fail for invalid confidence range");
}

#[test]
fn test_health_check_subcommand() {
    let output = Command::new("cargo")
        .args(&["run", "--", "--format", "json", "health-check"])
        .output()
        .expect("Failed to execute CLI");
    assert!(output.status.success(), "Health check should succeed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(json.is_ok(), "Health check output should be valid JSON. Got: {}", stdout);
    
    let json_val = json.unwrap();
    assert!(json_val.get("status").is_some(), "Should have 'status' field");
    assert!(json_val.get("plugins").is_some(), "Should have 'plugins' field");
    assert!(json_val.get("cache").is_some(), "Should have 'cache' field");
}

#[test]
fn test_health_check_text_format() {
    let output = Command::new("cargo")
        .args(&["run", "--", "--format", "text", "health-check"])
        .output()
        .expect("Failed to execute CLI");
    assert!(output.status.success(), "Health check text format should succeed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Health Check Status"), "Text output should contain status. Got: {}", stdout);
}

#[test]
fn test_dry_run_flag() {
    let output = Command::new("cargo")
        .args(&["run", "--", "--dry-run", "--cache", "--validate-only", "tests/fixtures/rust-project"])
        .output()
        .expect("Failed to execute CLI");
    assert!(output.status.success(), "Dry run should succeed");
}

#[test]
fn test_validate_only_flag() {
    let output = Command::new("cargo")
        .args(&["run", "--", "--validate-only", "tests/fixtures/rust-project"])
        .output()
        .expect("Failed to execute CLI");
    assert!(output.status.success(), "Validate-only should succeed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Validation Results") || stdout.contains("ecosystems"), "Should show validation results. Got: {}", stdout);
}

#[test]
fn test_validate_only_json_format() {
    let output = Command::new("cargo")
        .args(&["run", "--", "--validate-only", "--format", "json", "tests/fixtures/rust-project"])
        .output()
        .expect("Failed to execute CLI");
    assert!(output.status.success(), "Validate-only JSON should succeed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(json.is_ok(), "Validate-only output should be valid JSON. Got: {}", stdout);
}

#[test]
fn test_combine_filters() {
    let output = Command::new("cargo")
        .args(&["run", "--", "--filter-ecosystem", "Rust", "--min-confidence", "0.8", "--validate-only", "tests/fixtures/multi-ecosystem"])
        .output()
        .expect("Failed to execute CLI");
    assert!(output.status.success(), "Combined filters should succeed");
}

#[test]
fn test_explain_with_cache() {
    let output = Command::new("cargo")
        .args(&["run", "--", "--explain", "--cache", "tests/fixtures/rust-project"])
        .output()
        .expect("Failed to execute CLI");
    assert!(output.status.success(), "Explain with cache should succeed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    let cache_status = json.get("cache_status").and_then(|v| v.as_str()).unwrap();
    assert!(cache_status.contains("hit") || cache_status.contains("miss") || cache_status.contains("disabled"), "Cache status should be valid");
}

