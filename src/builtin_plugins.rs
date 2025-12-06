pub const RUST_PLUGIN_YAML: &str = r#"id: rust
name: Rust
language: Rust
detection:
  files:
    - Cargo.toml
    - Cargo.lock
  patterns: null
intents:
  introspect:
    command:
      - cargo
      - metadata
      - --quiet
      - --no-deps
      - --offline
      - --format-version
      - '1'
    description: Get Rust project metadata
    parse: json
    timeout_seconds: 10
    env: null
  build:
    command:
      - cargo
      - build
    description: Build Rust project
    parse: none
    timeout_seconds: 300
    env: null
  test:
    command:
      - cargo
      - test
    description: Run Rust tests
    parse: none
    timeout_seconds: 300
    env: null
  outdated:
    command:
      - cargo
      - outdated
    description: Check for outdated dependencies
    parse: none
    timeout_seconds: 60
    env: null
  audit:
    command:
      - cargo
      - audit
    description: Run security audit on dependencies
    parse: none
    timeout_seconds: 120
    env: null
"#;

pub const NODE_PLUGIN_YAML: &str = r#"id: node
name: Node.js
language: JavaScript
detection:
  files:
    - package.json
  patterns:
    - '*.js'
    - '*.jsx'
    - '*.ts'
    - '*.tsx'
intents:
  introspect:
    command:
      - node
      - -e
      - console.log(JSON.stringify({engine:'node',version:process.version}))
    description: Get Node.js information
    parse: json
    timeout_seconds: 5
    env: null
  install:
    command:
      - npm
      - install
    description: Install Node dependencies
    parse: none
    timeout_seconds: 300
    env: null
  build:
    command:
      - npm
      - run
      - build
    description: Build Node.js project
    parse: none
    timeout_seconds: 300
    env: null
  start:
    command:
      - npm
      - start
    description: Start Node.js application
    parse: none
    timeout_seconds: 300
    env: null
  test:
    command:
      - npm
      - test
    description: Run Node.js tests
    parse: none
    timeout_seconds: 300
    env: null
  lint:
    command:
      - npm
      - run
      - lint
    description: Lint Node.js code
    parse: none
    timeout_seconds: 300
    env: null
  outdated:
    command:
      - npm
      - outdated
    description: Check for outdated dependencies
    parse: none
    timeout_seconds: 60
    env: null
  audit:
    command:
      - npm
      - audit
    description: Run security audit on dependencies
    parse: none
    timeout_seconds: 120
    env: null
"#;

pub const PYTHON_PLUGIN_YAML: &str = r#"id: python
name: Python
language: Python
detection:
  files:
    - setup.py
    - pyproject.toml
    - requirements.txt
  patterns:
    - '*.py'
intents:
  introspect:
    command:
      - python
      - -c
      - import sys; print(sys.version)
    description: Get Python version
    parse: lines
    timeout_seconds: 5
    env: null
  install:
    command:
      - pip
      - install
      - -r
      - requirements.txt
    description: Install Python dependencies
    parse: none
    timeout_seconds: 300
    env: null
  test:
    command:
      - python
      - -m
      - pytest
    description: Run Python tests
    parse: none
    timeout_seconds: 300
    env: null
  outdated:
    command:
      - pip
      - list
      - --outdated
    description: Check for outdated dependencies
    parse: none
    timeout_seconds: 60
    env: null
  audit:
    command:
      - pip-audit
    description: Run security audit on dependencies
    parse: none
    timeout_seconds: 120
    env: null
"#;

pub const SWIFT_PLUGIN_YAML: &str = r#"id: swift
name: Swift
language: Swift
detection:
  files:
    - Package.swift
  patterns:
    - '*.swift'
intents:
  introspect:
    command:
      - swift
      - --version
    description: Get Swift version
    parse: lines
    timeout_seconds: 5
    env: null
  build:
    command:
      - swift
      - build
    description: Build Swift package
    parse: none
    timeout_seconds: 300
    env: null
  test:
    command:
      - swift
      - test
    description: Run Swift tests
    parse: none
    timeout_seconds: 300
    env: null
  outdated:
    command:
      - swift
      - package
      - show-dependencies
    description: Show package dependencies
    parse: none
    timeout_seconds: 60
    env: null
"#;

pub const GO_PLUGIN_YAML: &str = r#"id: go
name: Go
language: Go
detection:
  files:
    - go.mod
    - go.sum
  patterns:
    - '*.go'
intents:
  introspect:
    command:
      - go
      - version
    description: Get Go version
    parse: lines
    timeout_seconds: 10
    env: null
  build:
    command:
      - go
      - build
    description: Build Go project
    parse: none
    timeout_seconds: 300
    env: null
  test:
    command:
      - go
      - test
    description: Run Go tests
    parse: none
    timeout_seconds: 300
    env: null
  outdated:
    command:
      - go
      - list
      - -u
      - -m
      - all
    description: Check for outdated dependencies
    parse: none
    timeout_seconds: 60
    env: null
  audit:
    command:
      - govulncheck
      - ./...
    description: Run security audit on dependencies
    parse: none
    timeout_seconds: 120
    env: null
"#;

pub fn builtin_plugins() -> Vec<&'static str> {
    vec![
        RUST_PLUGIN_YAML,
        NODE_PLUGIN_YAML,
        PYTHON_PLUGIN_YAML,
        SWIFT_PLUGIN_YAML,
        GO_PLUGIN_YAML,
    ]
}
