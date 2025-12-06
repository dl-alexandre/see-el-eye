use see_el_eye::plugin_loader::PluginLoader;

#[test]
fn test_load_all_builtin_plugins() {
    let plugins = PluginLoader::load_builtin_plugins().expect("Failed to load plugins");
    assert_eq!(plugins.len(), 5);
}

#[test]
fn test_rust_plugin_loaded() {
    let plugins = PluginLoader::load_builtin_plugins().expect("Failed to load plugins");
    let rust = plugins
        .iter()
        .find(|p| p.id == "rust")
        .expect("Rust plugin not found");
    assert_eq!(rust.name, "Rust");
    assert_eq!(rust.language, "Rust");
    assert!(rust.detection.files.contains(&"Cargo.toml".to_string()));
}

#[test]
fn test_node_plugin_loaded() {
    let plugins = PluginLoader::load_builtin_plugins().expect("Failed to load plugins");
    let node = plugins
        .iter()
        .find(|p| p.id == "node")
        .expect("Node plugin not found");
    assert_eq!(node.name, "Node.js");
    assert!(node.detection.files.contains(&"package.json".to_string()));
}

#[test]
fn test_all_plugins_have_intents() {
    let plugins = PluginLoader::load_builtin_plugins().expect("Failed to load plugins");
    for plugin in &plugins {
        assert!(
            !plugin.intents.is_empty(),
            "Plugin {} has no intents",
            plugin.id
        );
        assert!(
            plugin.intents.contains_key("introspect"),
            "Plugin {} has no introspect intent",
            plugin.id
        );
    }
}

#[test]
fn test_all_plugins_have_detection() {
    let plugins = PluginLoader::load_builtin_plugins().expect("Failed to load plugins");
    for plugin in &plugins {
        assert!(
            !plugin.detection.files.is_empty(),
            "Plugin {} has no detection files",
            plugin.id
        );
    }
}
