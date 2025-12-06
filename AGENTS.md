# AGENTS.md

## Build & Test Commands

```bash
# Build
cargo build

# Build optimized release binary
cargo build --release

# Run all tests
cargo test

# Run a specific test
cargo test <test_name> -- --exact

# Format code
cargo fmt

# Lint (fail on warnings)
cargo clippy --all-targets --all-features -- -D warnings

# Run with debug logging
RUST_LOG=debug cargo run -- /path/to/project
```

---

## Codebase Overview

Rust 2025 project with a **pipeline-style architecture** and modular components.

| Path                     | Role                                        |
| ------------------------ | ------------------------------------------- |
| `src/main.rs`            | Entry point and orchestrator                |
| `src/lib.rs`             | Public library interface                    |
| `src/cli.rs`             | CLI argument parsing via `clap`             |
| `src/detect/mod.rs`      | Filesystem detector (respects `.gitignore`) |
| `src/introspect.rs`      | Plugin execution layer (subprocess control) |
| `src/cache.rs`           | Cache manager (`.cli/cache.json`)           |
| `src/plugin.rs`          | Plugin data types                           |
| `src/builtin_plugins.rs` | Built-in YAML plugin definitions            |
| `src/plugin_loader.rs`   | YAML plugin loader and validator            |
| `src/output.rs`          | JSON/text output formatter                  |
| `src/error.rs`           | Error enums and exit codes (0–6)            |
| `src/schema.rs`          | Data models and JSON schema                 |
| `src/subprocess.rs`      | Safe subprocess wrapper with timeouts       |

**Tests:**
`tests/` contains integration, fixture, and snapshot tests using the [`insta`](https://crates.io/crates/insta) crate.

---

## Code Style & Conventions

| Category         | Standard                                                                         |
| ---------------- | -------------------------------------------------------------------------------- |
| **Naming**       | `snake_case` for items; `CamelCase` for types                                    |
| **Formatting**   | Enforced via `cargo fmt`                                                         |
| **Linting**      | Zero warnings: `cargo clippy -- -D warnings`                                     |
| **Docs**         | Public APIs must include Rustdoc comments (`///`)                                |
| **Errors**       | Define with `thiserror`; readable `#[error("...")]` messages                     |
| **Testing**      | Use Arrange–Act–Assert; descriptive names (e.g., `test_detect_single_ecosystem`) |
| **Imports**      | Ordered: std → external → internal                                               |
| **Architecture** | Plugin-based, YAML-defined intents; deterministic, no external DBs               |
| **Commits**      | Format: `feat:`, `fix:`, `refactor:`, `test:`, or `docs:` prefixes               |

---

## Quick Reference for New Agents

| Task                           | Command                                    |
| ------------------------------ | ------------------------------------------ |
| Format & lint before commit    | `cargo fmt && cargo clippy -- -D warnings` |
| Run all integration tests      | `cargo test --test '*'`                    |
| Snapshot test update           | `cargo insta review && cargo insta accept` |
| Generate release binary        | `cargo build --release`                    |
| Debug run with verbose logging | `RUST_LOG=debug cargo run -- --verbose`    |

---

## Documentation

- **[CONTRIBUTING.md](docs/CONTRIBUTING.md)**: Architecture overview, testing strategy, style guide, and **adding new ecosystem support**
- **[ORCHESTRATOR.md](docs/ORCHESTRATOR.md)**: Detailed pipeline and orchestrator documentation
- **[ECOSYSTEM_REGISTRY.md](docs/ECOSYSTEM_REGISTRY.md)**: Plugin registry and ecosystem definitions
- **[ECOSYSTEM_BLUEPRINT.md](docs/ECOSYSTEM_BLUEPRINT.md)**: Blueprint for ecosystem design
