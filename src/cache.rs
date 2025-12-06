use anyhow::{Result, anyhow};
use chrono;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

/// Cache manager for per-ecosystem hashes and introspection results
pub struct CacheManager {
    cache_dir: PathBuf,
    cache_file: PathBuf,
}

impl CacheManager {
    /// Create a new cache manager pointing to .cli/cache.json
    pub fn new(cache_dir: &Path) -> Result<Self> {
        let cache_path = cache_dir.join("cache.json");
        Ok(CacheManager {
            cache_dir: cache_dir.to_path_buf(),
            cache_file: cache_path,
        })
    }

    /// Compute SHA256 hash of input string
    fn compute_hash(input: &str) -> String {
        let mut hasher = Sha256::new();
        hasher.update(input.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    /// Load cache from disk
    pub fn load(&self) -> Result<Value> {
        if self.cache_file.exists() {
            let content = fs::read_to_string(&self.cache_file)
                .map_err(|e| anyhow!("Failed to read cache file: {}", e))?;
            serde_json::from_str(&content).map_err(|e| anyhow!("Failed to parse cache JSON: {}", e))
        } else {
            Ok(json!({"ecosystems": {}}))
        }
    }

    /// Save cache to disk
    pub fn save(&self, cache: &Value) -> Result<()> {
        fs::create_dir_all(&self.cache_dir)
            .map_err(|e| anyhow!("Failed to create cache directory: {}", e))?;

        let json_str = serde_json::to_string_pretty(cache)
            .map_err(|e| anyhow!("Failed to serialize cache: {}", e))?;

        fs::write(&self.cache_file, json_str)
            .map_err(|e| anyhow!("Failed to write cache file: {}", e))
    }

    /// Get cached result for an ecosystem
    pub fn get(&self, ecosystem: &str, command_args: &str) -> Result<Option<Value>> {
        let cache = self.load()?;
        let hash = Self::compute_hash(command_args);

        let result = cache
            .get("ecosystems")
            .and_then(|ecosystems| ecosystems.get(ecosystem))
            .and_then(|eco_cache| eco_cache.get(&hash))
            .cloned();

        Ok(result)
    }

    /// Set cache for an ecosystem
    pub fn set(&self, ecosystem: &str, command_args: &str, result: Value) -> Result<()> {
        let mut cache = self.load()?;
        let hash = Self::compute_hash(command_args);

        cache
            .get_mut("ecosystems")
            .map(|ecosystems| {
                if !ecosystems.is_object() {
                    *ecosystems = json!({});
                }
                ecosystems
            })
            .ok_or_else(|| anyhow!("Invalid cache structure"))?;

        let ecosystems = cache
            .get_mut("ecosystems")
            .and_then(|e| e.as_object_mut())
            .ok_or_else(|| anyhow!("Failed to get ecosystems object"))?;

        if !ecosystems.contains_key(ecosystem) {
            ecosystems.insert(ecosystem.to_string(), json!({}));
        }

        if let Some(eco_cache) = ecosystems
            .get_mut(ecosystem)
            .and_then(|v| v.as_object_mut())
        {
            let mut entry = result;
            if let Some(obj) = entry.as_object_mut() {
                obj.insert("_cached_at".to_string(), json!(chrono::Utc::now().to_rfc3339()));
            }
            eco_cache.insert(hash, entry);
        }

        self.save(&cache)
    }

    /// Invalidate cache for an ecosystem
    pub fn invalidate(&self, ecosystem: &str) -> Result<()> {
        let mut cache = self.load()?;

        if let Some(ecosystems) = cache.get_mut("ecosystems").and_then(|e| e.as_object_mut()) {
            ecosystems.remove(ecosystem);
        }

        self.save(&cache)
    }

    /// Invalidate all cache
    pub fn clear(&self) -> Result<()> {
        self.save(&json!({"ecosystems": {}}))
    }

    /// Get cache statistics
    pub fn stats(&self) -> Result<CacheStats> {
        let cache = self.load()?;
        let ecosystems = cache.get("ecosystems")
            .and_then(|e| e.as_object());

        let mut total_entries = 0;
        let mut ecosystem_counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        let mut total_size = 0;
        let ecosystems_count = ecosystems.map(|e| e.len()).unwrap_or(0);

        if let Some(ecosystems_obj) = ecosystems {
            for (ecosystem, eco_cache) in ecosystems_obj {
                if let Some(entries) = eco_cache.as_object() {
                    let count = entries.len();
                    total_entries += count;
                    ecosystem_counts.insert(ecosystem.clone(), count);
                    
                    let entry_size: usize = entries.values()
                        .map(|v| serde_json::to_string(v).map(|s| s.len()).unwrap_or(0))
                        .sum();
                    total_size += entry_size;
                }
            }
        }

        let cache_file_size = if self.cache_file.exists() {
            fs::metadata(&self.cache_file)
                .map(|m| m.len() as usize)
                .unwrap_or(0)
        } else {
            0
        };

        Ok(CacheStats {
            total_entries,
            ecosystem_counts,
            total_size,
            cache_file_size,
            ecosystems_count,
        })
    }

    /// Inspect cache entries for one or all ecosystems
    pub fn inspect(&self, ecosystem_filter: Option<&str>) -> Result<Value> {
        let cache = self.load()?;
        let ecosystems = cache.get("ecosystems")
            .and_then(|e| e.as_object())
            .cloned()
            .unwrap_or_else(|| serde_json::Map::new());

        if let Some(filter) = ecosystem_filter {
            let filtered: serde_json::Map<String, Value> = ecosystems
                .into_iter()
                .filter(|(name, _)| name.eq_ignore_ascii_case(filter))
                .collect();
            Ok(json!({"ecosystems": filtered}))
        } else {
            Ok(json!({"ecosystems": ecosystems}))
        }
    }

    /// Prune cache entries older than specified days
    pub fn prune(&self, older_than_days: Option<u64>) -> Result<PruneResult> {
        let mut cache = self.load()?;
        let ecosystems = cache.get_mut("ecosystems")
            .and_then(|e| e.as_object_mut())
            .ok_or_else(|| anyhow!("Invalid cache structure"))?;

        let mut pruned_count = 0;
        let mut pruned_ecosystems: Vec<String> = Vec::new();

        if let Some(days) = older_than_days {
            let cutoff = chrono::Utc::now() - chrono::Duration::days(days as i64);
            
            let ecosystem_names: Vec<String> = ecosystems.keys().cloned().collect();
            for ecosystem_name in ecosystem_names {
                if let Some(eco_cache) = ecosystems.get_mut(&ecosystem_name)
                    .and_then(|v| v.as_object_mut()) {
                    let entry_keys: Vec<String> = eco_cache.keys().cloned().collect();
                    for key in entry_keys {
                        if let Some(entry) = eco_cache.get(&key) {
                            let should_prune = if let Some(timestamp_str) = entry.get("_cached_at")
                                .and_then(|v| v.as_str()) {
                                if let Ok(timestamp) = chrono::DateTime::parse_from_rfc3339(timestamp_str) {
                                    timestamp < cutoff
                                } else {
                                    true
                                }
                            } else {
                                true
                            };

                            if should_prune {
                                eco_cache.remove(&key);
                                pruned_count += 1;
                            }
                        }
                    }

                    if eco_cache.is_empty() {
                        ecosystems.remove(&ecosystem_name);
                        pruned_ecosystems.push(ecosystem_name);
                    }
                }
            }
        } else {
            let ecosystem_names: Vec<String> = ecosystems.keys().cloned().collect();
            for ecosystem_name in ecosystem_names {
                if let Some(eco_cache) = ecosystems.get(&ecosystem_name)
                    .and_then(|v| v.as_object()) {
                    pruned_count += eco_cache.len();
                }
                ecosystems.remove(&ecosystem_name);
                pruned_ecosystems.push(ecosystem_name);
            }
        }

        self.save(&cache)?;

        Ok(PruneResult {
            entries_removed: pruned_count,
            ecosystems_removed: pruned_ecosystems.len(),
            ecosystems: pruned_ecosystems,
        })
    }
}

#[derive(Debug, Clone)]
pub struct CacheStats {
    pub total_entries: usize,
    pub ecosystem_counts: std::collections::HashMap<String, usize>,
    pub total_size: usize,
    pub cache_file_size: usize,
    pub ecosystems_count: usize,
}

#[derive(Debug, Clone)]
pub struct PruneResult {
    pub entries_removed: usize,
    pub ecosystems_removed: usize,
    pub ecosystems: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_compute_hash() {
        let hash1 = CacheManager::compute_hash("test");
        let hash2 = CacheManager::compute_hash("test");
        assert_eq!(hash1, hash2);

        let hash3 = CacheManager::compute_hash("different");
        assert_ne!(hash1, hash3);
    }

    #[test]
    fn test_load_nonexistent_cache() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let cache = CacheManager::new(temp_dir.path()).expect("Failed to create cache manager");

        let loaded = cache.load().expect("Failed to load cache");
        assert!(loaded.get("ecosystems").is_some());
    }

    #[test]
    fn test_set_and_get_cache() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let cache = CacheManager::new(temp_dir.path()).expect("Failed to create cache manager");

        let test_value = json!({"version": "1.0"});
        cache
            .set("rust", "cargo metadata", test_value.clone())
            .expect("Failed to set cache");

        let retrieved = cache
            .get("rust", "cargo metadata")
            .expect("Failed to get cache")
            .expect("Cache entry not found");
        assert_eq!(retrieved, test_value);
    }

    #[test]
    fn test_cache_invalidation_single_ecosystem() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let cache = CacheManager::new(temp_dir.path()).expect("Failed to create cache manager");

        cache
            .set("rust", "cargo metadata", json!({"data": "rust"}))
            .expect("Failed to set rust cache");
        cache
            .set("node", "npm list", json!({"data": "node"}))
            .expect("Failed to set node cache");

        cache
            .invalidate("rust")
            .expect("Failed to invalidate cache");

        let rust_result = cache
            .get("rust", "cargo metadata")
            .expect("Failed to get cache");
        assert!(rust_result.is_none());

        let node_result = cache.get("node", "npm list").expect("Failed to get cache");
        assert!(node_result.is_some());
    }

    #[test]
    fn test_cache_clear() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let cache = CacheManager::new(temp_dir.path()).expect("Failed to create cache manager");

        cache
            .set("rust", "cmd1", json!({"data": 1}))
            .expect("Failed to set cache");
        cache
            .set("node", "cmd2", json!({"data": 2}))
            .expect("Failed to set cache");

        cache.clear().expect("Failed to clear cache");

        let rust_result = cache.get("rust", "cmd1").expect("Failed to get cache");
        let node_result = cache.get("node", "cmd2").expect("Failed to get cache");

        assert!(rust_result.is_none());
        assert!(node_result.is_none());
    }

    #[test]
    fn test_multiple_commands_same_ecosystem() {
        let temp_dir = TempDir::new().expect("Failed to create temp dir");
        let cache = CacheManager::new(temp_dir.path()).expect("Failed to create cache manager");

        cache
            .set("rust", "cmd1", json!({"result": 1}))
            .expect("Failed to set cache");
        cache
            .set("rust", "cmd2", json!({"result": 2}))
            .expect("Failed to set cache");

        let result1 = cache
            .get("rust", "cmd1")
            .expect("Failed to get cache")
            .expect("Cache entry not found");
        let result2 = cache
            .get("rust", "cmd2")
            .expect("Failed to get cache")
            .expect("Cache entry not found");

        assert_eq!(result1.get("result").and_then(|v| v.as_i64()), Some(1));
        assert_eq!(result2.get("result").and_then(|v| v.as_i64()), Some(2));
    }
}
