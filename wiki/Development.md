# Development

## Build & Test

```bash
# Build
cargo build

# Run all tests (unit + integration + property-based)
cargo test --all

# Format check
cargo fmt --check

# Lint
cargo clippy -- -D warnings

# Security audit
cargo audit --deny warnings
```

## Contribution Workflow

1. Branch from `main` with a descriptive name.
2. Make changes following the AI-agent rules below.
3. Run `cargo fmt && cargo clippy -- -D warnings && cargo test --all` locally.
4. Open a pull request to `main`; CI must be green.
5. Merge after review; no release tags — this is a rolling-release component.

## AI-Agent Rules (Declarative Config Domain)

### Domain

Declarative NixOS-style configuration management for SigmaOS.  The system
manages 11 config sections through a type-safe schema, atomic writes, and a
validated CLI.

### Mandatory Principles

- `#![forbid(unsafe_code)]` at both library and binary crate roots.
- Atomic writes for all config file mutations (`.tmp-<pid>` + rename via `src/atomic.rs`).
- Secret references: use `password_env` (env-var name) not plaintext passwords.
  No credential value is ever stored on disk or logged.
- Open/Closed validator: extend the allowed values list by updating
  `VALID_WINDOW_MANAGERS`, `VALID_SHELLS`, or `VALID_POWER_PROFILES` in
  `src/schema.rs` — no changes to validator logic required.
- Env-var overrides for external binary calls.
- AAA test pattern + FIRST properties; `proptest` for property-based tests.
- `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` must all pass before commit.
- No plaintext credentials anywhere in code, config, logs, or docs.
- SigmaOS identity only in user-facing output — no references to external tools or projects.

### Current Status

- 38 tests passing: 25 unit, 9 integration, 4 property-based.
- Clippy clean, `fmt` clean.
- CI: `fmt`, `clippy`, `build`, `test`, `audit` jobs.

### Known Gaps

- **Hot-reload**: `inotify`/polling-based config change detection without process restart — not yet implemented.
- **Config diff/merge**: showing which fields changed between two configs, or merging partial configs.
- **GUI editor**: a graphical front-end for the config system.
- **Schema versioning and migration**: automatic migration when the schema changes between versions.

## Project Structure

```
src/
  main.rs      — CLI binary entry point (sigmaos-config)
  lib.rs       — library crate root (#![forbid(unsafe_code)])
  config.rs    — ConfigManager: load, validate, generate, set, get
  schema.rs    — Config structs, VALID_* constants, ProxyConfig
  loader.rs    — ConfigLoader: TOML/JSON/YAML dispatch, load_str
  validator.rs — ConfigValidator: validation of all 11 sections
  atomic.rs    — atomic_write: .tmp-<pid> + fsync + rename
  json.rs      — config_to_json, validate_result_to_json
  error.rs     — ConfigError enum

tests/
  integration.rs — 9 integration tests (generate, validate, set/get, JSON)
  prop_tests.rs  — 4 property-based tests (P1–P4)
```
