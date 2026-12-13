# Development

## Prerequisites

- Rust stable toolchain (1.70+)
- `rustfmt` and `clippy` components

```bash
rustup component add rustfmt clippy
```

## Build

```bash
cargo build
```

## Test

```bash
cargo test
```

This runs:
- 28 unit tests (schema, validator, atomic, loader, json)
- 6 integration tests (generate/validate, set/get, JSON output, legacy password)
- 4 property-based tests (TOML round-trip, default validates, atomic no-tmp, no-panic)

## Lint and format

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
```

Both must pass before committing.

## CI

The `.github/workflows/ci.yml` pipeline runs five jobs on every push to `main`:

| Job | Command |
|---|---|
| `fmt` | `cargo fmt --all -- --check` |
| `clippy` | `cargo clippy --all-targets -- -D warnings` |
| `build` | `cargo build --verbose` |
| `test` | `cargo test --verbose` |
| `audit` | `cargo audit` |

All jobs cache `~/.cargo/registry`, `~/.cargo/git`, and `target/` keyed on `Cargo.lock`.

## Logging

Set `SIGMAOS_LOG` to control output:

```bash
SIGMAOS_LOG=debug sigmaos-config validate --file config.toml
SIGMAOS_LOG=sigmaos_config_system=trace sigmaos-config generate
```

## Code rules

- `#![forbid(unsafe_code)]` — no unsafe blocks anywhere
- No hardcoded secrets — env vars only
- GPL-3.0-or-later license
- All file writes go through `atomic_write`
- `tracing` for all logging; `log` / `env_logger` are not used

## Contributing

1. Fork the repository
2. Create a feature branch
3. Run `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` — all must pass
4. Open a pull request against `main`
