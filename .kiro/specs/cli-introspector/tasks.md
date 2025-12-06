# Implementation Plan

## Current Status

Most foundational components are complete. The remaining work focuses on:
1. Wiring components together in the orchestrator
2. Aligning plugin system with design requirements
3. Documentation and CI/CD setup

---

- [x] 1. Set up project structure and core types
  - Initialize standard Cargo layout with `src/` modules and `crate-type = ["bin"]`
  - Add `cargo fmt` and `clippy` configuration for consistent style
  - Define core error types in `src/error.rs` with `thiserror`
  - Define `Result<T>` type alias
  - _Requirements: 1.1, 1.2_

- [x] 2. Implement CLI argument parsing
  - Add `clap` dependency with derive feature
  - Create `Command` enum with `Run(CliArgs)` and `Schema` variants
  - Create `CliArgs` struct with flags (json, verbose, cache, timeout, path)
  - Implement `parse_args()` function
  - Add `--version` and `--help` smoke tests
  - _Requirements: 1.3, 2.2_

- [x] 3. Add cross-platform support and path handling
  - Handle path separators correctly (use `PathBuf` and `Path`)
  - Normalize paths in JSON output (use `/`)
  - Implement path utilities for cross-platform compatibility
  - Cross-platform verification automated via CI (see task 14)
  - _Requirements: 2.1, 3.1_

- [x] 4. Implement error handling and logging
  - Map all errors to appropriate exit codes
  - Implement verbose logging with `tracing` and `tracing-subscriber` for structured verbosity
  - Ensure graceful degradation (continue on single ecosystem failure)
  - Add diagnostic output for `--verbose` flag
  - All errors go to STDERR, structured output to STDOUT
  - _Requirements: 1.2, 2.3, 3.2_

- [x] 5. Implement plugin system
  - [x] 5.1 Define plugin data structures
    - Create `Plugin`, `DetectionRules`, `IntrospectConfig`, `Intent` structs
    - Define `OutputParser` enum (Json, Lines, None)
    - Add `serde` and `serde_yaml` dependencies
    - _Requirements: 4.1, 4.2_

  - [x] 5.2 Implement plugin loader
    - Create `PluginLoader` struct
    - Built-in plugins embedded as `const &'static str` array (no `lazy_static!`)
    - Add YAML validation logic
    - User plugin override deferred to v0.2; focus on built-ins only
    - _Requirements: 4.1, 4.3_

  - [x] 5.3 Create built-in plugins
    - Create `builtin_plugins.rs` with `const` array of `&str` containing YAML content
    - Define Rust plugin (Cargo.toml detection, `cargo metadata` introspection)
    - Define Node plugin (package.json detection, `npm list` introspection)
    - Define Python plugin (pyproject.toml/setup.py detection)
    - Define Swift plugin (Package.swift detection)
    - Define Go plugin (go.mod detection)
    - _Requirements: 4.2, 4.3_

- [x] 6. Implement detector engine
  - [x] 6.1 Create detector core
    - Implement `Detector` struct with lifetime parameters
    - Add `walkdir` and `ignore` crate dependencies for file system traversal
    - Use `ignore` crate for `.gitignore` handling (no manual logic)
    - Implement file system traversal with fixed depth limit (10 for MVP)
    - Match files against plugin detection patterns
    - _Requirements: 5.1, 5.2_

- [x] 7. Implement data models and schema
  - Define `ProjectMetadata` and `EcosystemMetadata` structs
  - Implement `IntrospectionStatus` enum with variants (Success, ToolMissing, ParseFailed, Timeout, Failed)
  - Add schema version constant
  - Use canonical JSON serializer (e.g., `serde_json` with `BTreeMap`) for deterministic output
  - Embed static `schema.json` file (generated once per release, not every build)
  - _Requirements: 2.1, 3.1, 6.1_

- [x] 8. Implement execution layer
  - [x] 8.1 Create subprocess execution
    - Use synchronous `std::process::Command` for MVP (defer async/Tokio to later)
    - Add timeout handling using `wait_timeout` crate or similar
    - Capture stdout/stderr separately
    - Return structured results with exit codes
    - Assert working directory confinement
    - _Requirements: 6.2, 6.3_

  - [x] 8.2 Implement introspection logic
    - Create `ExecutionLayer` struct
    - Check tool availability on PATH
    - Execute introspection commands from plugins sequentially
    - Parse output according to `OutputParser`
    - Return `IntrospectionResult` with status variants
    - Handle errors gracefully without stopping other introspections
    - _Requirements: 6.1, 6.2, 6.3_

- [x] 9. Implement cache manager
  - [x] 9.1 Create cache data structures
    - Define cache file format with schema version and per-ecosystem manifest hashes
    - Implement SHA-256 hashing using `sha2` crate
    - Create `CacheManager` struct with per-ecosystem sub-keys (TODO: partial invalidation for v0.2)
    - _Requirements: 7.1, 7.2_

  - [x] 9.2 Implement cache operations
    - Implement `load()` to read cache from `.cli/cache.json`
    - Implement `save()` to write cache
    - Implement `is_valid()` with full invalidation for v0.1
    - Add `--cache-clear` flag and integration test (no manual deletion)
    - _Requirements: 7.1, 7.2, 7.3_

- [x] 10. Implement output formatter
  - [x] 10.1 Create formatter core
    - Implement `OutputFormatter` struct with `OutputMode` enum
    - Implement pretty format with full human-readable output (no truncation; rely on pager if needed)
    - Implement JSON format with schema version
    - Include schema URL in JSON output
    - _Requirements: 2.2, 3.1_

  - [x] 10.2 Add schema command
    - Implement `cli schema` subcommand that outputs embedded `schema.json` to STDOUT
    - _Requirements: 2.2_

- [ ] 11. Refactor plugin system to match design specification
  - [ ] 11.1 Update plugin data structures
    - Modify `DetectionRules` to use `files` field (manifest patterns like "Cargo.toml") instead of `file_extensions`
    - Update `IntrospectConfig` to use `command` as Vec<String> (not separate command/args)
    - Add `parse` field to `IntrospectConfig` with `ParseStrategy` enum (Json, Lines)
    - Add `timeout_seconds` and `env` fields to `IntrospectConfig`
    - Update `Intent` to be a struct with `command: Vec<String>` and optional `description`
    - _Requirements: 4.1, 4.2_

  - [ ] 11.2 Update built-in plugins to match design
    - Rewrite all 5 built-in plugin YAMLs to use manifest file detection (e.g., "Cargo.toml", "package.json")
    - Update introspection commands to match design spec (e.g., `cargo metadata --format-version=1 --no-deps`)
    - Add proper intents for each ecosystem (build, test, run, etc.)
    - Remove file_extensions and shebang detection (focus on manifest files only)
    - _Requirements: 4.2, 4.3_

  - [ ] 11.3 Update detector to use plugin manifest patterns
    - Modify `Detector` to accept plugins and match against their `detect.files` patterns
    - Remove hardcoded `MANIFEST_PATTERNS` constant
    - Return `DetectionResult` with ecosystem, manifest files, and associated plugin
    - _Requirements: 5.1, 5.2_

- [ ] 12. Implement complete orchestrator workflow
  - [ ] 12.1 Wire detection and introspection
    - Load plugins using `PluginLoader::load_builtin_plugins()`
    - Run detection using `Detector` with loaded plugins
    - For each detected ecosystem, run introspection using `PluginIntrospector`
    - Handle tool availability checks (mark as ToolMissing if command not found)
    - Gracefully continue on single ecosystem failure
    - _Requirements: 1.1, 6.1, 6.2_

  - [ ] 12.2 Integrate caching
    - Check cache validity before running introspection (if `--cache` flag enabled)
    - Use cached results when valid
    - Save introspection results to cache after successful execution
    - Support `--cache-clear` flag to invalidate cache
    - _Requirements: 7.1, 7.2, 7.3_

  - [ ] 12.3 Implement output formatting
    - Build `ProjectMetadata` from detection and introspection results
    - Format output using `OutputFormatter` based on CLI format flag
    - Ensure JSON output includes schema version and conforms to schema
    - Implement human-readable pretty format showing detected ecosystems and intents
    - Write all output to STDOUT, errors to STDERR
    - _Requirements: 2.2, 3.1_

  - [ ] 12.4 Add error handling and exit codes
    - Map all error types to appropriate exit codes
    - Ensure graceful degradation (partial results on ecosystem failures)
    - Add verbose logging throughout orchestrator workflow
    - Validate timeout and path arguments
    - _Requirements: 1.2, 2.3, 3.2_

- [x] 13. Create integration tests
  - Use real fixture directories in `tests/fixtures/` (not `include_bytes!`)
  - Write end-to-end tests covering:
    - Detection for each ecosystem
    - Multi-ecosystem projects
    - Cache behavior and `--cache-clear`
    - Error scenarios (missing tools, timeouts, malformed manifests)
    - Deterministic JSON output (byte-identical)
  - Add JSON snapshot testing using `insta` crate
  - Verify `cargo test --all` covers all test categories
  - _Requirements: All_

- [ ] 14. Add end-to-end integration tests
  - Create fixture directories with real project structures for each ecosystem
  - Test full orchestrator workflow: detection → introspection → cache → output
  - Test multi-ecosystem monorepo scenarios
  - Test cache hit/miss scenarios with manifest changes
  - Test error scenarios: missing tools, timeouts, malformed manifests
  - Add snapshot tests for JSON output determinism using `insta` crate
  - _Requirements: All_

- [ ] 15. Add documentation
  - Write comprehensive README.md with installation, usage, and examples
  - Document all CLI flags and subcommands
  - Add examples for common use cases (CI integration, editor plugins, etc.)
  - Document exit codes and error handling
  - Add CONTRIBUTING.md with development setup instructions
  - Document plugin system and how to extend with new ecosystems
  - _Requirements: 2.2, 3.1_

- [ ] 16. Set up CI/CD and releases
  - Create GitHub Actions workflow: lint → test → build → release
  - Use `dtolnay/rust-toolchain` for Rust setup
  - Add multi-platform build targets (Linux musl, macOS x64/ARM, Windows)
  - Build static binaries for distribution
  - Automate cross-platform testing
  - Set up release automation with version tagging
  - _Requirements: 3.2_

- [ ] 17. Post-MVP roadmap (v0.2+)
  - Add parallel detection using `rayon`
  - Implement lazy cache invalidation (per-ecosystem)
  - User plugin override support (repository and user config plugins)
  - Configurable depth limit for file system traversal
  - Async execution with Tokio for concurrent introspection
  - Note: Fuzz testing, `--exec` subcommand, and Query DSL belong in separate v0.2 spec
