# Design Document

## Overview

See-El-Eye (cli) is a command-line tool that provides deterministic, read-only introspection of software projects across multiple programming language ecosystems. The tool detects project types by scanning for manifest files, invokes first-party metadata tools to extract normalized information, and outputs results in both human-readable and machine-readable (JSON) formats.

The design prioritizes:
- **Determinism**: Identical inputs produce identical outputs
- **Extensibility**: Plugin-based architecture for adding new ecosystems
- **Portability**: Single static binary, cross-platform compatibility

### Non-Functional Goals

- **Safety**: Read-only by default, no arbitrary code execution
- **Performance**: Fast detection with optional caching

**Core Invariant**: The tool SHALL remain read-only unless an optional execution feature is explicitly enabled in a future major version.

## Architecture

### High-Level Components

```
┌─────────────────────────────────────────────────────────────┐
│                         CLI Entry Point                      │
│                    (clap argument parsing)                   │
└────────────────────────┬────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│                      Orchestrator                            │
│  - Coordinates detection, introspection, caching, output     │
└─┬───────────────────┬───────────────────┬──────────────────┬┘
  │                   │                   │                  │
  ▼                   ▼                   ▼                  ▼
┌──────────┐    ┌──────────┐      ┌──────────┐      ┌──────────┐
│ Detector │    │Execution │      │  Cache   │      │  Output  │
│  Engine  │    │  Layer   │      │  Manager │      │ Formatter│
└──────────┘    └──────────┘      └──────────┘      └──────────┘
     │                │                                    
     ▼                                                     
┌──────────┐                                              
│  Plugin  │                                              
│  Loader  │                                              
└──────────┘
```

### Component Responsibilities

1. **CLI Entry Point**: Parses command-line arguments using `clap`, validates flags, and delegates to the orchestrator
2. **Orchestrator**: Main control flow coordinator that manages the detection → introspection → caching → output pipeline
3. **Detector Engine**: Walks the file system to identify manifest files and match them against plugin detection rules
4. **Plugin Loader**: Loads and validates YAML plugin definitions from built-in and user-provided locations
5. **Execution Layer**: Executes first-party metadata tools defined in plugins to extract ecosystem information (includes subprocess management)
6. **Cache Manager**: Handles reading, writing, and lazy invalidation of cached introspection results
7. **Output Formatter**: Formats results as human-readable text or JSON based on output mode

## Components and Interfaces

### 1. CLI Entry Point (`src/cli.rs`)

**Purpose**: Parse command-line arguments and configure the application

**Interface**:
```rust
pub type Result<T> = std::result::Result<T, CliError>;

pub struct CliArgs {
    pub json: bool,
    pub verbose: bool,
    pub cache: bool,
    pub cache_clear: bool,
    pub timeout: Option<u64>,
    pub path: Option<PathBuf>,
}

pub fn parse_args() -> Result<CliArgs>
```

**Dependencies**: `clap` for argument parsing

### 2. Orchestrator (`src/orchestrator.rs`)

**Purpose**: Coordinate the main workflow

**Interface**:
```rust
pub struct Orchestrator {
    detector: Detector,
    execution_layer: ExecutionLayer,
    cache_manager: CacheManager,
    output_formatter: OutputFormatter,
}

impl Orchestrator {
    pub fn new(config: Config) -> Result<Self>;
    pub fn run(&self, args: &CliArgs) -> Result<ProjectMetadata>;
}
```

**Workflow**:
1. Check if cache is enabled and valid
2. If cache miss, run detection
3. For each detected ecosystem, run introspection
4. Store results in cache if enabled
5. Return aggregated metadata

### 3. Detector Engine (`src/detect/mod.rs`)

**Purpose**: Identify ecosystems present in a project

**Interface**:
```rust
pub struct Detector<'a> {
    plugins: &'a [Plugin],
    root_path: &'a Path,
}

pub struct DetectionResult {
    pub ecosystem: String,
    pub manifest_files: Vec<PathBuf>,
    pub plugin: Plugin,
}

impl<'a> Detector<'a> {
    pub fn new(plugins: &'a [Plugin], root_path: &'a Path) -> Self;
    pub fn detect(&self) -> Result<Vec<DetectionResult>>;
}
```

**Detection Algorithm**:
1. Walk directory tree using `walkdir` or `ignore` crate
2. For each file, check against plugin detection patterns
3. Match manifest files to their corresponding plugins
4. Return list of detected ecosystems with their manifest locations

**Performance Considerations**:
- Use `.gitignore` rules to skip irrelevant directories
- Limit directory traversal depth (configurable, default 10)

### 4. Plugin System (`src/plugin.rs`)

**Purpose**: Load and manage ecosystem plugins

**Plugin YAML Schema**:
```yaml
id: rust
name: Rust
detect:
  files: ["Cargo.toml"]
introspect:
  command: ["cargo", "metadata", "--format-version=1", "--no-deps"]
  parse: json
  timeout_seconds: 30
  env:
    CARGO_TERM_COLOR: never
intents:
  build:
    command: ["cargo", "build"]
  test:
    command: ["cargo", "test"]
  run:
    command: ["cargo", "run"]
```

**Interface**:
```rust
pub struct Plugin {
    pub id: String,
    pub name: String,
    pub detect: DetectionRules,
    pub introspect: Option<IntrospectConfig>,
    pub intents: HashMap<String, Intent>,
}

pub struct PluginLoader {
    builtin_path: PathBuf,
    user_path: Option<PathBuf>,
    repo_path: Option<PathBuf>,
}

impl PluginLoader {
    pub fn load_all(&self) -> Result<Vec<Plugin>>;
    fn validate_plugin(&self, plugin: &Plugin) -> Result<()>;
}
```

**Plugin Load Order** (later overrides earlier):
1. Built-in plugins (embedded in binary or from `~/.config/see-el-eye/plugins/`)
2. User config plugins (`~/.config/see-el-eye/plugins/`)
3. Repository plugins (`.cli/plugins/`)

### 5. Execution Layer (`src/execution.rs`)

**Purpose**: Extract metadata from detected ecosystems

**Interface**:
```rust
pub struct ExecutionLayer {
    subprocess_runner: SubprocessRunner,
}

pub struct IntrospectionResult {
    pub ecosystem: String,
    pub status: IntrospectionStatus,
    pub metadata: Option<serde_json::Value>,
}



impl ExecutionLayer {
    pub fn introspect(
        &self,
        detection: &DetectionResult,
        working_dir: &Path,
    ) -> Result<IntrospectionResult>;
}
```

**Introspection Process**:
1. Check if introspection command is defined in plugin
2. Verify the required tool is available on PATH
3. Execute the command with timeout
4. Parse output according to plugin's parse strategy (JSON expects well-formed JSON; failure marks as ParseFailed)
5. Return structured result with status



### 6. Cache Manager (`src/cache.rs`)

**Purpose**: Manage cached introspection results

**Cache File Format** (`.cli/cache.json`):
```json
{
  "schema_version": "1.0.0",
  "generated_at": "2025-11-10T12:00:00Z",
  "manifest_hashes": {
    "Cargo.toml": "sha256:abc123...",
    "package.json": "sha256:def456..."
  },
  "results": [
    {
      "ecosystem": "rust",
      "status": "success",
      "metadata": { ... }
    }
  ]
}
```

**Interface**:
```rust
pub struct CacheManager {
    cache_path: PathBuf,
}

impl CacheManager {
    pub fn load(&self) -> Result<Option<CachedResults>>;
    pub fn save(&self, results: &ProjectMetadata) -> Result<()>;
    pub fn is_valid(&self, manifest_files: &[PathBuf]) -> Result<bool>;
    pub fn clear(&self) -> Result<()>;
    fn hash_file(&self, path: &Path) -> Result<String>;
}
```

**Cache Invalidation**:
- Compare SHA-256 hashes of all manifest files
- Only ecosystems with changed manifest files are re-introspected; unchanged results are reused
- If schema version differs, invalidate cache

### 7. Output Formatter (`src/output.rs`)

**Purpose**: Format results for display

**Interface**:
```rust
pub enum OutputMode {
    Pretty,
    Json,
}

pub struct OutputFormatter {
    mode: OutputMode,
    verbose: bool,
}

impl OutputFormatter {
    pub fn format(&self, metadata: &ProjectMetadata) -> Result<String>;
}
```

**Pretty Format Example**:
```
Detected: Rust (Cargo.toml), Node (package.json)

Rust:
  build: cargo build
  test: cargo test
  run: cargo run

Node:
  build: npm run build
  test: npm test
  start: npm start
```

**JSON Format** (conforms to schema at `https://see-el-eye.dev/schema/v1.json`):
```json
{
  "schema_version": "1.0.0",
  "ecosystems": [
    {
      "id": "rust",
      "name": "Rust",
      "manifest_files": ["Cargo.toml"],
      "introspection_status": "success",
      "intents": {
        "build": ["cargo", "build"],
        "test": ["cargo", "test"],
        "run": ["cargo", "run"]
      },
      "metadata": { ... }
    }
  ]
}
```

## Data Models

### Core Data Structures

```rust
// Main output structure
pub struct ProjectMetadata {
    pub schema_version: String,
    pub ecosystems: Vec<EcosystemMetadata>,
}

pub struct EcosystemMetadata {
    pub id: String,
    pub name: String,
    pub tool_version: Option<String>,
    pub manifest_files: Vec<PathBuf>,
    pub status: IntrospectionStatus,
    pub intents: HashMap<String, Vec<String>>,
    pub metadata: Option<serde_json::Value>,
}

pub enum IntrospectionStatus {
    Success,
    ToolMissing { name: String },
    ParseFailed { error: String },
    Timeout,
    Failed { error: String },
}

// Plugin definition
pub struct Plugin {
    pub id: String,
    pub name: String,
    pub detect: DetectionRules,
    pub introspect: Option<IntrospectConfig>,
    pub intents: HashMap<String, Intent>,
}

pub struct DetectionRules {
    pub files: Vec<String>,
}

pub struct IntrospectConfig {
    pub command: Vec<String>,
    pub parse: ParseStrategy,
    pub timeout_seconds: Option<u64>,
    pub env: HashMap<String, String>,
}

pub enum ParseStrategy {
    Json,
    Lines,
}

pub struct Intent {
    pub command: Vec<String>,
    pub description: Option<String>,
}
```

## Error Handling

### Error Types

```rust
#[derive(Debug, thiserror::Error)]
pub enum CliError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Plugin validation failed")]
    PluginValidation(#[source] anyhow::Error),
    
    #[error("Subprocess error: {command}")]
    Subprocess {
        command: String,
        #[source]
        error: anyhow::Error,
        timed_out: bool,
    },
    
    #[error("Cache error")]
    Cache(#[source] anyhow::Error),
    
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    
    #[error("Invalid manifest file")]
    InvalidManifest(#[source] anyhow::Error),
}
```

### Exit Code Mapping

| Error Type | Exit Code |
|------------|-----------|
| Success | 0 |
| IO Error | 1 |
| Plugin Validation | 2 |
| Subprocess Error | 3 |
| Cache Error | 4 |
| Serialization Error | 5 |
| Invalid Manifest | 6 |

### Error Handling Strategy

1. **All errors map to `Result<T>`**: Use `anyhow::Result` or custom `Result` type
2. **Graceful degradation**: If one ecosystem fails introspection, continue with others
3. **Clear error messages**: Include context about what failed and why
4. **STDERR for errors**: All error messages go to STDERR, preserving STDOUT for JSON
5. **Non-zero exit codes**: Return appropriate exit codes for different error types

## Testing Strategy

### Unit Tests

- **Plugin Loader**: Test YAML parsing, validation, and override logic; fuzz testing using `cargo fuzz`
- **Detector**: Test manifest file matching with various directory structures
- **Execution Layer**: Test timeout, error handling, and output capture
- **Cache Manager**: Test hash computation, validation, and lazy invalidation
- **Output Formatter**: Test both pretty and JSON formatting

### Integration Tests

- **End-to-end detection**: Create fixture projects for each supported ecosystem (see `tests/README.md` for fixture list)
- **Multi-ecosystem projects**: Test projects with multiple manifest files
- **Cache behavior**: Test cache hit/miss scenarios
- **Error scenarios**: Test missing tools, malformed manifests, timeouts
- **Sandbox test**: Verify that no files outside the project root or `.cli/` are written

### Performance Tests

- Detection and introspection SHALL scale linearly with number of manifest files
- Measure cache read/write performance
- Profile memory usage during introspection

## Built-in Plugins

### Initial Release Plugins

1. **Rust** (`plugins/rust.yaml`)
   - Detect: `Cargo.toml`
   - Introspect: `cargo metadata --format-version=1 --no-deps`
   - Intents: build, test, run, check, clippy, fmt

2. **Node.js** (`plugins/node.yaml`)
   - Detect: `package.json`
   - Introspect: `npm list --json --depth=0`
   - Intents: build, test, start, lint (from package.json scripts)

3. **Python** (`plugins/python.yaml`)
   - Detect: `pyproject.toml`, `setup.py`, `requirements.txt`
   - Introspect: `poetry show --tree` or `pip list --format=json`
   - Intents: build, test, install

4. **Swift** (`plugins/swift.yaml`)
   - Detect: `Package.swift`
   - Introspect: `swift package describe --type json`
   - Intents: build, test, run

5. **Go** (`plugins/go.yaml`)
   - Detect: `go.mod`
   - Introspect: `go list -json -m all`
   - Intents: build, test, run, mod-tidy

### Plugin Validation Rules

- `id` must be unique and alphanumeric with hyphens
- `detect.files` must contain at least one pattern
- `introspect.command` must be a non-empty array
- `intents` must contain at least one intent
- All commands must be arrays (no shell strings)

## Cross-Platform Considerations

### Path Handling

- Use `std::path::PathBuf` and `Path` for all file operations
- Normalize path separators in output (use `/` in JSON)
- Handle case-insensitive file systems (Windows, macOS)

### Binary Distribution

- Build static binaries using `musl` on Linux
- Use GitHub Actions for multi-platform builds
- Target platforms:
  - `x86_64-unknown-linux-musl`
  - `x86_64-apple-darwin`
  - `aarch64-apple-darwin`
  - `x86_64-pc-windows-gnu`

### Platform-Specific Subprocess Handling

- Use `std::process::Command` which abstracts platform differences
- Handle PATH resolution differences (Windows uses `;`, Unix uses `:`)
- Account for `.exe` extension on Windows when checking tool availability

## Security Considerations

### Subprocess Execution

- **No shell interpolation**: Always use argument vectors
- **Input sanitization**: Validate all user-provided paths
- **Timeout enforcement**: Prevent hanging processes
- **Environment isolation**: Limit environment variable exposure

### File System Access

- **Read-only by default**: Never write outside `.cli/` directory
- **Path traversal prevention**: Validate all paths are within project root
- **Symlink handling**: Use `canonicalize()` to resolve symlinks safely

### Plugin Security

- **YAML parsing**: Use safe YAML parser (no arbitrary code execution)
- **Command validation**: Ensure commands don't contain shell metacharacters
- **Plugin sandboxing**: Plugins can only define detection and introspection, not arbitrary code
- **Local plugins only**: Plugins MUST be loaded only from local filesystem paths; remote URLs are forbidden

## Performance Optimizations

### Detection Phase

- Use `ignore` crate to respect `.gitignore` rules
- Parallel file system traversal for large projects (thread count capped at `num_cpus::get()`)

### Introspection Phase

- Run introspection commands in parallel using `tokio`
- Cache subprocess results within a single run
- Skip introspection if metadata is not needed (e.g., when only listing ecosystems)

### Caching

- Use fast hashing algorithm (SHA-256 via `sha2` crate)
- Store cache in JSON format for simplicity and debuggability
- Implement lazy invalidation: only re-introspect changed ecosystems rather than invalidating entire cache

## Dependencies

### Core Dependencies

- `clap` (v4): Command-line argument parsing
- `serde` + `serde_json`: Serialization/deserialization
- `serde_yaml`: Plugin YAML parsing
- `anyhow` + `thiserror`: Error handling
- `tokio`: Async runtime for subprocess management and parallelism
- `ignore` (v0.4): File system traversal with `.gitignore` support
- `sha2`: Hashing for cache invalidation
- `num_cpus`: CPU core detection for parallelism limits

### Optional Dependencies

- `tracing`: Structured logging for verbose mode

## Future Extensibility

### Query DSL

Allow filtering and querying results:
```bash
cli query "ecosystems[?id=='rust'].intents.build"
```
