# Changelog

This project uses a rolling-release model on `main`. Version numbers are
reference labels; there are no release tags.

## [0.2.0]

### Added
- `[[bin]]` entry in `Cargo.toml` → `sigmaos-config` binary
- `tracing` / `tracing-subscriber`; log level via `SIGMAOS_LOG`
- `--json` flag on `validate` and `show`
- `src/json.rs`: `config_to_json`, `validate_result_to_json`
- `VALID_WINDOW_MANAGERS`, `VALID_SHELLS`, `VALID_POWER_PROFILES` constants
- `ProxyConfig::resolve_password()` — reads password from named env var
- Backward-compat loading of `password = "..."` (warn + discard)
- `password_env` empty-string validation
- Integration tests and property-based tests
- CI pipeline with `fmt`, `clippy`, `build`, `test`, `audit` jobs
- `COMPONENT.toml` capabilities and cross-references

### Changed
- `log` / `env_logger` replaced by `tracing`
- `ProxyConfig.password` → `password_env`
- Validator uses exported constants
- Version → `0.2.0`

### Removed
- `log`, `env_logger`, `anyhow` dependencies

## [0.1.0]

- Initial component
