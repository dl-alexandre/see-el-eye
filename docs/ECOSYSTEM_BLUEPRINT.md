# Ecosystem Adoption Blueprint

Last synchronized with ECOSYSTEM_REGISTRY.md (v1.0)

This document outlines the strategy and patterns for adding support for new programming language ecosystems to see-el-eye. It serves as a blueprint for consistent ecosystem integration.

## Philosophy

The goal of see-el-eye is to provide a consistent interface for metadata and task introspection across all programming languages. Each ecosystem should feel familiar and consistent, while respecting the unique characteristics of each language's tooling.

## Core Principles

### 1. Standard Action Categories

Every ecosystem should support a consistent set of action categories:

#### Essential Actions (Required)
- **introspect**: Extract ecosystem metadata (mandatory, special intent, must not execute user code)
- **install**: Install dependencies
- **build**: Build the project
- **test**: Run tests

#### Development Actions (Recommended)
- **start**: Start/run the application (if applicable)
- **lint**: Lint code (if tooling exists)

#### Dependency Management (Recommended)
- **outdated**: Check for outdated dependencies
- **audit**: Security audit of dependencies

### 2. Action Naming Consistency

Actions should use ecosystem-agnostic names that map to ecosystem-specific commands:

- `install` → `npm install`, `cargo build`, `pip install`, `go mod download`
- `build` → `npm run build`, `cargo build`, `swift build`, `go build`
- `test` → `npm test`, `cargo test`, `pytest`, `go test`
- `outdated` → `npm outdated`, `cargo outdated`, `pip list --outdated`, `go list -u -m all`
- `audit` → `npm audit`, `cargo audit`, `pip-audit`, `govulncheck`

### 3. Command Structure

All commands must be specified as arrays, not shell strings:

```yaml
# ✅ Good
command:
  - npm
  - run
  - build

# ❌ Bad
command: ["npm run build"]
```

### 4. Introspect Requirements

The `introspect` intent is mandatory for all ecosystems and must:
- Use first-party metadata commands only
- Never execute user code or scripts
- Return machine-readable output (JSON preferred)
- Complete within reasonable time limits (see Timeout Reference Table for timeout guidelines)

## Ecosystem-Specific Patterns

### Node.js / JavaScript

**Manifest**: `package.json`

For implementation status, see registry entry for Node.js.

**Standard Actions**:
- `introspect`: `npm list --json --depth=0` (read-only metadata, does not modify lockfile)
- `install`: `npm install`
- `build`: `npm run build`
- `start`: `npm start`
- `test`: `npm test` (with multi-script support via `!` modifier)
- `lint`: `npm run lint`
- `outdated`: `npm outdated`
- `audit`: `npm audit`

**Special Features**:
- Test action supports multiple test scripts (e.g., `test`, `test:unit`, `test:integration`)
- When multiple test scripts exist, presents a menu
- `!` modifier on test action runs all test scripts

### Rust

**Manifest**: `Cargo.toml`, `Cargo.lock`

For implementation status, see registry entry for Rust.

**Standard Actions**:
- `build`: `cargo build`
- `test`: `cargo test`
- `outdated`: `cargo outdated` (requires `cargo-outdated` crate)
- `audit`: `cargo audit` (requires `cargo-audit` crate)

**Special Features**:
- `build!` modifier runs `cargo build --release` (release build)

### Python

**Manifest**: `pyproject.toml`, `setup.py`, `requirements.txt`

For implementation status, see registry entry for Python.

**Standard Actions**:
- `install`: `pip install --dry-run -r requirements.txt` (read-only check)
- `test`: `python -m pytest`
- `outdated`: `pip list --outdated`
- `audit`: `pip-audit` (requires `pip-audit` package)

**Note**: Python ecosystem is diverse (pip, poetry, pipenv). Start with pip, extend later.

### Go

**Manifest**: `go.mod`, `go.sum`

For implementation status, see registry entry for Go.

**Standard Actions**:
- `introspect`: `go env` (baseline metadata)
- `build`: `go build`
- `test`: `go test`
- `outdated`: `go list -u -m all`
- `audit`: `govulncheck ./...` (requires Go 1.18+)

**Note**: Go doesn't have a separate install step; dependencies are managed via `go mod`.

### Swift

**Manifest**: `Package.swift`

For implementation status, see registry entry for Swift.

**Standard Actions**:
- `build`: `swift build`
- `test`: `swift test`

**Note**: Swift Package Manager has limited dependency management tooling. No `outdated` intent until a real tool exists.

## Plugin Structure Template

```yaml
id: ecosystem-id
name: Ecosystem Name
ecosystem_language: Language Name
detection:
  files:
    - manifest-file.ext
  patterns:
    - '*.ext'
intents:
  introspect:
    command:
      - tool
      - metadata-command
    description: Get ecosystem metadata
    parse: json|lines|none
    timeout_seconds: 10
  install:
    command:
      - package-manager
      - install
    description: Install dependencies
    parse: none
    timeout_seconds: 300
  build:
    command:
      - build-tool
      - build
    description: Build project
    parse: none
    timeout_seconds: 300
  test:
    command:
      - test-runner
      - test
    description: Run tests
    parse: none
    timeout_seconds: 300
    extended_intent:
      modifier: "!"
      behavior: "Run all test variants (e.g., all test scripts)"
  outdated:
    command:
      - tool
      - outdated-command
    description: Check for outdated dependencies
    parse: none
    timeout_seconds: 60
  audit:
    command:
      - security-tool
      - audit-command
    description: Run security audit
    parse: none
    timeout_seconds: 120
```

**Note**: All `timeout_seconds` values are integers (seconds) without units. Omit `env` field when unused.

## Adding a New Ecosystem

### Step 1: Research

1. **Identify the manifest file(s)**: What file(s) uniquely identify this ecosystem?
2. **Identify the package manager**: What tool manages dependencies?
3. **Identify standard commands**: What are the common operations developers perform?
4. **Confirm first-party metadata command**: Verify that the ecosystem has a first-party command that produces JSON or machine-readable output for introspection (e.g., `cargo metadata`, `npm list --json`, `go env`)
5. **Check for tooling**: Are there standard tools for:
   - Dependency management
   - Building
   - Testing
   - Security auditing
   - Checking for outdated packages

### Step 2: Create the Plugin

1. Add a new constant in `src/builtin_plugins.rs` following the template above
2. Include at minimum: `introspect`, `install`, `build`, `test`
3. Add `outdated` and `audit` if tooling exists
4. Add ecosystem-specific actions if they're commonly used

### Step 3: Test

1. Create test fixtures in `tests/fixtures/`
2. Add detection tests
3. Verify each command returns exit code 0 and deterministic output
4. Verify error handling for missing tools

### Step 4: Validation Checklist

Before marking an ecosystem as complete, verify:

- [ ] Test fixtures created in `tests/fixtures/{ecosystem}-project/`
- [ ] Detection tests pass
- [ ] All intents tested individually
- [ ] Error handling verified for missing tools
- [ ] Documentation updated in this blueprint
- [ ] Registry entry updated with implementation status
- [ ] README examples added (if applicable)

### Step 5: Document

1. Update this blueprint with ecosystem-specific notes
2. Add examples to README if needed
3. Document any special features or limitations

## Extended Intents

Some ecosystems support extended intent behavior through modifiers and multi-script detection:

### The `!` Modifier Pattern

Some actions support a `!` modifier for extended functionality:
- **Test actions**: `test!` runs all test variants (e.g., all test scripts in package.json)
- **Build actions**: `build!` may run optimized/release builds

### Multi-Script Support

Some ecosystems (like Node.js) have multiple scripts for the same action type. When detected:
1. Present a menu of available options
2. Allow selection of individual scripts
3. Support `!` modifier to run all variants
4. Fall back to default if only one option exists

**Implementation**: Merge `!` modifier and multi-script behavior into a unified extended intent system. Check for `!` suffix in user input, provide alternative command or behavior, and document the modifier in action description.

## Tool Availability Considerations

Some tools may not be installed by default:

- **Rust**: `cargo-outdated` and `cargo-audit` are separate crates
- **Python**: `pip-audit` must be installed separately
- **Go**: `govulncheck` is part of Go 1.18+ but may need installation

**Strategy**: Include the actions anyway. If the tool is missing, return status: `ToolMissing` and provide clear error messages. Users can install the required tool to enable the action.


## Consistency Checklist

When adding a new ecosystem, ensure:

- [ ] Manifest file detection is accurate
- [ ] Introspect command returns useful metadata and does not execute user code
- [ ] Install action works for typical projects
- [ ] Build action produces expected output
- [ ] Test action runs the test suite
- [ ] Outdated action lists outdated packages (if tooling exists)
- [ ] Audit action checks for vulnerabilities (if tooling exists)
- [ ] Timeouts are appropriate for each action (see Timeout Reference Table)
- [ ] Error messages are clear when tools are missing
- [ ] JSON keys follow lowercase snake_case naming
- [ ] Documentation is updated

## Reference Implementations

| Ecosystem | Status | Key Features |
|-----------|--------|--------------|
| Node.js | ✅ Reference | Comprehensive action set, multi-script support, outdated/audit |
| Rust | ✅ Reference | Standard actions, modifier support, dependency checking |

## Anti-Patterns to Avoid

1. **Don't** create ecosystem-specific action names (e.g., `npm-install` instead of `install`)
2. **Don't** use shell strings for commands
3. **Don't** skip standard actions unless the action is inherently unsupported by the ecosystem
4. **Don't** hardcode paths or assume specific project structures
5. **Don't** ignore tool availability - document requirements

## Conclusion

This blueprint ensures that each ecosystem feels familiar while respecting its unique characteristics. By following these patterns, we create a consistent, predictable experience for developers working across multiple languages.

When in doubt, refer to the Node.js implementation as the reference, and adapt patterns to fit the ecosystem's conventions.

## Timeout Reference Table

Recommended timeout values (in seconds) for different action types:

| Action Type | Timeout (seconds) | Rationale |
|-------------|-------------------|------------|
| introspect | 5-10 | Metadata queries should be fast |
| install | 300 | Dependency installation can be slow |
| build | 300 | Builds can take time |
| test | 300 | Test suites vary in duration |
| outdated | 60 | Dependency checks are usually quick |
| audit | 120 | Security scans may take longer |

All timeout values are integers (seconds) without units in YAML configuration.

