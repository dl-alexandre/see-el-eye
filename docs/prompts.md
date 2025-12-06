Copy-paste parallel build prompts

Workstream A – Core Foundation

# Week 1–2
cargo new see-el-eye --bin
cd see-el-eye
cargo add clap thiserror tracing tracing-subscriber anyhow
# Implement:
#  - src/error.rs with thiserror definitions
#  - src/cli.rs with Clap parser (json, verbose, cache, timeout, path)
#  - src/main.rs wiring parse_args → Orchestrator::run
#  - basic logging via tracing_subscriber
cargo fmt && cargo clippy
cargo run -- --help

Workstream B – Plugin System

# Week 1–3
cargo add serde serde_yaml
# Implement:
#  - src/plugin.rs (Plugin, DetectionRules, IntrospectConfig, Intent)
#  - src/plugin_loader.rs with built-in YAML array
#  - builtin_plugins.rs containing Rust/Node/Python/Swift/Go YAMLs
# Validate YAML on load, no user overrides yet
cargo test --test plugin_loader

Workstream C – Detection Engine & Schema

# Week 1–3
cargo add walkdir ignore serde_json
# Implement:
#  - src/detect/mod.rs walking filesystem, matching manifest patterns
#  - src/schema.rs with ProjectMetadata, EcosystemMetadata, IntrospectionStatus
#  - embed static schema.json once per release
cargo test --test detector

Workstream D – Execution & Cache

# Week 2–4
cargo add wait-timeout sha2
# Implement:
#  - src/subprocess.rs using std::process::Command + wait_timeout
#  - src/introspect.rs executing plugin introspection sequentially
#  - src/cache.rs with per-ecosystem hashes and .cli/cache.json read/write
# Validate cache invalidation and timeout handling
cargo test --test execution

Workstream E – Formatter & Output

# Week 3–4
# Implement:
#  - src/output.rs with OutputFormatter {Pretty, Json}
#  - cli schema subcommand printing embedded schema.json
cargo add insta
cargo test --test formatter

Workstream F – Integration & Docs

# Week 3–4
mkdir -p tests/fixtures
# Add sample projects (Cargo.toml, package.json, etc.)
# Write end-to-end tests verifying detection, cache, deterministic JSON
cargo add --dev insta
cargo test --all
# Write README.md, CONTRIBUTING.md, CODEOWNERS

Workstream G – CI/CD & Cross-Platform

# Continuous Week 1–4
# .github/workflows/ci.yml
#   jobs: lint → test → build → release
# Targets: linux-musl, mac-darwin, aarch64-darwin, windows-gnu
# Use actions/setup-rust, cache cargo, and upload artifacts
# Verify path handling via tests

Post-MVP (v0.2+)

# After merge of all streams
#  - Add rayon for parallel detection
#  - Lazy cache invalidation per ecosystem
#  - Async introspection with Tokio
#  - User plugin overrides and config depth