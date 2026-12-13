# SigmaOS Config System — Wiki

Welcome to the documentation for `sigmaos-config-system`, the declarative
configuration manager for SigmaOS.

## Pages

- [Architecture](Architecture.md) — schema structure, module overview, design decisions
- [Development](Development.md) — build, test, contributing guidelines
- [Changelog](Changelog.md) — version history

## Quick start

```bash
# Generate a default config
sigmaos-config generate --output ~/.config/sigmaos

# Validate it
sigmaos-config validate --file ~/.config/sigmaos/config.toml

# Read a value
sigmaos-config get desktop.theme

# Write a value
sigmaos-config set desktop.theme sigmaos-dark
```

## Environment variables

| Variable | Purpose |
|---|---|
| `SIGMAOS_LOG` | Tracing filter string (e.g. `info`, `debug`) |
| `XDG_CONFIG_HOME` | Override for config directory resolution |

## Key invariants

- No unsafe code (`#![forbid(unsafe_code)]`)
- Proxy passwords are never stored; only the env var name is kept
- All file writes are atomic (write to `.tmp-<pid>`, then rename)
- `SIGMAOS_LOG` controls log verbosity; nothing is printed by default
