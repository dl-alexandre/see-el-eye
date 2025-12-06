use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Project metadata collected from the filesystem
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectMetadata {
    pub path: PathBuf,
    pub ecosystems: Vec<EcosystemMetadata>,
    pub detected_at: String,
}

/// Metadata for a detected ecosystem
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EcosystemMetadata {
    pub name: String,
    pub status: IntrospectionStatus,
    pub manifests: Vec<PathBuf>,
    pub manifest_count: usize,
    pub properties: HashMap<String, serde_json::Value>,
}

/// Status of introspection for an ecosystem
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum IntrospectionStatus {
    /// Successfully introspected and collected metadata
    Complete,
    /// Partial or incomplete introspection
    Partial,
    /// No introspection performed yet
    Pending,
    /// Introspection failed
    Failed,
}

/// Serializable manifest pattern for schema
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestPattern {
    pub glob: String,
    pub ecosystem: String,
}

/// Detection trace entry for explain mode
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectionTrace {
    pub detector: String,
    pub status: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub files_found: Vec<String>,
    pub confidence: f64,
    pub reason: String,
}

/// Explain mode output structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExplainOutput {
    pub command: String,
    pub version: String,
    pub plugins_loaded: Vec<String>,
    pub cache_status: String,
    pub detection_trace: Vec<DetectionTrace>,
}
