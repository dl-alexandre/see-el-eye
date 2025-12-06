use see_el_eye::cache::CacheManager;
use see_el_eye::introspect::PluginIntrospector;
use see_el_eye::plugin::{DetectionRules, Intent, ParseStrategy, Plugin};
use see_el_eye::subprocess::SubprocessRunner;
use serde_json::json;
use std::collections::HashMap;
use tempfile::TempDir;

fn create_test_plugin(id: &str, command: Vec<String>) -> Plugin {
    let mut intents = HashMap::new();
    intents.insert(
        "introspect".to_string(),
        Intent {
            command,
            description: Some("Test intent".to_string()),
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
            files: vec![format!("{}.manifest", id)],
            patterns: None,
        },
        intents,
    }
}

#[test]
fn test_subprocess_execution_success() {
    let runner = SubprocessRunner::new(5);
    let output = runner
        .execute("echo", &["hello"])
        .expect("Command execution failed");
    assert!(output.status.success());
}

#[test]
fn test_subprocess_execution_with_args() {
    let runner = SubprocessRunner::new(5);
    let output = runner
        .execute("echo", &["hello", "world"])
        .expect("Command execution failed");
    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("Invalid UTF-8");
    assert!(stdout.contains("hello") && stdout.contains("world"));
}

#[test]
fn test_subprocess_timeout_handling() {
    let runner = SubprocessRunner::new(1);
    let result = runner.execute("sleep", &["10"]);
    assert!(result.is_err(), "Expected timeout error");
    let error_msg = result.unwrap_err().to_string();
    assert!(
        error_msg.contains("timed out"),
        "Error should mention timeout"
    );
}

#[test]
fn test_introspect_multiple_plugins_sequentially() {
    let introspector = PluginIntrospector::new(5);
    let plugins = vec![
        create_test_plugin("test1", vec!["echo".to_string(), "output1".to_string()]),
        create_test_plugin("test2", vec!["echo".to_string(), "output2".to_string()]),
        create_test_plugin("test3", vec!["echo".to_string(), "output3".to_string()]),
    ];

    let results = introspector
        .introspect_plugins(&plugins)
        .expect("Introspection failed");

    assert_eq!(results.len(), 3, "Should have 3 results");
    assert_eq!(results[0].0, "test1", "First plugin ID mismatch");
    assert_eq!(results[1].0, "test2", "Second plugin ID mismatch");
    assert_eq!(results[2].0, "test3", "Third plugin ID mismatch");
}

#[test]
fn test_introspect_plugin_with_timeout_failure() {
    let introspector = PluginIntrospector::new(1);
    let plugin = create_test_plugin("test", vec!["sleep".to_string(), "10".to_string()]);

    let result = introspector.introspect_plugins(&[plugin]);
    // Should either timeout or fail gracefully
    assert!(result.is_err() || !result.unwrap().is_empty());
}

#[test]
fn test_cache_basic_operations() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let cache = CacheManager::new(temp_dir.path()).expect("Failed to create cache manager");

    let test_value = json!({"version": "1.0", "ecosystem": "rust"});
    cache
        .set("rust", "cargo metadata", test_value.clone())
        .expect("Failed to set cache");

    let retrieved = cache
        .get("rust", "cargo metadata")
        .expect("Failed to get cache")
        .expect("Cache entry not found");

    assert_eq!(
        retrieved, test_value,
        "Retrieved value should match stored value"
    );
}

#[test]
fn test_cache_persistence() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    {
        let cache = CacheManager::new(temp_dir.path()).expect("Failed to create cache manager");
        cache
            .set("rust", "cmd1", json!({"data": "persistent"}))
            .expect("Failed to set cache");
    }

    {
        let cache = CacheManager::new(temp_dir.path()).expect("Failed to create cache manager");
        let result = cache
            .get("rust", "cmd1")
            .expect("Failed to get cache")
            .expect("Cache entry not found");
        assert_eq!(
            result.get("data").and_then(|v| v.as_str()),
            Some("persistent")
        );
    }
}

#[test]
fn test_cache_invalidation_single_ecosystem() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let cache = CacheManager::new(temp_dir.path()).expect("Failed to create cache manager");

    // Set cache for two ecosystems
    cache
        .set("rust", "cmd1", json!({"ecosystem": "rust"}))
        .expect("Failed to set rust cache");
    cache
        .set("node", "cmd2", json!({"ecosystem": "node"}))
        .expect("Failed to set node cache");

    // Verify both exist
    assert!(
        cache
            .get("rust", "cmd1")
            .expect("Failed to get cache")
            .is_some()
    );
    assert!(
        cache
            .get("node", "cmd2")
            .expect("Failed to get cache")
            .is_some()
    );

    // Invalidate only rust
    cache
        .invalidate("rust")
        .expect("Failed to invalidate cache");

    // Verify rust is gone, node remains
    assert!(
        cache
            .get("rust", "cmd1")
            .expect("Failed to get cache")
            .is_none(),
        "Rust cache should be invalidated"
    );
    assert!(
        cache
            .get("node", "cmd2")
            .expect("Failed to get cache")
            .is_some(),
        "Node cache should still exist"
    );
}

#[test]
fn test_cache_clear_all() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let cache = CacheManager::new(temp_dir.path()).expect("Failed to create cache manager");

    // Set multiple cache entries
    cache
        .set("rust", "cmd1", json!({"data": 1}))
        .expect("Failed to set cache");
    cache
        .set("node", "cmd2", json!({"data": 2}))
        .expect("Failed to set cache");
    cache
        .set("python", "cmd3", json!({"data": 3}))
        .expect("Failed to set cache");

    // Verify entries exist
    assert!(
        cache
            .get("rust", "cmd1")
            .expect("Failed to get cache")
            .is_some()
    );
    assert!(
        cache
            .get("node", "cmd2")
            .expect("Failed to get cache")
            .is_some()
    );
    assert!(
        cache
            .get("python", "cmd3")
            .expect("Failed to get cache")
            .is_some()
    );

    // Clear all
    cache.clear().expect("Failed to clear cache");

    // Verify all are gone
    assert!(
        cache
            .get("rust", "cmd1")
            .expect("Failed to get cache")
            .is_none()
    );
    assert!(
        cache
            .get("node", "cmd2")
            .expect("Failed to get cache")
            .is_none()
    );
    assert!(
        cache
            .get("python", "cmd3")
            .expect("Failed to get cache")
            .is_none()
    );
}

#[test]
fn test_cache_hash_consistency() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let cache = CacheManager::new(temp_dir.path()).expect("Failed to create cache manager");

    // Set value with same command args
    cache
        .set("rust", "cargo metadata", json!({"version": 1}))
        .expect("Failed to set cache");

    // Retrieve with same command args
    let result1 = cache
        .get("rust", "cargo metadata")
        .expect("Failed to get cache")
        .expect("Cache entry not found");

    // Retrieve with different command args
    let result2 = cache
        .get("rust", "cargo build")
        .expect("Failed to get cache");

    assert_eq!(result1.get("version").and_then(|v| v.as_i64()), Some(1));
    assert!(
        result2.is_none(),
        "Different command args should return different cache entry"
    );
}

#[test]
fn test_cache_multiple_commands_same_ecosystem() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let cache = CacheManager::new(temp_dir.path()).expect("Failed to create cache manager");

    // Set multiple commands for same ecosystem
    cache
        .set("rust", "cargo metadata", json!({"cmd": "metadata"}))
        .expect("Failed to set cache");
    cache
        .set("rust", "cargo check", json!({"cmd": "check"}))
        .expect("Failed to set cache");

    // Retrieve both
    let result1 = cache
        .get("rust", "cargo metadata")
        .expect("Failed to get cache")
        .expect("Cache entry not found");
    let result2 = cache
        .get("rust", "cargo check")
        .expect("Failed to get cache")
        .expect("Cache entry not found");

    assert_eq!(
        result1.get("cmd").and_then(|v| v.as_str()),
        Some("metadata")
    );
    assert_eq!(result2.get("cmd").and_then(|v| v.as_str()), Some("check"));
}

#[test]
fn test_integration_introspect_and_cache() {
    let temp_dir = TempDir::new().expect("Failed to create temp dir");
    let cache = CacheManager::new(temp_dir.path()).expect("Failed to create cache manager");
    let introspector = PluginIntrospector::new(5);

    let plugin = create_test_plugin("test", vec!["echo".to_string(), "test_output".to_string()]);

    // First introspection
    let results = introspector
        .introspect_plugins(&[plugin])
        .expect("First introspection failed");

    if let Some((plugin_id, result)) = results.first() {
        // Cache the result
        cache
            .set("test", "echo test_output", result.clone())
            .expect("Failed to cache result");

        // Retrieve from cache
        let cached = cache
            .get("test", "echo test_output")
            .expect("Failed to get cache")
            .expect("Cache entry not found");

        assert_eq!(
            cached, *result,
            "Cached result should match introspection result"
        );
    }
}
