# Release checklist

- Bump the version in `Cargo.toml`
- Update `CHANGELOG.md` (add if missing) with notable changes and dates
- Run `cargo fmt`
- Run `cargo clippy --all-targets --all-features -- -D warnings`
- Run `cargo test`
- Build release artifacts: `cargo build --release`
- Verify `schema.json` is current if schema changes were made
- Tag the release: `git tag v<version>` and push tags
- Publish binaries to the releases page
- Update the README installation links if needed

