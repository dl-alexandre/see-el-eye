use see_el_eye::detect::Detector;
use std::fs;
use std::path::Path;

fn create_test_manifest(dir: &Path, name: &str) -> std::io::Result<()> {
    fs::write(dir.join(name), "test content")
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
    let ecosystem_names: Vec<_> = metadata
        .ecosystems
        .iter()
        .map(|e| e.name.as_str())
        .collect();
    assert!(ecosystem_names.contains(&"JavaScript"));
    assert!(ecosystem_names.contains(&"Rust"));
    assert!(ecosystem_names.contains(&"Go"));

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
