# SigmaOS-config-system — Agent Status & Rules

## Current working status

- **Component:** SigmaOS-config-system
- **Description:** SigmaOS declarative configuration system
- **Implementation:** Rust crate — 10 source files, 2 test files
- **Version:** 0.2.0
- **Language:** Rust · **Maturity:** stable
- **Tests:** 38 tests (28 unit, 6 integration, 4 property-based) · **CI workflows:** 1 (`ci.yml`)
- **Working tree:** clean

## Connection status

- **Origin:** https://github.com/AaryanSinghChauhan09/SigmaOS-config-system.git
- **Registry:** declared in COMPONENTS.toml
- **Interconnect:** `tools-sigmaos.sh` present
- **Depends on:** `sigmaos-build-system`, `sigmaos-update-system`

## Domain: Declarative Configuration

This component owns the SigmaOS config schema and all config I/O. Changes to
the config schema require updating `src/schema.rs`, `src/validator.rs`, the
exported constants, and the `set_value`/`get_value` dispatch tables.

Key design rules for this domain:
- `password_env` stores an env var **name**, never a password value
- All writes go through `atomic_write`; never `fs::write` directly
- Use `tracing::info!` / `tracing::warn!`, never `println!` for logs
- `SIGMAOS_LOG` env var controls log output

## AI agent rules

Fleet-wide rules (apply to every change in this repo):

- SigmaOS-native code and docs only — no upstream project references;
  GPL-3.0-or-later; SigmaOS identity.
- `#![forbid(unsafe_code)]` at crate root.
- Real working code only; every change must build and pass tests before commit.
- AAA test pattern; run `cargo build`, `cargo test`,
  `cargo clippy -- -D warnings`, `cargo fmt` before committing.
- Keep `COMPONENT.toml`, `README.md`, `tools-sigmaos.sh`, and `AGENTS.md` current.
- Single `main` branch; feature branches only for work needing tests.
- Never commit secrets — env vars only.
