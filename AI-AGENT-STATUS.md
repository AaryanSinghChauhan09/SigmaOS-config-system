# SigmaOS-config-system — Agent Status & Rules

_Generated from live repo state.  Regenerate rather than hand-editing;
per-repo truth lives in `COMPONENT.toml`, the registry, and git._

## Current working status

- **Component:** SigmaOS-config-system
- **Description:** SigmaOS declarative configuration system
- **Implementation:** Rust crate — 10 source files, 2 test files, ~1800 LOC
- **Language:** rust · **Maturity:** implemented
- **Tests:** 38 (25 unit, 9 integration, 4 property-based) · **CI workflows:** 1 (ci.yml)
- **Last commit:** feat: implement all 10 tasks (v0.2.0)
- **Working tree:** clean

## Connection status

- **Origin:** https://github.com/AaryanSinghChauhan09/SigmaOS-config-system.git
- **Unpushed commits:** 0
- **Registry:** declared in COMPONENTS.toml
- **Interconnect:** `tools-sigmaos.sh` present
- **Consumes:** SigmaOS-build-system, SigmaOS-update-system
- **Consumed by:** SigmaOS-security-hardening, SigmaOS-first-boot, SigmaOS-arch-system-optimizer

## AI agent rules for future development

**Domain:** Declarative NixOS-style configuration management for SigmaOS.

Fleet-wide rules (apply to every change in this repo):

- SigmaOS-native code and docs only — no upstream project references;
  GPL-3.0-or-later; SigmaOS identity.
- `#![forbid(unsafe_code)]` at both library and binary crate roots.
- NO DEMO & NO STUB — real working code only; every change must build and
  pass tests before commit.
- AAA test pattern; run `cargo build`, `cargo test --all`,
  `cargo clippy -- -D warnings`, `cargo fmt --check` before committing.
- Keep `COMPONENT.toml`, `README.md` (`## See Also`), `tools-sigmaos.sh`,
  and `AGENTS.md` truthful and current.
- Single `main` branch; feature branches only for work needing tests.
- Never commit secrets/keys/tokens — env vars or a secret manager only.

Domain-specific rules:

- Atomic writes: all config file mutations via `src/atomic.rs`.
- Secret references: `password_env` = env-var name, never the password value.
- Open/Closed validator: extend `VALID_*` constants in `src/schema.rs`.
- Structured logging: `tracing::info!`/`warn!`/`error!`; never log password-like values.
- JSON output: `--json` flag on `show` and `validate`; `src/json.rs` helpers.

Known gaps: hot-reload (inotify), config diff/merge, GUI editor, schema versioning.
