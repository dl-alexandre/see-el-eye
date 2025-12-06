use std::process::Command;
use std::fs;
use tempfile::TempDir;

fn run_cli(args: &[&str]) -> std::process::Output {
    Command::new("cargo")
        .args(&["run", "--release", "--"])
        .args(args)
        .output()
        .expect("Failed to execute CLI")
}

#[test]
fn test_cache_stats_subcommand() {
    let output = run_cli(&["--format", "json", "cache", "stats"]);
    assert!(output.status.success(), "Cache stats should succeed");
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(json.is_ok(), "Cache stats output should be valid JSON");
    
    let json_val = json.unwrap();
    assert!(json_val.get("total_entries").is_some());
    assert!(json_val.get("ecosystems_count").is_some());
    assert!(json_val.get("cache_file_size_bytes").is_some());
}

#[test]
fn test_cache_stats_text_format() {
    let output = run_cli(&["--format", "text", "cache", "stats"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Cache Statistics"));
}

#[test]
fn test_cache_inspect_subcommand() {
    let output = run_cli(&["--format", "json", "cache", "inspect"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(json.is_ok());
    
    let json_val = json.unwrap();
    assert!(json_val.get("ecosystems").is_some());
}

#[test]
fn test_cache_inspect_with_ecosystem() {
    let output = run_cli(&["--format", "json", "cache", "inspect", "rust"]);
    assert!(output.status.success());
}

#[test]
fn test_cache_clear_all() {
    let output = run_cli(&["--cache", "tests/fixtures/rust-project"]);
    assert!(output.status.success());
    
    let output = run_cli(&["cache", "clear"]);
    assert!(output.status.success());
}

#[test]
fn test_cache_clear_ecosystem() {
    let output = run_cli(&["cache", "clear", "rust"]);
    assert!(output.status.success());
}

#[test]
fn test_cache_prune() {
    let output = run_cli(&["cache", "prune"]);
    assert!(output.status.success());
}

#[test]
fn test_cache_prune_with_days() {
    let output = run_cli(&["cache", "prune", "--older-than", "7"]);
    assert!(output.status.success());
}

#[test]
fn test_batch_subcommand() {
    let temp_dir = TempDir::new().unwrap();
    let file_path = temp_dir.path().join("paths.txt");
    fs::write(&file_path, "tests/fixtures/rust-project\ntests/fixtures/node-project").unwrap();
    
    let output = run_cli(&["--format", "json", "batch", "--file", file_path.to_str().unwrap()]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(json.is_ok());
    
    let json_val = json.unwrap();
    assert!(json_val.get("total_paths").is_some());
    assert!(json_val.get("results").is_some());
}

#[test]
fn test_batch_with_paths() {
    let output = run_cli(&["--format", "json", "batch", "tests/fixtures/rust-project", "tests/fixtures/node-project"]);
    assert!(output.status.success());
}

#[test]
fn test_batch_compare() {
    let output = run_cli(&["--format", "json", "batch", "--compare", "tests/fixtures/rust-project", "tests/fixtures/node-project"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(json.is_ok());
    
    let json_val = json.unwrap();
    assert!(json_val.get("ecosystems").is_some());
}

#[test]
fn test_export_json() {
    let temp_dir = TempDir::new().unwrap();
    let output_file = temp_dir.path().join("export.json");
    
    let output = run_cli(&["export", "--output", output_file.to_str().unwrap(), "--format", "json", "tests/fixtures/rust-project"]);
    assert!(output.status.success());
    assert!(output_file.exists());
    
    let content = fs::read_to_string(&output_file).unwrap();
    let json: Result<serde_json::Value, _> = serde_json::from_str(&content);
    assert!(json.is_ok());
}

#[test]
fn test_export_yaml() {
    let temp_dir = TempDir::new().unwrap();
    let output_file = temp_dir.path().join("export.yaml");
    
    let output = run_cli(&["export", "--output", output_file.to_str().unwrap(), "--format", "yaml", "tests/fixtures/rust-project"]);
    assert!(output.status.success());
    assert!(output_file.exists());
}

#[test]
fn test_export_csv() {
    let temp_dir = TempDir::new().unwrap();
    let output_file = temp_dir.path().join("export.csv");
    
    let output = run_cli(&["export", "--output", output_file.to_str().unwrap(), "--format", "csv", "tests/fixtures/rust-project"]);
    assert!(output.status.success());
    assert!(output_file.exists());
    
    let content = fs::read_to_string(&output_file).unwrap();
    assert!(content.contains("path,ecosystem"));
}

#[test]
fn test_import_json() {
    let temp_dir = TempDir::new().unwrap();
    let export_file = temp_dir.path().join("export.json");
    
    run_cli(&["export", "--output", export_file.to_str().unwrap(), "--format", "json", "tests/fixtures/rust-project"]);
    
    let output = run_cli(&["--format", "json", "import", "--input", export_file.to_str().unwrap()]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(json.is_ok());
}

#[test]
fn test_import_compare() {
    let temp_dir = TempDir::new().unwrap();
    let export_file = temp_dir.path().join("export.json");
    
    run_cli(&["export", "--output", export_file.to_str().unwrap(), "--format", "json", "tests/fixtures/rust-project"]);
    
    let output = run_cli(&["--format", "json", "import", "--input", export_file.to_str().unwrap(), "--compare", "tests/fixtures/rust-project"]);
    assert!(output.status.success());
}

#[test]
fn test_diff_subcommand() {
    let temp_dir = TempDir::new().unwrap();
    let file1 = temp_dir.path().join("export1.json");
    let file2 = temp_dir.path().join("export2.json");
    
    run_cli(&["export", "--output", file1.to_str().unwrap(), "--format", "json", "tests/fixtures/rust-project"]);
    run_cli(&["export", "--output", file2.to_str().unwrap(), "--format", "json", "tests/fixtures/node-project"]);
    
    let output = run_cli(&["--format", "json", "diff", file1.to_str().unwrap(), file2.to_str().unwrap()]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(json.is_ok());
    
    let json_val = json.unwrap();
    assert!(json_val.get("file1").is_some());
    assert!(json_val.get("file2").is_some());
}

#[test]
fn test_query_flag() {
    let output = run_cli(&["--format", "json", "--query", "ecosystems", "--validate-only", "tests/fixtures/rust-project"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(json.is_ok());
}

#[test]
fn test_select_flag() {
    let output = run_cli(&["--format", "json", "--select", "path,ecosystems", "--validate-only", "tests/fixtures/rust-project"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(json.is_ok());
    
    let json_val = json.unwrap();
    assert!(json_val.get("path").is_some());
    assert!(json_val.get("ecosystems").is_some());
}

#[test]
fn test_plugin_validate() {
    let temp_dir = TempDir::new().unwrap();
    let plugin_file = temp_dir.path().join("plugin.yaml");
    fs::write(&plugin_file, r#"
id: test-plugin
name: Test Plugin
language: Test
detection:
  files:
    - "test.manifest"
  patterns: []
intents:
  introspect:
    command: ["echo", "test"]
    description: "Test introspection"
    parse: "json"
    timeout_seconds: 30
"#).unwrap();
    
    let output = run_cli(&["--format", "json", "plugin", "validate", plugin_file.to_str().unwrap()]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(json.is_ok());
    
    let json_val = json.unwrap();
    assert_eq!(json_val.get("valid").and_then(|v| v.as_bool()), Some(true));
}

#[test]
fn test_plugin_validate_invalid() {
    let temp_dir = TempDir::new().unwrap();
    let plugin_file = temp_dir.path().join("plugin.yaml");
    fs::write(&plugin_file, "invalid: yaml: content: [").unwrap();
    
    let output = run_cli(&["plugin", "validate", plugin_file.to_str().unwrap()]);
    assert!(!output.status.success());
}

#[test]
fn test_plugin_test() {
    let temp_dir = TempDir::new().unwrap();
    let plugin_file = temp_dir.path().join("plugin.yaml");
    fs::write(&plugin_file, r#"
id: rust
name: Rust Plugin
language: Rust
detection:
  files:
    - "Cargo.toml"
  patterns: []
intents:
  introspect:
    command: ["echo", "{}"]
    description: "Test introspection"
    parse: "json"
    timeout_seconds: 30
"#).unwrap();
    
    let output = run_cli(&["--format", "json", "plugin", "test", plugin_file.to_str().unwrap(), "tests/fixtures/rust-project"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(json.is_ok());
    
    let json_val = json.unwrap();
    assert!(json_val.get("detected").is_some());
}

#[test]
fn test_plugin_template() {
    let output = run_cli(&["plugin", "template"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("id:"));
    assert!(stdout.contains("detection:"));
    assert!(stdout.contains("intents:"));
}

#[test]
fn test_plugin_template_with_ecosystem() {
    let output = run_cli(&["plugin", "template", "python"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("python"));
}

#[test]
fn test_generate_completions_bash() {
    let output = run_cli(&["generate", "completions", "bash"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_generate_completions_zsh() {
    let output = run_cli(&["generate", "completions", "zsh"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_generate_completions_fish() {
    let output = run_cli(&["generate", "completions", "fish"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!stdout.is_empty());
}

#[test]
fn test_generate_completions_invalid_shell() {
    let output = run_cli(&["generate", "completions", "invalid"]);
    assert!(!output.status.success());
}


