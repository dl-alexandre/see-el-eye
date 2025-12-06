/// Tests for CLI argument validation and exit codes
use std::process::Command;

/// Helper to run the binary with arguments
fn run_cli(args: &[&str]) -> std::process::Output {
    Command::new("cargo")
        .args(&["run", "--release", "--"])
        .args(args)
        .output()
        .expect("Failed to execute CLI")
}

// ============================================================================
// VERSION AND HELP TESTS
// ============================================================================

#[test]
fn test_cli_version_flag() {
    let output = run_cli(&["--version"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("see-el-eye") || stdout.contains("0.1.0"));
}

#[test]
fn test_cli_help_flag() {
    let output = run_cli(&["--help"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Usage") || stdout.contains("OPTIONS"));
}

#[test]
fn test_cli_help_short_flag() {
    let output = run_cli(&["-h"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("Usage") || stdout.contains("OPTIONS"));
}

// ============================================================================
// SCHEMA SUBCOMMAND TESTS
// ============================================================================

#[test]
fn test_cli_schema_subcommand() {
    let output = run_cli(&["schema"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    // Schema should be valid JSON
    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(json.is_ok(), "Schema output should be valid JSON");
}

#[test]
fn test_cli_schema_json_output_is_valid() {
    let output = run_cli(&["schema"]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    let json: Result<serde_json::Value, _> = serde_json::from_str(&stdout);
    assert!(json.is_ok(), "Schema output should be valid JSON");
}

// ============================================================================
// PATH ARGUMENT TESTS
// ============================================================================

#[test]
fn test_cli_missing_path() {
    let output = run_cli(&[]);
    // Should fail because path is required
    assert!(!output.status.success());
}

#[test]
fn test_cli_nonexistent_path() {
    let output = run_cli(&["/nonexistent/path/xyz"]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("does not exist") || stderr.contains("Error"),
        "Should indicate path doesn't exist"
    );
}

#[test]
fn test_cli_current_directory() {
    let output = run_cli(&["."]);
    assert!(output.status.success());
}

// ============================================================================
// FORMAT FLAG TESTS
// ============================================================================

#[test]
fn test_cli_format_json() {
    let output = run_cli(&["--format", "json", "."]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    // Filter out log messages (they go to stderr)
    // Find the JSON part by looking for the opening brace
    if let Some(json_start) = stdout.find('{') {
        let json_part = &stdout[json_start..];
        let json: Result<serde_json::Value, _> = serde_json::from_str(json_part);
        assert!(json.is_ok(), "Should output valid JSON");
    }
}

#[test]
fn test_cli_format_short_flag() {
    let output = run_cli(&["-f", "json", "."]);
    assert!(output.status.success());
}

#[test]
fn test_cli_format_text() {
    let output = run_cli(&["--format", "text", "."]);
    assert!(output.status.success());
}

// ============================================================================
// TIMEOUT FLAG TESTS
// ============================================================================

#[test]
fn test_cli_timeout_valid() {
    let output = run_cli(&["--timeout", "60", "."]);
    assert!(output.status.success());
}

#[test]
fn test_cli_timeout_short_flag() {
    let output = run_cli(&["-t", "30", "."]);
    assert!(output.status.success());
}

#[test]
fn test_cli_timeout_zero() {
    let output = run_cli(&["--timeout", "0", "."]);
    // Should fail: timeout must be > 0
    assert!(!output.status.success());
}

#[test]
fn test_cli_timeout_negative() {
    let output = run_cli(&["--timeout", "-5", "."]);
    // Should fail: timeout must be > 0
    assert!(!output.status.success());
}

// ============================================================================
// VERBOSE FLAG TESTS
// ============================================================================

#[test]
fn test_cli_verbose_flag() {
    let output = run_cli(&["--verbose", "."]);
    assert!(output.status.success());
    // Verbose output should have DEBUG logs (which go to stderr)
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("DEBUG") || stderr.contains("Detecting"));
}

#[test]
fn test_cli_verbose_short_flag() {
    let output = run_cli(&["-v", "."]);
    assert!(output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("DEBUG") || stderr.contains("Detecting"));
}

// ============================================================================
// CACHE FLAG TESTS
// ============================================================================

#[test]
fn test_cli_cache_flag() {
    let output = run_cli(&["--cache", "."]);
    assert!(output.status.success());
}

#[test]
fn test_cli_cache_short_flag() {
    let output = run_cli(&["-c", "."]);
    assert!(output.status.success());
}

// ============================================================================
// MULTIPLE FLAGS COMBINATION TESTS
// ============================================================================

#[test]
fn test_cli_verbose_json_timeout() {
    let output = run_cli(&["--verbose", "--format", "json", "--timeout", "60", "."]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    // Should contain JSON output
    assert!(stdout.contains("{") || stdout.contains("ecosystems"));
}

#[test]
fn test_cli_cache_verbose_format() {
    let output = run_cli(&["--cache", "-v", "-f", "json", "."]);
    assert!(output.status.success());
}

#[test]
fn test_cli_all_flags_combined() {
    let output = run_cli(&[
        "--verbose",
        "--format",
        "json",
        "--cache",
        "--timeout",
        "30",
        ".",
    ]);
    assert!(output.status.success());
}

// ============================================================================
// OUTPUT VALIDATION TESTS
// ============================================================================

#[test]
fn test_cli_json_output_structure() {
    let output = run_cli(&["--format", "json", "."]);
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);

    // Extract JSON from output (skip logs)
    if let Some(json_start) = stdout.find('{') {
        let json_part = &stdout[json_start..];
        let json: serde_json::Value = serde_json::from_str(json_part)
            .expect("Output should be valid JSON");

        // Verify structure
        assert!(json.get("path").is_some(), "Should have 'path' field");
        assert!(json.get("ecosystems").is_some(), "Should have 'ecosystems' field");
        assert!(json.get("detected_at").is_some(), "Should have 'detected_at' field");

        // Ecosystems should be array
        let ecosystems = json.get("ecosystems").unwrap();
        assert!(ecosystems.is_array(), "Ecosystems should be an array");
    }
}

#[test]
fn test_cli_output_to_stdout() {
    let output = run_cli(&["--format", "json", "."]);
    assert!(output.status.success());
    // Main output goes to stdout
    assert!(!output.stdout.is_empty(), "Should output to stdout");
}

#[test]
fn test_cli_logs_to_stderr() {
    let output = run_cli(&["--verbose", "."]);
    assert!(output.status.success());
    // Logs should go to stderr
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.is_empty(),
        "Verbose logs should go to stderr"
    );
}

// ============================================================================
// INVALID ARGUMENTS TESTS
// ============================================================================

#[test]
fn test_cli_invalid_format() {
    let output = run_cli(&["--format", "invalid", "."]);
    assert!(!output.status.success());
}

#[test]
fn test_cli_invalid_timeout_string() {
    let output = run_cli(&["--timeout", "not_a_number", "."]);
    assert!(!output.status.success());
}

#[test]
fn test_cli_missing_format_value() {
    let output = run_cli(&["--format", "."]);
    assert!(!output.status.success());
}

#[test]
fn test_cli_missing_timeout_value() {
    let output = run_cli(&["--timeout", "."]);
    assert!(!output.status.success());
}
