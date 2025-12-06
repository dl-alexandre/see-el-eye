# Ecosystem Registry

Registry version 1.0 (auto-synced with schema v1.0)

See `ECOSYSTEM_BLUEPRINT.md` for integration process and schema.

This document maintains a list of ecosystem candidates for future implementation in see-el-eye. This registry is separate from the blueprint to prevent documentation drift.

## Implementation Status

| Ecosystem | Status | Priority | Metadata Source | Manifest | Package Manager | Notes |
|-----------|--------|----------|-----------------|----------|-----------------|-------|
| Rust | ✅ implemented | - | `cargo metadata --format-version=1` | `Cargo.toml`, `Cargo.lock` | Cargo | Reference implementation |
| Node.js | ✅ implemented | - | `npm list --json --depth=0` | `package.json` | npm | Reference implementation |
| Python | ✅ implemented | - | `python -c "import sys; print(sys.version)"` | `pyproject.toml`, `setup.py`, `requirements.txt` | pip | Basic support |
| Go | ✅ implemented | - | `go env` | `go.mod`, `go.sum` | go mod | Basic support |
| Swift | ✅ implemented | - | `swift --version` | `Package.swift` | SwiftPM | Limited dependency tooling |
| Java | 🔄 planned | High | TBD | `pom.xml` (Maven), `build.gradle` (Gradle) | Maven, Gradle | Two major build systems |
| Ruby | 🔄 planned | High | TBD | `Gemfile`, `Gemfile.lock` | Bundler | - |
| PHP | 🔄 planned | High | TBD | `composer.json`, `composer.lock` | Composer | - |
| Dart | 🔄 planned | High | TBD | `pubspec.yaml`, `pubspec.lock` | Pub | - |
| C# (.NET) | 🔄 planned | Medium | TBD | `*.csproj`, `*.sln`, `project.json` | NuGet | - |
| Kotlin | 🔄 planned | Medium | TBD | `build.gradle.kts` | Gradle | Shares Gradle infrastructure |
| Scala | 🔄 planned | Medium | TBD | `build.sbt` | SBT | - |
| Elixir | 🔄 planned | Medium | TBD | `mix.exs`, `mix.lock` | Mix | - |
| R | 📋 research | Low | TBD | TBD | TBD | - |
| Haskell | 📋 research | Low | TBD | TBD | TBD | - |
| Clojure | 📋 research | Low | TBD | TBD | TBD | - |
| Erlang | 📋 research | Low | TBD | TBD | TBD | - |
| OCaml | 📋 research | Low | TBD | TBD | TBD | - |

**Status legend**: ✅ implemented, 🔄 planned, 📋 research, ❌ not planned

## Adding New Candidates

When adding a new ecosystem candidate:

1. Research the ecosystem's standard tooling
2. Document manifest files
3. Identify package manager
4. Check for security audit tools
5. Check for outdated dependency tools
6. Note any special considerations
7. Update implementation status table

