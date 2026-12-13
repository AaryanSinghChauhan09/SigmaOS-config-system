# SigmaOS Config System

`SigmaOS-config-system` is the declarative configuration engine for SigmaOS.
It manages 11 configuration sections (desktop, window manager, terminal, shell,
network, power, accessibility, performance, security, updates, logging) through
a type-safe Rust library and a `sigmaos-config` CLI binary.

## Quick Start

```bash
# Generate a default configuration file
sigmaos-config generate --output ~/.config/sigmaos

# Validate a configuration file
sigmaos-config validate --file ~/.config/sigmaos/config.toml

# Show the current configuration
sigmaos-config show

# Show configuration as JSON (for scripting)
sigmaos-config show --json

# Set a value
sigmaos-config set desktop.theme sigmaos-dark

# Get a value
sigmaos-config get desktop.theme
```

## Environment Variables

| Variable | Purpose | Default |
|---|---|---|
| `SIGMAOS_LOG` | Log level (`trace`, `debug`, `info`, `warn`, `error`) | `warn` |
| `SIGMAOS_PROXY_PASS` | Proxy password (env var name stored in config, value here) | — |
| `XDG_CONFIG_HOME` | Override config directory base | `~/.config` |

## Navigation

- [Architecture](Architecture.md) — module map, data flow, cross-component diagram
- [Development](Development.md) — build/test, contribution, AI-agent rules
- [Schema](Schema.md) — all 11 config sections and their fields
- [Secret References](Secret-References.md) — how to use `password_env`
- [Changelog](Changelog.md) — version history

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
- [SigmaOS-security-hardening](https://github.com/AaryanSinghChauhan09/SigmaOS-security-hardening)
- [SigmaOS-first-boot](https://github.com/AaryanSinghChauhan09/SigmaOS-first-boot)
- [SigmaOS-arch-system-optimizer](https://github.com/AaryanSinghChauhan09/SigmaOS-arch-system-optimizer)
