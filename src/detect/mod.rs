use crate::plugin::Plugin;
use crate::schema::{EcosystemMetadata, IntrospectionStatus, ProjectMetadata};
use ignore::WalkBuilder;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub struct Detector {
    root_path: PathBuf,
}

impl Detector {
    pub fn new(path: impl AsRef<Path>) -> Self {
        Self {
            root_path: path.as_ref().to_path_buf(),
        }
    }

    /// Detect all ecosystems in the project by walking the filesystem
    /// Uses hardcoded manifest mappings when no plugins are provided
    pub fn detect(&self) -> Result<ProjectMetadata, Box<dyn std::error::Error>> {
        let mut ecosystems: HashMap<String, Vec<PathBuf>> = HashMap::new();

        // Use ignore crate for efficient filesystem walking with .gitignore support
        let walker = WalkBuilder::new(&self.root_path)
            .standard_filters(true)
            .build();

        for entry in walker {
            let entry = entry?;
            let path = entry.path();
            
            if self.should_ignore_path(path) {
                continue;
            }
            
            let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");

            // Check if filename matches any known manifest
            if let Some(ecosystem) = self.match_manifest(file_name) {
                ecosystems
                    .entry(ecosystem.to_string())
                    .or_default()
                    .push(path.to_path_buf());
            }
        }

        // Convert to EcosystemMetadata
        let ecosystem_list: Vec<EcosystemMetadata> = ecosystems
            .into_iter()
            .map(|(name, manifests)| {
                let count = manifests.len();
                EcosystemMetadata {
                    name,
                    status: IntrospectionStatus::Partial,
                    manifests,
                    manifest_count: count,
                    properties: HashMap::new(),
                }
            })
            .collect();

        let now = chrono::Local::now().to_rfc3339();
        Ok(ProjectMetadata {
            path: self.root_path.clone(),
            ecosystems: ecosystem_list,
            detected_at: now,
        })
    }

    /// Detect ecosystems using provided plugins
    pub fn detect_with_plugins(
        &self,
        plugins: &[Plugin],
    ) -> Result<ProjectMetadata, Box<dyn std::error::Error>> {
        let mut ecosystems: HashMap<String, Vec<PathBuf>> = HashMap::new();

        // Use ignore crate for efficient filesystem walking with .gitignore support
        let walker = WalkBuilder::new(&self.root_path)
            .standard_filters(true)
            .build();

        // Build a fast lookup set for all manifest files to check
        let all_manifests: std::collections::HashSet<String> = plugins
            .iter()
            .flat_map(|p| p.detection.files.iter().cloned())
            .collect();

        for entry in walker {
            let entry = entry?;
            let path = entry.path();
            
            if self.should_ignore_path(path) {
                continue;
            }
            
            let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");

            // Fast path: only check if file is in our manifest set
            if !all_manifests.contains(file_name) {
                continue;
            }

            // Check against all plugin detection rules
            for plugin in plugins {
                if plugin.detection.files.contains(&file_name.to_string()) {
                    ecosystems
                        .entry(plugin.language.clone())
                        .or_default()
                        .push(path.to_path_buf());
                    break; // Match first plugin, don't try others for this file
                }
            }
        }

        // Convert to EcosystemMetadata
        let ecosystem_list: Vec<EcosystemMetadata> = ecosystems
            .into_iter()
            .map(|(name, manifests)| {
                let count = manifests.len();
                EcosystemMetadata {
                    name,
                    status: IntrospectionStatus::Partial,
                    manifests,
                    manifest_count: count,
                    properties: HashMap::new(),
                }
            })
            .collect();

        let now = chrono::Local::now().to_rfc3339();
        Ok(ProjectMetadata {
            path: self.root_path.clone(),
            ecosystems: ecosystem_list,
            detected_at: now,
        })
    }

    /// Check if a path should be ignored (e.g., test directories)
    /// Only ignores test directories within the scanned root, not the root itself
    fn should_ignore_path(&self, path: &Path) -> bool {
        if let Ok(relative) = path.strip_prefix(&self.root_path) {
            relative.components().any(|component| {
                if let std::path::Component::Normal(name) = component {
                    let name_str = name.to_string_lossy();
                    name_str == "tests" || name_str == "test" || name_str == "__tests__" || name_str == "__test__"
                } else {
                    false
                }
            })
        } else {
            false
        }
    }

    /// Match a filename to an ecosystem using hardcoded mappings
    /// This is the fallback when plugins aren't provided
    fn match_manifest(&self, file_name: &str) -> Option<&'static str> {
        match file_name {
            "package.json" => Some("JavaScript"),
            "Cargo.toml" | "Cargo.lock" => Some("Rust"),
            "go.mod" | "go.sum" => Some("Go"),
            "pom.xml" | "build.gradle" => Some("Java"),
            "pyproject.toml" | "setup.py" | "requirements.txt" => Some("Python"),
            "Gemfile" => Some("Ruby"),
            "composer.json" => Some("PHP"),
            "pubspec.yaml" => Some("Dart"),
            "Package.swift" => Some("Swift"),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin::{DetectionRules, Intent, ParseStrategy};
    use std::collections::HashMap;
    use std::fs;
    use std::path::Path;

    fn create_test_manifest(dir: &Path, name: &str) -> std::io::Result<()> {
        fs::write(dir.join(name), "test content")
    }

    fn create_test_plugin(id: &str, language: &str, files: Vec<&str>) -> Plugin {
        let mut intents = HashMap::new();
        intents.insert(
            "introspect".to_string(),
            Intent {
                command: vec!["test".to_string()],
                description: None,
                parse: ParseStrategy::None,
                timeout_seconds: None,
                env: None,
            },
        );

        Plugin {
            id: id.to_string(),
            name: id.to_string(),
            language: language.to_string(),
            detection: DetectionRules {
                files: files.iter().map(|s| s.to_string()).collect(),
                patterns: None,
            },
            intents,
        }
    }

    #[test]
    fn test_detect_single_ecosystem() -> std::io::Result<()> {
        let temp_dir = tempfile::TempDir::new()?;
        create_test_manifest(temp_dir.path(), "package.json")?;

        let detector = Detector::new(temp_dir.path());
        let metadata = detector.detect().expect("detection failed");

        assert_eq!(metadata.ecosystems.len(), 1);
        assert_eq!(metadata.ecosystems[0].name, "JavaScript");
        assert_eq!(metadata.ecosystems[0].manifest_count, 1);

        Ok(())
    }

    #[test]
    fn test_detect_multiple_ecosystems() -> std::io::Result<()> {
        let temp_dir = tempfile::TempDir::new()?;
        create_test_manifest(temp_dir.path(), "package.json")?;
        create_test_manifest(temp_dir.path(), "Cargo.toml")?;
        create_test_manifest(temp_dir.path(), "go.mod")?;

        let detector = Detector::new(temp_dir.path());
        let metadata = detector.detect().expect("detection failed");

        assert_eq!(metadata.ecosystems.len(), 3);
        let ecosystem_names: std::collections::HashSet<_> = metadata
            .ecosystems
            .iter()
            .map(|e| e.name.as_str())
            .collect();
        assert!(ecosystem_names.contains("JavaScript"));
        assert!(ecosystem_names.contains("Rust"));
        assert!(ecosystem_names.contains("Go"));

        Ok(())
    }

    #[test]
    fn test_detect_empty_directory() -> std::io::Result<()> {
        let temp_dir = tempfile::TempDir::new()?;

        let detector = Detector::new(temp_dir.path());
        let metadata = detector.detect().expect("detection failed");

        assert_eq!(metadata.ecosystems.len(), 0);

        Ok(())
    }

    #[test]
    fn test_detect_nested_manifests() -> std::io::Result<()> {
        let temp_dir = tempfile::TempDir::new()?;
        let sub_dir = temp_dir.path().join("subproject");
        fs::create_dir(&sub_dir)?;

        create_test_manifest(temp_dir.path(), "package.json")?;
        create_test_manifest(&sub_dir, "package.json")?;

        let detector = Detector::new(temp_dir.path());
        let metadata = detector.detect().expect("detection failed");

        assert_eq!(metadata.ecosystems.len(), 1);
        assert_eq!(metadata.ecosystems[0].name, "JavaScript");
        assert_eq!(metadata.ecosystems[0].manifest_count, 2);

        Ok(())
    }

    #[test]
    fn test_detect_with_plugins() -> std::io::Result<()> {
        let temp_dir = tempfile::TempDir::new()?;
        create_test_manifest(temp_dir.path(), "Cargo.toml")?;
        create_test_manifest(temp_dir.path(), "package.json")?;

        let plugins = vec![
            create_test_plugin("rust", "Rust", vec!["Cargo.toml"]),
            create_test_plugin("node", "JavaScript", vec!["package.json"]),
        ];

        let detector = Detector::new(temp_dir.path());
        let metadata = detector
            .detect_with_plugins(&plugins)
            .expect("detection failed");

        assert_eq!(metadata.ecosystems.len(), 2);
        let ecosystem_names: std::collections::HashSet<_> = metadata
            .ecosystems
            .iter()
            .map(|e| e.name.as_str())
            .collect();
        assert!(ecosystem_names.contains("Rust"));
        assert!(ecosystem_names.contains("JavaScript"));

        Ok(())
    }
}
