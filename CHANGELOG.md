# Changelog

All notable changes to `SigmaOS-config-system` are documented here.
This project follows [Keep a Changelog](https://keepachangelog.com/en/1.0.0/).

> **Rolling-release note:** No GitHub release tags are created for this
> component.  Changes go directly to `main`.

---

## [0.2.0] - 2024-12-13

### Added

- `[[bin]]` section in `Cargo.toml` with explicit binary name `sigmaos-config`.
- `tracing` / `tracing-subscriber` logging; log level controlled by `SIGMAOS_LOG`
  environment variable (values: `trace`, `debug`, `info`, `warn`, `error`).
- `--json` flag for `show` and `validate` subcommands (machine-readable output).
- `pub const VALID_WINDOW_MANAGERS`, `VALID_SHELLS`, `VALID_POWER_PROFILES` in
  `src/schema.rs` (Open/Closed validator extension point).
- `ProxyConfig::password_env` field (env-var reference); `ProxyConfig::new()`
  constructor; `ProxyConfig::resolve_password()` runtime resolver.
- `src/json.rs` with `config_to_json` and `validate_result_to_json` helpers.
- Integration tests (`tests/integration.rs`): 9 tests covering generate→validate,
  set→get, `--json` output, and legacy password backward-compat.
- Property-based tests (`tests/prop_tests.rs`): 4 `proptest` properties (P1–P4).
- `COMPONENT.toml`: `[cross_references]` with `consumes`/`consumed_by`;
  `[capabilities]`; `[maturity]` with `test_evidence`.
- `wiki/` directory with six pages: `Home.md`, `Architecture.md`,
  `Development.md`, `Schema.md`, `Secret-References.md`, `Changelog.md`.
- GitHub Actions CI workflow (`.github/workflows/ci.yml`) with jobs `fmt`,
  `clippy`, `build`, `test`, `audit`.

### Changed

- `Cargo.toml` version bumped to `0.2.0`.
- `log` / `env_logger` removed from `[dependencies]`; replaced by `tracing`.
- `ProxyConfig.password: Option<String>` renamed to `password_env: Option<String>`.
  Loading a config file containing a bare `password =` key emits a `warn!` log
  and silently ignores the value (backward-compatible).
- Validator methods `validate_window_manager`, `validate_shell`, `validate_power`
  now read from the exported constants instead of inline arrays.
- `generate_default_config` appends a commented `password_env` placeholder; no
  plaintext password is ever written.
- `README.md` updated with full subcommand reference, env vars, and `## See Also`
  with four downstream component links.

### Security

- Plaintext `password` field removed from `ProxyConfig`; passwords are never
  stored on disk — only the name of an environment variable is stored.
- `ConfigValidator` rejects `password_env = ""` (empty string).
- `#![forbid(unsafe_code)]` enforced at both library and binary crate roots.

---

## [0.1.0] - 2024-12-02

### Added

- Initial SigmaOS config-system component: atomic writes, TOML/JSON/YAML
  loading, schema validation across 11 config sections, and
  `load/validate/generate/show/set/get` CLI subcommands.
