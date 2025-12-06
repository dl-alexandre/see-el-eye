/// Tests for JSON schema validation and data structure compliance
use see_el_eye::schema::{EcosystemMetadata, IntrospectionStatus, ProjectMetadata};
use std::collections::HashMap;
use std::path::PathBuf;

// ============================================================================
// PROJECT METADATA SERIALIZATION TESTS
// ============================================================================

#[test]
fn test_project_metadata_serialization() {
    let metadata = ProjectMetadata {
        path: PathBuf::from("/test/path"),
        ecosystems: vec![],
        detected_at: "2024-01-01T00:00:00Z".to_string(),
    };

    let json = serde_json::to_string(&metadata).expect("Serialization failed");
    let deserialized: ProjectMetadata =
        serde_json::from_str(&json).expect("Deserialization failed");

    assert_eq!(deserialized.path, metadata.path);
    assert_eq!(deserialized.detected_at, metadata.detected_at);
}

#[test]
fn test_ecosystem_metadata_serialization() {
    let mut properties = HashMap::new();
    properties.insert("key".to_string(), serde_json::json!("value"));

    let ecosystem = EcosystemMetadata {
        name: "Rust".to_string(),
        status: IntrospectionStatus::Complete,
        manifests: vec![PathBuf::from("Cargo.toml")],
        manifest_count: 1,
        properties,
    };

    let json = serde_json::to_string(&ecosystem).expect("Serialization failed");
    let deserialized: EcosystemMetadata =
        serde_json::from_str(&json).expect("Deserialization failed");

    assert_eq!(deserialized.name, ecosystem.name);
    assert_eq!(deserialized.status, ecosystem.status);
    assert_eq!(deserialized.manifest_count, 1);
}

#[test]
fn test_project_metadata_with_ecosystems() {
    let mut ecosystems = vec![];

    // Rust ecosystem
    ecosystems.push(EcosystemMetadata {
        name: "Rust".to_string(),
        status: IntrospectionStatus::Complete,
        manifests: vec![PathBuf::from("Cargo.toml")],
        manifest_count: 1,
        properties: HashMap::new(),
    });

    // JavaScript ecosystem
    ecosystems.push(EcosystemMetadata {
        name: "JavaScript".to_string(),
        status: IntrospectionStatus::Complete,
        manifests: vec![PathBuf::from("package.json")],
        manifest_count: 1,
        properties: HashMap::new(),
    });

    let metadata = ProjectMetadata {
        path: PathBuf::from("/test"),
        ecosystems,
        detected_at: "2024-01-01T00:00:00Z".to_string(),
    };

    let json = serde_json::to_value(&metadata).expect("Serialization failed");

    // Verify structure
    assert!(json.get("path").is_some());
    assert!(json.get("ecosystems").is_some());
    assert!(json.get("detected_at").is_some());

    let ecosystems_array = json.get("ecosystems").unwrap().as_array().unwrap();
    assert_eq!(ecosystems_array.len(), 2);

    // Verify first ecosystem
    let rust_eco = &ecosystems_array[0];
    assert_eq!(rust_eco.get("name").unwrap().as_str(), Some("Rust"));
    assert_eq!(
        rust_eco.get("status").unwrap().as_str(),
        Some("complete")
    );
    assert_eq!(rust_eco.get("manifest_count").unwrap().as_i64(), Some(1));
}

// ============================================================================
// INTROSPECTION STATUS SERIALIZATION TESTS
// ============================================================================

#[test]
fn test_status_complete_serialization() {
    let status = IntrospectionStatus::Complete;
    let json = serde_json::to_string(&status).expect("Serialization failed");
    assert_eq!(json, "\"complete\"");

    let deserialized: IntrospectionStatus =
        serde_json::from_str(&json).expect("Deserialization failed");
    assert_eq!(deserialized, IntrospectionStatus::Complete);
}

#[test]
fn test_status_partial_serialization() {
    let status = IntrospectionStatus::Partial;
    let json = serde_json::to_string(&status).expect("Serialization failed");
    assert_eq!(json, "\"partial\"");
}

#[test]
fn test_status_pending_serialization() {
    let status = IntrospectionStatus::Pending;
    let json = serde_json::to_string(&status).expect("Serialization failed");
    assert_eq!(json, "\"pending\"");
}

#[test]
fn test_status_failed_serialization() {
    let status = IntrospectionStatus::Failed;
    let json = serde_json::to_string(&status).expect("Serialization failed");
    assert_eq!(json, "\"failed\"");
}

// ============================================================================
// ECOSYSTEM PROPERTIES HANDLING TESTS
// ============================================================================

#[test]
fn test_ecosystem_with_complex_properties() {
    let mut properties = HashMap::new();

    // String property
    properties.insert(
        "version".to_string(),
        serde_json::json!("1.70.0"),
    );

    // Object property
    properties.insert(
        "metadata".to_string(),
        serde_json::json!({
            "type": "binary",
            "target": "x86_64-unknown-linux-gnu"
        }),
    );

    // Array property
    properties.insert(
        "dependencies".to_string(),
        serde_json::json!(["dep1", "dep2", "dep3"]),
    );

    let ecosystem = EcosystemMetadata {
        name: "Test".to_string(),
        status: IntrospectionStatus::Complete,
        manifests: vec![],
        manifest_count: 0,
        properties,
    };

    let json = serde_json::to_value(&ecosystem).expect("Serialization failed");
    let props = json.get("properties").unwrap();

    assert_eq!(props.get("version").unwrap().as_str(), Some("1.70.0"));
    assert!(props.get("metadata").unwrap().is_object());
    assert!(props.get("dependencies").unwrap().is_array());
}

#[test]
fn test_ecosystem_empty_properties() {
    let ecosystem = EcosystemMetadata {
        name: "Test".to_string(),
        status: IntrospectionStatus::Partial,
        manifests: vec![],
        manifest_count: 0,
        properties: HashMap::new(),
    };

    let json = serde_json::to_value(&ecosystem).expect("Serialization failed");
    let props = json.get("properties").unwrap();

    assert!(props.is_object());
    assert_eq!(props.as_object().unwrap().len(), 0);
}

// ============================================================================
// PATH SERIALIZATION TESTS
// ============================================================================

#[test]
fn test_path_serialization_unix() {
    let metadata = ProjectMetadata {
        path: PathBuf::from("/home/user/project"),
        ecosystems: vec![],
        detected_at: "2024-01-01T00:00:00Z".to_string(),
    };

    let json = serde_json::to_value(&metadata).expect("Serialization failed");
    let path_str = json.get("path").unwrap().as_str().unwrap();

    // Paths should be normalized with forward slashes
    assert!(path_str.contains("/"));
}

#[test]
fn test_path_serialization_relative() {
    let metadata = ProjectMetadata {
        path: PathBuf::from("./relative/path"),
        ecosystems: vec![],
        detected_at: "2024-01-01T00:00:00Z".to_string(),
    };

    let json = serde_json::to_value(&metadata).expect("Serialization failed");
    let path_str = json.get("path").unwrap().as_str().unwrap();

    // Should preserve relative path format
    assert!(path_str.contains("relative"));
}

#[test]
fn test_multiple_manifests_in_ecosystem() {
    let manifests = vec![
        PathBuf::from("Cargo.toml"),
        PathBuf::from("services/api/Cargo.toml"),
        PathBuf::from("services/worker/Cargo.toml"),
    ];

    let ecosystem = EcosystemMetadata {
        name: "Rust".to_string(),
        status: IntrospectionStatus::Complete,
        manifests: manifests.clone(),
        manifest_count: 3,
        properties: HashMap::new(),
    };

    let json = serde_json::to_value(&ecosystem).expect("Serialization failed");

    let mani_array = json.get("manifests").unwrap().as_array().unwrap();
    assert_eq!(mani_array.len(), 3);

    // Verify each manifest
    assert_eq!(
        mani_array[0].as_str().unwrap(),
        "Cargo.toml"
    );
    assert_eq!(
        mani_array[1].as_str().unwrap(),
        "services/api/Cargo.toml"
    );
    assert_eq!(
        mani_array[2].as_str().unwrap(),
        "services/worker/Cargo.toml"
    );
}

// ============================================================================
// DETERMINISTIC JSON OUTPUT TESTS
// ============================================================================

#[test]
fn test_deterministic_json_serialization() {
    let metadata = ProjectMetadata {
        path: PathBuf::from("/test"),
        ecosystems: vec![
            EcosystemMetadata {
                name: "Rust".to_string(),
                status: IntrospectionStatus::Complete,
                manifests: vec![PathBuf::from("Cargo.toml")],
                manifest_count: 1,
                properties: {
                    let mut props = HashMap::new();
                    props.insert("version".to_string(), serde_json::json!("1.0"));
                    props
                },
            },
        ],
        detected_at: "2024-01-01T00:00:00Z".to_string(),
    };

    // Serialize multiple times
    let json1 = serde_json::to_string(&metadata).expect("Serialization 1 failed");
    let json2 = serde_json::to_string(&metadata).expect("Serialization 2 failed");
    let json3 = serde_json::to_string(&metadata).expect("Serialization 3 failed");

    // All serializations should be identical
    assert_eq!(json1, json2);
    assert_eq!(json2, json3);
}

#[test]
fn test_ecosystem_manifest_count_accuracy() {
    let manifests = vec![
        PathBuf::from("Cargo.toml"),
        PathBuf::from("Cargo.lock"),
    ];

    let ecosystem = EcosystemMetadata {
        name: "Rust".to_string(),
        status: IntrospectionStatus::Complete,
        manifests: manifests.clone(),
        manifest_count: manifests.len(),
        properties: HashMap::new(),
    };

    let json = serde_json::to_value(&ecosystem).expect("Serialization failed");

    let count = json.get("manifest_count").unwrap().as_i64().unwrap();
    assert_eq!(count as usize, manifests.len());
}

// ============================================================================
// SCHEMA COMPLIANCE TESTS
// ============================================================================

#[test]
fn test_all_required_fields_present() {
    let metadata = ProjectMetadata {
        path: PathBuf::from("/test"),
        ecosystems: vec![],
        detected_at: "2024-01-01T00:00:00Z".to_string(),
    };

    let json = serde_json::to_value(&metadata).expect("Serialization failed");

    // Required fields
    assert!(json.get("path").is_some(), "Missing 'path' field");
    assert!(json.get("ecosystems").is_some(), "Missing 'ecosystems' field");
    assert!(json.get("detected_at").is_some(), "Missing 'detected_at' field");
}

#[test]
fn test_ecosystem_all_required_fields() {
    let ecosystem = EcosystemMetadata {
        name: "Test".to_string(),
        status: IntrospectionStatus::Complete,
        manifests: vec![PathBuf::from("test.txt")],
        manifest_count: 1,
        properties: HashMap::new(),
    };

    let json = serde_json::to_value(&ecosystem).expect("Serialization failed");

    assert!(json.get("name").is_some());
    assert!(json.get("status").is_some());
    assert!(json.get("manifests").is_some());
    assert!(json.get("manifest_count").is_some());
    assert!(json.get("properties").is_some());
}
