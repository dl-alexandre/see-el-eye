# Contributing to see-el-eye

Thank you for your interest in contributing to see-el-eye. This guide covers development setup, architecture, testing, and how to extend the system.

## Table of contents

- [Development setup](#development-setup)
- [Code of conduct](#code-of-conduct)
- [Architecture overview](#architecture-overview)
- [Code structure](#code-structure)
- [Testing](#testing)
- [Adding new ecosystems](#adding-new-ecosystems)
- [Style guide](#style-guide)
- [Submitting changes](#submitting-changes)

## Development setup

### Prerequisites

- Rust 1.70+ ([Install](https://rustup.rs/))
- Git

### Building from source

```bash
# Clone the repository
git clone https://github.com/see-el-eye/see-el-eye
cd see-el-eye

# Build the project
cargo build

# Run tests
cargo test

# Run the binary
cargo run -- /path/to/project
```

### Development tools

```bash
# Format code
cargo fmt

# Check with clippy
cargo clippy --all-targets --all-features -- -D warnings

# Run tests with all features
cargo test --all

# Generate documentation
cargo doc --open
```

## Code of conduct

Participation in this project is governed by the [Code of Conduct](CODE_OF_CONDUCT.md). Reports can be sent privately as outlined there and in `SECURITY.md`.

## Architecture overview

The tool follows a pipeline architecture with four main stages:

```
┌──────────────┐     ┌──────────────┐     ┌──────────────┐     ┌──────────────┐
│   CLI Args   │────→│   Detection  │────→│ Introspection│────→│    Output    │
│   & Plugins  │     │   (Files)    │     │  (Metadata)  │     │ (Formatting) │
└──────────────┘     └──────────────┘     └──────────────┘     └──────────────┘
                            │                    │                    │
                            └────→[ Cache ]──────┴────────────────────┘
```

### Pipeline stages

#### 1. CLI argument parsing (`src/cli.rs`)

- Parses command-line arguments using `clap`
- Validates input paths and timeouts
- Handles subcommands (e.g., `schema`)

#### 2. Plugin loading (`src/plugin_loader.rs`)

- Loads built-in plugin definitions from YAML
- Validates plugin structure (id, name, language, detection rules, intents)
- Returns `Vec<Plugin>` for use in detection and introspection

#### 3. Detection (`src/detect/mod.rs`)

- Walks the filesystem respecting `.gitignore`
- Matches files against plugin detection rules
- Groups manifests by ecosystem
- Returns `ProjectMetadata` with detected ecosystems

#### 4. Introspection (`src/introspect.rs`)

- Executes plugin intents (e.g., `cargo metadata`)
- Parses output according to plugin configuration
- Returns structured results with status and properties
- Handles failures gracefully without stopping other ecosystems

#### 5. Caching (`src/cache.rs`)

- Stores and retrieves introspection results by ecosystem
- Uses manifest hashes for cache validation
- Supports cache clearing and selective invalidation

#### 6. Output formatting (`src/output.rs`)

- Formats `ProjectMetadata` as JSON or pretty text
- Ensures deterministic JSON output
- Includes schema metadata

### Main orchestrator (`src/main.rs`)

Coordinates the entire pipeline:

```rust
Orchestrator
├── Load plugins
├── Detect ecosystems
├── [Optional] Load cache
├── Introspect ecosystems
├── [Optional] Save cache
└── Format and output
```

## Code structure

```
src/
├── main.rs              # Entry point and orchestrator
├── lib.rs               # Public library interface
├── cli.rs               # CLI argument parsing
├── error.rs             # Error types and exit codes
├── plugin.rs            # Plugin data structures
├── plugin_loader.rs     # Plugin loading from YAML
├── builtin_plugins.rs   # Built-in plugin definitions (YAML)
├── detect/
│   └── mod.rs           # Filesystem detection engine
├── introspect.rs        # Plugin execution layer
├── cache.rs             # Cache management
├── subprocess.rs        # Subprocess execution wrapper
├── output.rs            # Output formatting
└── schema.rs            # Data types and schema definitions

tests/
├── fixtures/
│   ├── rust-project/    # Fixture: Rust project
│   ├── node-project/    # Fixture: Node.js project
│   ├── python-project/  # Fixture: Python project
│   └── multi-ecosystem/ # Fixture: Multi-ecosystem project
├── fixture_tests.rs     # Fixture-based integration tests
├── orchestrator_integration.rs # Pipeline integration tests
├── detector.rs          # Detector unit tests
├── execution.rs         # Execution layer tests
├── formatter.rs         # Output formatting tests
└── plugin_loader.rs     # Plugin loader tests
```

## Testing

### Running tests

```bash
# All tests
cargo test

# Specific test
cargo test test_detect_single_ecosystem

# Integration tests only
cargo test --test '*'

# With output
cargo test -- --nocapture

# Verbose logging
RUST_LOG=debug cargo test
```

### Test organization

- **Unit tests**: Located in modules (e.g., `src/plugin.rs` tests)
- **Integration tests**: Located in `tests/` directory
- **Fixtures**: Real project structures in `tests/fixtures/`

### Writing tests

```rust
#[test]
fn test_example() {
    // Arrange
    let input = setup_test_data();
    
    // Act
    let result = function_under_test(input);
    
    // Assert
    assert_eq!(result, expected_value);
}
```

### Testing plugin detection

```rust
#[test]
fn test_custom_ecosystem_detection() {
    let fixture_path = PathBuf::from("tests/fixtures/my-ecosystem");
    let detector = Detector::new(&fixture_path);
    let metadata = detector.detect()?;
    
    assert_eq!(metadata.ecosystems.len(), 1);
    assert_eq!(metadata.ecosystems[0].name, "MyEcosystem");
}
```

## Adding new ecosystems

### Step 1: Create a plugin definition

Edit `src/builtin_plugins.rs` and add your ecosystem plugin YAML:

```rust
pub const MY_ECOSYSTEM_PLUGIN_YAML: &str = r#"id: my-ecosystem
name: My Ecosystem
language: MyLanguage
detection:
  files:
    - manifest.yml
    - manifest.json
  patterns:
    - '*.myext'
intents:
  introspect:
    command:
      - myapp
      - inspect
    description: Get ecosystem metadata
    parse: json
    timeout_seconds: 30
    env: null
  build:
    command:
      - myapp
      - build
    description: Build project
    parse: none
    timeout_seconds: 300
    env: null
"#;
```

Then add it to the `builtin_plugins()` vector:

```rust
pub fn builtin_plugins() -> Vec<&'static str> {
    vec![
        RUST_PLUGIN_YAML,
        NODE_PLUGIN_YAML,
        PYTHON_PLUGIN_YAML,
        SWIFT_PLUGIN_YAML,
        GO_PLUGIN_YAML,
        MY_ECOSYSTEM_PLUGIN_YAML,  // Add here
    ]
}
```

### Step 2: Create test fixtures

Create a directory in `tests/fixtures/my-ecosystem-project/` with sample manifests:

```bash
mkdir -p tests/fixtures/my-ecosystem-project
echo "test" > tests/fixtures/my-ecosystem-project/manifest.yml
```

### Step 3: Add tests

In `tests/fixture_tests.rs`, add detection and output tests:

```rust
#[test]
fn test_fixture_my_ecosystem_detection() {
    let fixture_path = get_fixture_path("my-ecosystem");
    assert!(fixture_path.exists(), "MyEcosystem fixture should exist");

    let detector = Detector::new(&fixture_path);
    let metadata = detector.detect().expect("Detection failed");

    assert_eq!(metadata.ecosystems.len(), 1);
    assert_eq!(metadata.ecosystems[0].name, "MyLanguage");
}
```

### Step 4: Validate

```bash
# Run tests
cargo test test_fixture_my_ecosystem_detection

# Check formatting
cargo fmt

# Lint
cargo clippy
```

## Plugin YAML format

Plugins define how to detect and introspect an ecosystem:

```yaml
id: unique-identifier          # Unique plugin ID (e.g., "rust", "node")
name: Human Readable Name      # Display name (e.g., "Rust")
language: Language Name        # Ecosystem language (e.g., "Rust")

detection:
  files:
    - Manifest.file            # Files that indicate this ecosystem
    - Another.manifest
  patterns:                     # Optional file patterns
    - '*.rs'
    - '*.toml'

intents:
  introspect:                   # Special intent: returns ecosystem metadata
    command:
      - command
      - arg1
      - arg2
    description: What it does
    parse: json                 # json | lines | none
    timeout_seconds: 30
    env:                        # Optional environment variables
      VAR_NAME: value
      
  build:                        # Custom intent: build the project
    command: [...]
    description: Build
    parse: none
    timeout_seconds: 300
    env: null
```

### Detection rules (`detection.files`)

- List manifest filenames that uniquely identify the ecosystem
- Must be exact filenames (e.g., `package.json`, not `*.json`)
- At least one file required per ecosystem

### Intent configuration

Each intent defines an executable operation:

- `command`: Array of strings; first element is executable, rest are arguments
- `description`: Human-readable description of what the intent does
- `parse`: How to parse command output (`json`, `lines`, or `none`)
- `timeout_seconds`: Maximum runtime in seconds (optional)
- `env`: Environment variables to pass to the command (optional)

## Style guide

### Rust code conventions

- Follow standard Rust naming: `snake_case` for functions/variables, `CamelCase` for types
- Use `cargo fmt` for automatic formatting
- Aim for no clippy warnings: `cargo clippy -- -D warnings`
- Document public APIs with doc comments

Example:

```rust
/// Detects ecosystems in the given directory.
/// 
/// # Arguments
/// 
/// * `path` - Directory to analyze
/// 
/// # Returns
/// 
/// ProjectMetadata with detected ecosystems
pub fn detect(&self, path: &Path) -> Result<ProjectMetadata, Error> {
    // Implementation
}
```

### Error handling

Use the `error` module's types. Define errors with `thiserror`:

```rust
#[derive(thiserror::Error, Debug)]
pub enum MyError {
    #[error("Configuration invalid: {0}")]
    InvalidConfig(String),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}
```

### Testing

- Test one thing per test function
- Use descriptive test names: `test_detect_single_ecosystem`
- Use `arrange-act-assert` pattern
- Create helper functions for repeated setup

## Submitting changes

### Before submitting

1. **Test**: Run `cargo test --all` and ensure all tests pass
2. **Format**: Run `cargo fmt`
3. **Lint**: Run `cargo clippy -- -D warnings`
4. **Document**: Add doc comments to public APIs
5. **Benchmark**: If changing performance-critical code, measure impact

### Creating a pull request

1. Create a feature branch: `git checkout -b feature/my-feature`
2. Make changes following the style guide
3. Add/update tests for new functionality
4. Commit with clear messages: `git commit -m "Add ecosystem detection for X"`
5. Push to your fork and create a pull request
6. Fill out the PR template with description and motivation

### PR checklist

- [ ] Tests pass locally (`cargo test --all`)
- [ ] Code is formatted (`cargo fmt`)
- [ ] No clippy warnings (`cargo clippy -- -D warnings`)
- [ ] Documentation is up-to-date
- [ ] New functionality has tests
- [ ] Commit messages are clear

## Performance considerations

- **File traversal**: Use `ignore` crate for `.gitignore` support
- **Subprocess execution**: Use `std::process::Command` with timeouts
- **Caching**: Hash manifests to validate cache freshness
- **Avoid**: Regex in hot paths, allocating unnecessarily, blocking on I/O

## Debugging

### Enable debug logging

```bash
RUST_LOG=debug cargo run -- /path/to/project
```

### Inspect intermediate values

```rust
dbg!(&value);  // Prints debug info to stderr
eprintln!("Debug: {:?}", value);
```

### Run with detailed error output

```bash
RUST_BACKTRACE=1 cargo run -- /path/to/project
```

## Questions?

- Check existing issues: https://github.com/see-el-eye/see-el-eye/issues
- Read the architecture overview in [ORCHESTRATOR.md](ORCHESTRATOR.md)
- Check the API docs: `cargo doc --open`
