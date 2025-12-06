# Requirements Document

## Introduction

See-El-Eye (cli) is a deterministic, non-executing project introspector that normalizes metadata across multiple programming language ecosystems into pipeable JSON output. It delivers normalized metadata to CI, editors, security tools, and onboarding workflows.

## Glossary

- **CLI Tool**: The See-El-Eye command-line interface binary
- **Ecosystem**: A programming language environment with its associated build tools (e.g., Rust with Cargo, Node with npm)
- **Detector/Introspector**: A component that identifies which ecosystems are present and extracts metadata using first-party tools
- **Intent**: A normalized action that can be performed (build, test, run, lint, format, etc.)
- **Plugin**: A YAML-based declarative configuration that defines how to detect and introspect an ecosystem
- **Manifest File**: Ecosystem-specific configuration files (e.g., Cargo.toml, package.json, go.mod)

## Requirements

### Requirement 1

**User Story:** As a developer onboarding to a new project, I want to see all available commands in one place, so that I can understand project capabilities quickly

#### Acceptance Criteria

1. WHEN the CLI Tool is invoked without arguments in a project directory, it SHALL display a human-readable summary of detected ecosystems and available intents
2. The summary SHALL be 20 lines or fewer for typical projects

### Requirement 2

**User Story:** As a CI engineer, I want to query project metadata as JSON, so that I can dynamically generate build scripts without hard-coding tool names

#### Acceptance Criteria

1. WHEN the CLI Tool is invoked with the --json flag, it SHALL output a valid JSON document conforming to a versioned schema
2. It SHALL include ecosystem name, detected manifest files, and normalized intents in the JSON output
3. It SHALL include a schema version field in every JSON output
4. The schema URL SHALL be `https://see-el-eye.dev/schema/v1.json` for discoverability
5. The `cli schema` subcommand SHALL output the current versioned JSON schema to STDOUT

### Requirement 3

**User Story:** As a security scanner operator, I want to introspect all ecosystems, so that I can audit dependencies across polyglot projects efficiently

#### Acceptance Criteria

1. THE CLI Tool SHALL operate in read-only mode by default without executing any build commands or scripts
2. WHEN introspecting an ecosystem, it SHALL use only first-party metadata tools (cargo metadata, npm list, poetry export, etc.)
3. IF a first-party tool is not available (not installed or not on PATH), THEN it SHALL report the ecosystem as detected, include the missing tool name, and mark introspection as unavailable via an `introspection_status` field

### Requirement 4

**User Story:** As a tool developer, I want to add support for new ecosystems without writing Rust code, so that I can extend the CLI Tool through declarative configuration

#### Acceptance Criteria

1. THE CLI Tool SHALL load plugin definitions from YAML files in a designated plugins directory
2. WHERE a Plugin defines detection rules, it SHALL use those rules to identify the ecosystem
3. WHERE a Plugin defines introspection commands, it SHALL execute those commands to extract metadata
4. The initial release SHALL ship built-in plugins matching core ecosystems (Rust, Node, Python, Swift, Go)
5. WHEN a Plugin file is added or modified, it SHALL recognize the changes without recompilation
6. Plugin load order SHALL be: repository `.cli/plugins/` > user config > built-ins
7. THE CLI Tool SHALL provide a documented Plugin contract specifying required and optional fields
8. It SHALL validate Plugin YAML files on load and report clear error messages for invalid configurations

### Requirement 5

**User Story:** As a developer working on a large monorepo, I want cached introspection results, so that I can avoid repeated expensive metadata queries

#### Acceptance Criteria

1. WHERE the --cache flag is provided, THE CLI Tool SHALL persist introspection results in a project-scoped .cli/cache.json file
2. It SHALL invalidate cached results when any detected Manifest File is modified
3. It SHALL use content hashing of Manifest Files to determine cache validity
4. The cache file SHALL include schema version and manifest hashes for validation on load
5. It SHALL store cache files in a location that can be safely added to .gitignore

### Requirement 6

**User Story:** As a cross-platform developer, I want the CLI Tool to work identically on Linux, macOS, and Windows, so that I can use the same tool across all development environments

#### Acceptance Criteria

1. THE CLI Tool SHALL produce identical JSON output on Linux, macOS, and Windows for the same project
2. It SHALL be distributed as a single static binary with no runtime dependencies
3. It SHALL handle path separators and line endings correctly on all supported platforms

### Requirement 7

**User Story:** As an operator, I want the CLI Tool to handle errors gracefully, so that I can rely on it in production environments

#### Acceptance Criteria

1. All errors SHALL produce non-zero exit code and clear user-facing message indicating the cause of failure
2. THE CLI Tool SHALL recover gracefully from missing or malformed Manifest Files
3. It SHALL log diagnostic information when the --verbose flag is provided

## Non-Functional Requirements

### Performance

1. THE CLI Tool SHALL complete detection within 500 milliseconds for projects with fewer than 10,000 files
2. WHEN cached results are valid, it SHALL return results in under 100 milliseconds
3. Memory usage SHALL remain bounded and not grow with project size beyond manifest count

### Reliability

1. THE CLI Tool SHALL produce zero panics in release builds
2. All errors SHALL map to `anyhow::Result` or equivalent error handling

### Security

1. THE CLI Tool SHALL NOT execute external code except first-party metadata tools
2. Subprocess commands SHALL use explicit argument vectors with no string interpolation
3. It SHALL sanitize all subprocess input to prevent command injection
4. Subprocess execution SHALL timeout after 30 seconds by default, configurable via `--timeout <secs>`

## Future Extensions

### Command Execution

Execution of detected commands via `--exec` flag may be considered for a future release as a separate subcommand with explicit warnings.

### File Watching

File system watching via `--watch` flag may be considered for editor plugin integration in a future release.
