# Orchestrator Integration

## Overview

The `Orchestrator` in `src/main.rs` coordinates all components into a complete analysis pipeline for detecting and introspecting project ecosystems. It handles both the main analysis workflow and numerous subcommands for plugin management, cache operations, batch processing, and more.

## Pipeline Flow

### 1. Argument Parsing
- CLI args parsed via `clap` with derive macros
- Supports format selection (json/text), verbose mode, caching, timeout, and path
- Multiple subcommands available (see Subcommands section)
- Advanced filtering and query options

### 2. Subcommand Handling
If a subcommand is provided, the orchestrator routes to the appropriate handler:
- `schema`: Output JSON schema
- `list-plugins`: List all available plugins
- `inspect-plugin`: Show plugin details
- `health-check`: Verify CLI health
- `cache`: Cache management (stats, inspect, clear, prune)
- `batch`: Analyze multiple paths
- `export`: Export results to file (JSON/YAML/CSV)
- `import`: Import and compare results
- `diff`: Compare two exported results
- `plugin`: Plugin development tools (validate, test, template)
- `generate`: Generate integration files (completions)

### 3. Plugin Loading
- `PluginLoader::load_builtin_plugins()` loads built-in plugins (Rust, Node, Python, Swift, Go)
- Each plugin validates YAML structure with required fields: id, name, language, detection, intents
- Plugins define how to detect and introspect each ecosystem

### 4. Ecosystem Detection
- `Detector` walks the project filesystem using the `ignore` crate
- Respects .gitignore patterns for efficient traversal
- Matches manifest files (Cargo.toml, package.json, etc.) to detect ecosystems
- Returns `ProjectMetadata` with detected ecosystems and manifest paths
- Supports `--explain` mode for detailed detection traces

### 5. Environment Variable Scanning
- `EnvScanner::scan_project()` scans for .env files in the project
- Collects environment variables from plugin intents and dotenv files
- Stored in ecosystem properties as `_env_variables`

### 6. Cache Initialization
- Optional `CacheManager` initialized at `.kiro/cache.json`
- Uses SHA256 hashing of manifest paths as cache keys
- Per-ecosystem and per-command caching for faster re-runs
- Cache operations available via `cache` subcommand

### 7. Introspection
- `PluginIntrospector` executes plugin commands to gather ecosystem metadata
- Sequential execution respects timeout constraints (default 10s, configurable via `--timeout`)
- Results are JSON-serialized and stored in ecosystem properties
- Handles both JSON and plaintext command output
- Supports `--dry-run` mode to skip cache writes

### 8. Caching Results
- Successful introspection results cached for identical manifest configurations
- Cache hits skip introspection and restore properties from disk
- Cache can be disabled by omitting `--cache` flag
- Dry-run mode skips cache writes

### 9. Status Management
- Each ecosystem transitions through states: Pending → Partial/Complete/Failed
- Complete: Full introspection succeeded
- Partial: No plugins available but detection worked
- Failed: Introspection attempted but failed (timeout, command error)
- Pending: No introspection attempted

### 10. Output Filtering & Transformation
- `--filter-ecosystem`: Filter to specific ecosystem
- `--only-failures`: Show only failed introspections
- `--min-confidence`: Filter by confidence threshold
- `--query`: Query JSON using dot-notation paths
- `--select`: Select specific fields from output

### 11. Output Formatting
- Results serialized to JSON using `serde_json`
- Supports JSON and Text output formats
- Includes project path, ecosystems, manifests, properties, detection timestamp
- Environment variables included in ecosystem properties

### 12. Interactive & Watch Modes
- Interactive mode: Allows user interaction with detected ecosystems
- Watch mode (`--watch`): Monitors manifest files for changes and reanalyzes
- Validate-only mode (`--validate-only`): Skips introspection, outputs detection results only

## Error Handling

Errors propagate through the pipeline using `CliError` enum. Specific error types in `error.rs`:
- `InvalidTimeout`: Timeout <= 0
- `InvalidPath`: Path doesn't exist or required for main command
- `CacheError`: Cache read/write failures
- `Io`: Filesystem errors
- `Serialization`: JSON/YAML parse errors

Exit codes:
- 0: Success
- 1: IO error
- 2: Invalid timeout/path
- 3: Cache error
- 4: Serialization error

## Logging

Tracing subscriber initialized based on verbose flag:
- `-v/--verbose`: DEBUG level logs (filesystem walk, plugin matching, cache operations)
- Default: INFO level logs (major pipeline stages)
- All logs sent to stderr, output to stdout

## Usage Examples

### Basic Analysis
```bash
# Analyze current directory with text output
./see-el-eye .

# Analyze with verbose logging and JSON output
./see-el-eye -v -f json /path/to/project

# Enable caching for faster re-runs
./see-el-eye -c .

# Short timeout for quick analysis
./see-el-eye -t 5 .
```

### Advanced Features
```bash
# Explain mode with decision traces
./see-el-eye --explain /path/to/project

# Validate-only mode (detection only, no introspection)
./see-el-eye --validate-only /path/to/project

# Watch mode for continuous monitoring
./see-el-eye --watch /path/to/project

# Filter and query output
./see-el-eye --filter-ecosystem rust --query "ecosystems[0].name"
./see-el-eye --select "name,status" /path/to/project

# Dry-run mode (skip cache writes)
./see-el-eye --cache --dry-run /path/to/project
```

### Subcommands
```bash
# View output schema
./see-el-eye schema

# List all plugins
./see-el-eye list-plugins

# Inspect a specific plugin
./see-el-eye inspect-plugin rust

# Health check
./see-el-eye health-check

# Cache management
./see-el-eye cache stats
./see-el-eye cache inspect --ecosystem rust
./see-el-eye cache clear
./see-el-eye cache prune --older-than 7

# Batch operations
./see-el-eye batch path1 path2 path3
./see-el-eye batch --file paths.txt --compare

# Export/Import
./see-el-eye export --output results.json --format json
./see-el-eye import --input results.json --compare
./see-el-eye diff file1.json file2.json

# Plugin development
./see-el-eye plugin validate plugin.yaml
./see-el-eye plugin test plugin.yaml /path/to/project
./see-el-eye plugin template --ecosystem rust

# Generate completions
./see-el-eye generate completions bash
```

## Pipeline State Transitions

### Main Analysis Pipeline
```
Arguments Parsed
    ↓
[Subcommand?] → Handle subcommand → Exit
    ↓
Plugins Loaded (validated YAML)
    ↓
Environment Variables Scanned (.env files)
    ↓
Filesystems Walked (respecting .gitignore)
    ↓
Ecosystems Detected (manifest matching)
    ↓
[Validate-only?] → Output detection results → Exit
    ↓
[Explain mode?] → Collect traces → Output explain format → Exit
    ↓
Cache Initialized (optional)
    ↓
For Each Ecosystem:
    ├→ Match plugins by language
    ├→ Check cache (if enabled) → Cache hit → Skip introspection
    ├→ Run introspection command with timeout
    ├→ Parse output (JSON or plaintext)
    ├→ Collect environment variables
    ├→ Cache result (if enabled, unless dry-run)
    └→ Update ecosystem status
    ↓
Apply Filters (ecosystem, failures, confidence)
    ↓
[Query/Select?] → Transform JSON → Output → Exit
    ↓
[Watch mode?] → Monitor for changes → Loop
    ↓
[Interactive mode?] → Run interactive session
    ↓
Format Results (JSON or Text)
    ↓
Output & Exit
```

## Integration Points

1. **CLI ↔ Orchestrator**: Args passed to Orchestrator constructor
2. **PluginLoader ↔ Introspector**: Plugins determine commands to execute
3. **Detector ↔ Plugin System**: Ecosystem names matched against plugin languages
4. **Cache ↔ Introspector**: Cache key derived from manifest paths, value is introspection result
5. **EnvScanner ↔ Orchestrator**: Environment variables collected and stored in properties
6. **InteractiveMode ↔ Orchestrator**: Interactive session for ecosystem exploration
7. **Output Formatting**: Direct JSON serialization based on format flag (OutputFormatter available but not always used)

## Key Features

### Explain Mode (`--explain`)
- Provides detailed decision traces for ecosystem detection
- Shows detection confidence, files found, and reasoning
- Outputs structured `ExplainOutput` with command, version, plugins, cache status, and traces

### Validate-Only Mode (`--validate-only`)
- Skips introspection phase entirely
- Outputs only detection results
- Useful for quick ecosystem identification

### Watch Mode (`--watch`)
- Monitors manifest files for modification time changes
- Automatically reanalyzes when changes detected
- Polls every 2 seconds

### Interactive Mode
- Launched automatically after main analysis (unless watch mode)
- Allows user to explore detected ecosystems interactively
- Provides menu-driven interface

### Cache Management
- Location: `.kiro/cache.json`
- Per-ecosystem storage with SHA256 hashed keys
- Timestamp tracking for pruning
- Full CRUD operations via `cache` subcommand

## Testing

Run the binary with test input:
```bash
cargo build
./target/debug/see-el-eye -v /path/to/project
./target/debug/see-el-eye -c -f json /path/to/project
./target/debug/see-el-eye schema
./target/debug/see-el-eye list-plugins
./target/debug/see-el-eye health-check
```

The pipeline is fully integrated with all components working together end-to-end, supporting both automated analysis and interactive exploration.
