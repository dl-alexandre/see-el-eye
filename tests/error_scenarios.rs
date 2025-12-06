/// Tests for error scenarios and edge cases
use see_el_eye::{
    introspect::PluginIntrospector,
    plugin::{DetectionRules, Intent, ParseStrategy, Plugin},
    schema::IntrospectionStatus,
    subprocess::SubprocessRunner,
};
use std::collections::HashMap;

// ============================================================================
// SUBPROCESS ERROR SCENARIOS
// ============================================================================

#[test]
fn test_subprocess_command_not_found() {
    let runner = SubprocessRunner::new(5);
    let result = runner.execute_with_timeout("nonexistent-command-xyz", &[], 5);
    assert!(result.is_err());
}

#[test]
fn test_subprocess_non_zero_exit_code() {
    let runner = SubprocessRunner::new(5);
    // 'false' command exits with code 1
    let result = runner.execute_with_timeout("false", &[], 5);
    assert!(result.is_ok());
    let output = result.unwrap();
    assert_ne!(output.status.code().unwrap_or(0), 0);
}

#[test]
fn test_subprocess_stderr_captured() {
    let runner = SubprocessRunner::new(5);
    // stderr output should be captured
    let result = runner.execute_with_timeout("sh", &["-c", "echo error >&2"], 5);
    assert!(result.is_ok());
    let output = result.unwrap();
    // Check that we got output (stderr is typically captured)
    assert!(!output.stderr.is_empty());
}

#[test]
fn test_subprocess_large_output() {
    let runner = SubprocessRunner::new(5);
    // Generate large output
    let result = runner.execute_with_timeout(
        "sh",
        &["-c", "for i in {1..1000}; do echo 'line'; done"],
        5,
    );
    assert!(result.is_ok());
    let output = result.unwrap();
    assert!(!output.stdout.is_empty());
}

// ============================================================================
// PLUGIN INTROSPECTION ERROR SCENARIOS
// ============================================================================

#[test]
fn test_introspect_missing_tool() {
    let introspector = PluginIntrospector::new(5);

    let mut intents = HashMap::new();
    intents.insert(
        "introspect".to_string(),
        Intent {
            command: vec!["nonexistent-tool-xyz".to_string()],
            description: None,
            parse: ParseStrategy::Json,
            timeout_seconds: Some(5),
            env: None,
        },
    );

    let plugin = Plugin {
        id: "test".to_string(),
        name: "Test".to_string(),
        language: "Test".to_string(),
        detection: DetectionRules {
            files: vec!["test.txt".to_string()],
            patterns: None,
        },
        intents,
    };

    let result = introspector.introspect_plugin(&plugin);
    assert!(result.is_err());
    assert!(result.unwrap_err().to_string().contains("Failed to execute"));
}

#[test]
fn test_introspect_invalid_json_output() {
    let introspector = PluginIntrospector::new(5);

    let mut intents = HashMap::new();
    intents.insert(
        "introspect".to_string(),
        Intent {
            command: vec!["echo".to_string(), "invalid json".to_string()],
            description: None,
            parse: ParseStrategy::Json,
            timeout_seconds: Some(5),
            env: None,
        },
    );

    let plugin = Plugin {
        id: "test".to_string(),
        name: "Test".to_string(),
        language: "Test".to_string(),
        detection: DetectionRules {
            files: vec!["test.txt".to_string()],
            patterns: None,
        },
        intents,
    };

    let result = introspector.introspect_plugin(&plugin);
    // Should succeed but return raw output on JSON parse failure
    assert!(result.is_ok());
    let value = result.unwrap();
    assert!(value.is_object());
    // Should have plugin_id and raw_output fields
    assert!(value.get("plugin_id").is_some());
    assert!(value.get("raw_output").is_some());
}

#[test]
fn test_introspect_lines_parsing() {
    let introspector = PluginIntrospector::new(5);

    let mut intents = HashMap::new();
    intents.insert(
        "introspect".to_string(),
        Intent {
            command: vec!["echo".to_string(), "line1\nline2\nline3".to_string()],
            description: None,
            parse: ParseStrategy::Lines,
            timeout_seconds: Some(5),
            env: None,
        },
    );

    let plugin = Plugin {
        id: "test".to_string(),
        name: "Test".to_string(),
        language: "Test".to_string(),
        detection: DetectionRules {
            files: vec!["test.txt".to_string()],
            patterns: None,
        },
        intents,
    };

    let result = introspector.introspect_plugin(&plugin);
    assert!(result.is_ok());
    let value = result.unwrap();
    assert!(value.is_object());
    assert!(value.get("lines").is_some());

    let lines = value.get("lines").unwrap();
    assert!(lines.is_array());
    // Should have 3 lines
    let arr = lines.as_array().unwrap();
    assert_eq!(arr.len(), 3);
}

#[test]
fn test_introspect_none_parsing() {
    let introspector = PluginIntrospector::new(5);

    let mut intents = HashMap::new();
    intents.insert(
        "introspect".to_string(),
        Intent {
            command: vec!["true".to_string()],
            description: None,
            parse: ParseStrategy::None,
            timeout_seconds: Some(5),
            env: None,
        },
    );

    let plugin = Plugin {
        id: "test".to_string(),
        name: "Test".to_string(),
        language: "Test".to_string(),
        detection: DetectionRules {
            files: vec!["test.txt".to_string()],
            patterns: None,
        },
        intents,
    };

    let result = introspector.introspect_plugin(&plugin);
    assert!(result.is_ok());
    let value = result.unwrap();
    assert!(value.is_object());
    assert!(value.get("exit_code").is_some());
}

// ============================================================================
// PLUGIN VALIDATION ERRORS
// ============================================================================

#[test]
fn test_invalid_plugin_empty_command() {
    let mut intents = HashMap::new();
    intents.insert(
        "introspect".to_string(),
        Intent {
            command: vec![],
            description: None,
            parse: ParseStrategy::Json,
            timeout_seconds: None,
            env: None,
        },
    );

    let plugin = Plugin {
        id: "test".to_string(),
        name: "Test".to_string(),
        language: "Test".to_string(),
        detection: DetectionRules {
            files: vec!["test.txt".to_string()],
            patterns: None,
        },
        intents,
    };

    let result = plugin.validate();
    assert!(result.is_err());
}

#[test]
fn test_intent_with_environment_variables() {
    let mut env = HashMap::new();
    env.insert("CUSTOM_VAR".to_string(), "custom_value".to_string());
    env.insert("RUST_BACKTRACE".to_string(), "1".to_string());

    let intent = Intent {
        command: vec!["echo".to_string(), "test".to_string()],
        description: Some("Test with env".to_string()),
        parse: ParseStrategy::None,
        timeout_seconds: Some(10),
        env: Some(env),
    };

    assert!(intent.validate().is_ok());
    assert!(intent.env.is_some());
    let env_vars = intent.env.unwrap();
    assert_eq!(env_vars.len(), 2);
    assert_eq!(env_vars.get("CUSTOM_VAR"), Some(&"custom_value".to_string()));
}

#[test]
fn test_intent_per_command_timeout() {
    let intent_with_timeout = Intent {
        command: vec!["sleep".to_string(), "100".to_string()],
        description: None,
        parse: ParseStrategy::None,
        timeout_seconds: Some(2),
        env: None,
    };

    assert_eq!(intent_with_timeout.timeout_seconds, Some(2));
    assert!(intent_with_timeout.validate().is_ok());
}

// ============================================================================
// DETECTION RULES VALIDATION
// ============================================================================

#[test]
fn test_detection_rules_with_patterns() {
    let rules = DetectionRules {
        files: vec!["Cargo.toml".to_string()],
        patterns: Some(vec!["*.rs".to_string(), "*.toml".to_string()]),
    };

    assert!(rules.validate().is_ok());
    assert!(rules.patterns.is_some());
    assert_eq!(rules.patterns.unwrap().len(), 2);
}

#[test]
fn test_detection_rules_empty_patterns() {
    let rules = DetectionRules {
        files: vec!["Cargo.toml".to_string()],
        patterns: Some(vec![]),
    };

    // Empty patterns list is allowed (patterns are optional)
    assert!(rules.validate().is_ok());
}

#[test]
fn test_detection_rules_invalid_empty_files() {
    let rules = DetectionRules {
        files: vec![],
        patterns: None,
    };

    assert!(rules.validate().is_err());
}

#[test]
fn test_detection_rules_invalid_empty_file_entry() {
    let rules = DetectionRules {
        files: vec!["Cargo.toml".to_string(), "".to_string()],
        patterns: None,
    };

    assert!(rules.validate().is_err());
}

// ============================================================================
// PLUGIN MULTIPLE INTENTS
// ============================================================================

#[test]
fn test_plugin_with_env_variables_and_timeout() {
    let mut intents = HashMap::new();

    // Introspect intent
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

    // Build intent with env vars
    let mut build_env = HashMap::new();
    build_env.insert("CARGO_BUILD_JOBS".to_string(), "4".to_string());

    intents.insert(
        "build".to_string(),
        Intent {
            command: vec!["cargo".to_string(), "build".to_string()],
            description: Some("Build project".to_string()),
            parse: ParseStrategy::None,
            timeout_seconds: Some(300),
            env: Some(build_env),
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

    // Verify build intent has env vars
    let build_intent = plugin.intents.get("build").unwrap();
    assert!(build_intent.env.is_some());
}

// ============================================================================
// INTROSPECTION STATUS TRACKING
// ============================================================================

#[test]
fn test_introspection_status_values() {
    // Verify all status variants exist and can be used
    let statuses = vec![
        IntrospectionStatus::Complete,
        IntrospectionStatus::Partial,
        IntrospectionStatus::Pending,
        IntrospectionStatus::Failed,
    ];

    assert_eq!(statuses.len(), 4);

    // Verify serialization
    for status in statuses {
        let serialized = serde_json::to_string(&status).expect("Serialization failed");
        let _deserialized: IntrospectionStatus =
            serde_json::from_str(&serialized).expect("Deserialization failed");
    }
}

// ============================================================================
// EDGE CASES FOR COMMAND EXECUTION
// ============================================================================

#[test]
fn test_subprocess_empty_arguments() {
    let runner = SubprocessRunner::new(5);
    let result = runner.execute_with_timeout("echo", &[], 5);
    assert!(result.is_ok());
}

#[test]
fn test_subprocess_special_characters_in_args() {
    let runner = SubprocessRunner::new(5);
    let result = runner.execute_with_timeout("echo", &["hello world", "special!@#$%"], 5);
    assert!(result.is_ok());
    let output = result.unwrap();
    assert!(!output.stdout.is_empty());
}

#[test]
fn test_subprocess_timeout_with_long_running_command() {
    let runner = SubprocessRunner::new(1); // 1 second timeout
    let result = runner.execute_with_timeout("sleep", &["10"], 1);
    assert!(result.is_err());
    let err_msg = result.unwrap_err().to_string();
    assert!(err_msg.contains("timed out") || err_msg.contains("timeout"));
}

#[test]
fn test_intent_with_all_fields_populated() {
    let mut env = HashMap::new();
    env.insert("VAR1".to_string(), "value1".to_string());

    let intent = Intent {
        command: vec!["cargo".to_string(), "metadata".to_string()],
        description: Some("Complete intent example".to_string()),
        parse: ParseStrategy::Json,
        timeout_seconds: Some(60),
        env: Some(env),
    };

    assert!(intent.validate().is_ok());
    assert_eq!(intent.command.len(), 2);
    assert_eq!(intent.timeout_seconds, Some(60));
    assert!(intent.description.is_some());
    assert!(intent.env.is_some());
}
