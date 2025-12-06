# see-el-eye (CLI)

A fast, multi-language project introspection tool that automatically detects and analyzes ecosystems in your codebase. Outputs structured project metadata in JSON or human-readable format.

## Features

- **Multi-language detection**: Automatically identifies Rust, JavaScript/TypeScript, Python, Go, Swift, and more
- **Cross-platform**: Runs on Linux, macOS (Intel & ARM), and Windows
- **Zero configuration**: Works out of the box with sensible defaults
- **Structured output**: JSON schema for CI/CD integration or human-friendly pretty format
- **Smart caching**: Optionally cache results for faster repeated runs
- **Plugin system**: Easily extend with new ecosystems (roadmap)

## Installation

### From releases

Download pre-built binaries for your platform from the [releases page](https://github.com/see-el-eye/see-el-eye/releases), then add the binary to your PATH.

### From source

Requires Rust 1.70+:

```bash
cargo install --path .
```

After installation, verify the binary is available:

```bash
see-el-eye --help
```
## Quick start

Analyze your project:

```bash
see-el-eye /path/to/project
```

Output as JSON for programmatic use:

```bash
see-el-eye --format json /path/to/project
```

View the JSON schema:

```bash
see-el-eye schema
```

## Usage

### Basic command

```
see-el-eye [OPTIONS] [PATH]
```

### Options

| Flag | Short | Description | Default |
|------|-------|-------------|---------|
| `--format <FORMAT>` | `-f` | Output format (`json` or `text`) | `text` |
| `--verbose` | `-v` | Enable debug logging to stderr | false |
| `--cache` | `-c` | Use cached results if available | false |
| `--cache-clear` | | Clear cache before running | false |
| `--timeout <SECONDS>` | `-t` | Timeout per introspection command | 30 |
| `--version` | | Print version and exit | |
| `--help` | `-h` | Print help and exit | |

### Subcommands

#### `schema`

Output the JSON schema for validation:

```bash
see-el-eye schema
see-el-eye schema --format json
```

### Examples

#### Analyze a Rust project

```bash
see-el-eye /path/to/my-rust-project
```

Output:
```
Rust project detected
├─ Cargo.toml
├─ Cargo.lock
└─ Status: Complete
```

#### Analyze a monorepo with JSON output

```bash
see-el-eye --format json /path/to/monorepo
```

Output (pretty-printed):
```json
{
  "path": "/path/to/monorepo",
  "ecosystems": [
    {
      "name": "Rust",
      "status": "complete",
      "manifests": ["Cargo.toml", "services/api/Cargo.toml"],
      "manifest_count": 2,
      "properties": { }
    },
    {
      "name": "JavaScript",
      "status": "complete",
      "manifests": ["package.json"],
      "manifest_count": 1,
      "properties": { }
    }
  ],
  "detected_at": "2024-11-10T15:30:45.123456789+00:00"
}
```

#### Enable caching for faster repeating runs

```bash
see-el-eye --cache /path/to/project
```

The cache is stored in `.kiro/cache.json` relative to the current working directory.

#### Clear the cache before running

```bash
see-el-eye --cache-clear /path/to/project
```

#### Verbose debugging

```bash
see-el-eye --verbose /path/to/project
```

Outputs detailed debug logs to stderr while JSON remains on stdout.

#### Set custom timeout for slow systems

```bash
see-el-eye --timeout 60 /path/to/project
```

## Output formats

### Text (default)

Human-readable output showing detected ecosystems and their status:

```
Rust project detected
├─ Cargo.toml
├─ Cargo.lock
└─ Status: Complete

JavaScript project detected
├─ package.json
└─ Status: Complete

3 ecosystems detected in /path/to/project
Completed at 2024-11-10T15:30:45Z
```

### JSON

Structured format suitable for programmatic consumption. Includes schema metadata and all detected information:

```json
{
  "path": "/path/to/project",
  "ecosystems": [
    {
      "name": "Rust",
      "status": "complete",
      "manifests": ["Cargo.toml"],
      "manifest_count": 1,
      "properties": {}
    }
  ],
  "detected_at": "2024-11-10T15:30:45Z"
}
```

## Supported ecosystems

| Ecosystem | Files | Status |
|-----------|-------|--------|
| Rust | `Cargo.toml`, `Cargo.lock` | ✓ Stable |
| JavaScript/Node | `package.json` | ✓ Stable |
| Python | `pyproject.toml`, `setup.py`, `requirements.txt` | ✓ Stable |
| Go | `go.mod`, `go.sum` | ✓ Stable |
| Swift | `Package.swift` | ✓ Stable |
| Java | `pom.xml`, `build.gradle` | ✓ Stable |
| Ruby | `Gemfile` | ✓ Stable |
| PHP | `composer.json` | ✓ Stable |
| Dart | `pubspec.yaml` | ✓ Stable |

## Exit codes

| Code | Meaning |
|------|---------|
| 0 | Success |
| 1 | Generic error |
| 2 | Invalid arguments |
| 3 | IO error (path not found, permission denied) |
| 4 | Serialization error |
| 5 | Cache error |
| 6 | Timeout |

## Performance

- Detection is filesystem-bound, typically O(n) where n = number of files
- Respects `.gitignore` for efficient traversal
- Results can be cached across runs for zero-overhead subsequent executions
- Multi-ecosystem projects scale linearly with ecosystem count

## CI/CD integration

### GitHub Actions example

```yaml
- name: Detect project metadata
  uses: ./see-el-eye
  with:
    path: ./
    format: json
  id: detect

- name: Upload project metadata
  run: |
    echo "${{ steps.detect.outputs.metadata }}" | jq .
```

### Generic CI example

```bash
# Detect and validate project structure
see-el-eye --format json . > project-metadata.json

# Use in subsequent steps
ECOSYSTEMS=$(jq '.ecosystems | length' project-metadata.json)
echo "Detected $ECOSYSTEMS ecosystems"
```

## Caching strategy

The tool supports intelligent caching based on manifest file hashes:

- Cache is stored in `.kiro/cache.json` (relative to working directory)
- Cache entries include ecosystem name, manifest hashes, and introspection results
- Use `--cache-clear` to invalidate all cached data before re-running
- Cache validation happens automatically; stale entries are regenerated

## Troubleshooting

### Tool not found in introspection

Some ecosystems require specific tools to be installed:

- **Rust**: Requires `cargo` (installed with Rust)
- **JavaScript**: Requires `node` or `npm`
- **Python**: Requires `python` or `python3`
- **Go**: Requires `go` compiler

If a tool is missing, the status will be `ToolMissing` and properties will be empty.

### Timeout errors

Use `--timeout <seconds>` to adjust the timeout for slower systems:

```bash
see-el-eye --timeout 60 /path/to/project
```

### Cache issues

Clear the cache if you suspect stale data:

```bash
see-el-eye --cache-clear /path/to/project
```

### Verbose debugging

Enable verbose logging to diagnose issues:

```bash
see-el-eye --verbose /path/to/project 2>&1
```

## Contributing

We welcome contributions from first-time and regular contributors. Please:

- Read [CONTRIBUTING.md](docs/CONTRIBUTING.md) for development, testing, and architecture guidance
- Follow the [Code of Conduct](docs/CODE_OF_CONDUCT.md)
- Use the provided issue and pull request templates

## Security

Report vulnerabilities privately by following [SECURITY.md](docs/SECURITY.md). Do not open public issues for security reports.

## Support

See [SUPPORT.md](docs/SUPPORT.md) for how to request help, file bugs, and propose features.

## Release process

Follow [RELEASE_CHECKLIST.md](docs/RELEASE_CHECKLIST.md) for version bumps, validation, and publishing steps.

## License

MIT. See [LICENSE](LICENSE) for details.

## Roadmap

### v0.2

- Parallel detection using `rayon`
- Per-ecosystem cache invalidation
- User plugin override support
- Configurable filesystem traversal depth
- Async execution with Tokio

### v0.3+

- Additional ecosystem detection (Ruby, PHP, Dart, etc.)
- Query DSL for filtering results
- `--exec` subcommand for running commands on detected ecosystems
- Fuzz testing and property-based testing
