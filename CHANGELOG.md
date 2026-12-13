# Changelog

This project uses a rolling-release model on `main`. Each entry documents
a named version for reference; there are no release tags.

## [0.2.0] - 2025-01-01

### Added
- `[[bin]]` section in `Cargo.toml` so `cargo install` produces the `sigmaos-config` binary
- `tracing` / `tracing-subscriber` structured logging; controlled via `SIGMAOS_LOG` env var
- `--json` flag on `validate` and `show` subcommands for machine-readable output
- `src/json.rs` with `config_to_json` and `validate_result_to_json` helpers
- `VALID_WINDOW_MANAGERS`, `VALID_SHELLS`, `VALID_POWER_PROFILES` public constants in `src/schema.rs`
- `ProxyConfig::resolve_password()` — reads proxy password from an env var named by `password_env`
- Backward-compatible loading of old configs with a bare `password = "..."` field (logs `warn`, discards value)
- `password_env` validation: empty string is rejected
- Integration tests (`tests/integration.rs`): generate/validate, set/get, JSON output, legacy password
- Property-based tests (`tests/prop_tests.rs`) using `proptest`: TOML round-trip, default validates, atomic write, no-panic on arbitrary TOML
- CI pipeline (`.github/workflows/ci.yml`): `fmt`, `clippy`, `build`, `test`, `audit` jobs with `actions/cache`
- `COMPONENT.toml` updated with `[capabilities]` and `[cross_references]`
- Wiki pages: `Home.md`, `Architecture.md`, `Development.md`, `Changelog.md`

### Changed
- Replaced `log` / `env_logger` with `tracing` / `tracing-subscriber` throughout
- `ProxyConfig.password` renamed to `password_env` (holds env var name, not a value)
- Validator uses exported constants instead of inline arrays
- `generate_default_config` appends a comment showing `password_env` usage
- Version bumped to `0.2.0`

### Removed
- `log = "0.4"` and `env_logger = "0.10"` dependencies
- `anyhow = "1.0"` dependency (unused)

## [0.1.0] - 2024-12-02

### Added
- Initial SigmaOS config-system component
