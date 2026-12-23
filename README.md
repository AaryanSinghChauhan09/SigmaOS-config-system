# SigmaOS Config System

Declarative configuration management for SigmaOS. Provides a typed schema,
validation, atomic writes, and a CLI for reading and writing every config field.

## Features

- **Declarative configuration** — define the full system state in TOML (or JSON/YAML)
- **Validation** — range, enum, and dependency checks on every field
- **Atomic writes** — no partially-written files; crash-safe
- **Structured logging** — `tracing` crate; controlled by `SIGMAOS_LOG`
- **JSON output** — `--json` flag on `show` and `validate` for scripting
- **No plaintext secrets** — proxy password stored as an env var name, never a value
- **Property-based tests** — `proptest` covers TOML round-trip and no-panic invariants

## Installation

```bash
cargo install --path .
```

## Subcommands

| Command | Description |
|---|---|
| `generate --output <dir>` | Write a default `config.toml` to `<dir>` |
| `load --file <path>` | Load, validate, and print a config file |
| `validate --file <path> [--json]` | Validate a config file; optionally emit `{"valid":...}` |
| `show [--file <path>] [--json]` | Print current config as pretty JSON |
| `set <key> <value> [--file <path>]` | Set a single config key |
| `get <key> [--file <path>]` | Print a single config value |

### Key examples

```bash
# Generate defaults
sigmaos-config generate --output ~/.config/sigmaos

# Validate
sigmaos-config validate --file ~/.config/sigmaos/config.toml
sigmaos-config validate --file ~/.config/sigmaos/config.toml --json

# Show
sigmaos-config show
sigmaos-config show --json | jq .desktop.theme

# Set / get
sigmaos-config set desktop.theme sigmaos-dark
sigmaos-config get desktop.theme
sigmaos-config set window_manager.type hyprland
sigmaos-config set power.power_profile balanced
```

## Environment Variables

| Variable | Description |
|---|---|
| `SIGMAOS_LOG` | Tracing filter (e.g. `info`, `debug`, `sigmaos_config_system=trace`) |
| `XDG_CONFIG_HOME` | Override default config directory |
| `SIGMAOS_PROXY_PASS` | Example env var for proxy password (name set via `password_env`) |

## Proxy Password

Never put a plaintext password in the config file. Set `password_env` to the
name of the environment variable that holds the password:

```toml
[network.proxy]
type_ = "http"
host = "proxy.example.com"
port = 8080
# password_env = "SIGMAOS_PROXY_PASS"  # set to env var name
```

Then export the secret separately:

```bash
export SIGMAOS_PROXY_PASS="$(secret-tool lookup proxy sigmaos)"
```

## Environment Variables

| Variable | Purpose | Default |
|---|---|---|
| `SIGMAOS_LOG` | Log level: `trace`, `debug`, `info`, `warn`, `error` | `warn` |
| `XDG_CONFIG_HOME` | Override config base directory | `~/.config` |
| `HOME` | Used to resolve `~/.config` when `XDG_CONFIG_HOME` is unset | system |
| `SIGMAOS_PROXY_PASS` | Example: set to proxy password value at runtime | — |

> `SIGMAOS_LOG` controls the `tracing` subscriber.  Set to `info` to see
> config generation and set-value events.

## Configuration Format

```toml
[desktop]
theme = "sigmaos-dark"
font_size = 12
transparency = 0.8
animations = true

[window_manager]
type_ = "hyprland"
layout = "dwindle"
gaps = 5

[shell]
type_ = "zsh"
history_size = 10000

# Proxy password: store the env var NAME here, never the password itself.
# [network.proxy]
# type_ = "http"
# host = "proxy.example.com"
# port = 8080
# password_env = "SIGMAOS_PROXY_PASS"  # set to env var name

[power]
power_profile = "balanced"
screen_timeout = 300

[security]
selinux = true
apparmor = false
```

Full schema reference is in the [wiki](wiki/Architecture.md).

## Valid Values

| Field | Accepted values |
|---|---|
| `window_manager.type_` | `hyprland` `sway` `i3` `dwm` `bspwm` `awesome` `qtile` `xmonad` |
| `shell.type_` | `zsh` `bash` `fish` `nushell` `xonsh` |
| `power.power_profile` | `power-saver` `balanced` `performance` |
| `updates.update_channel` | `stable` `beta` `nightly` |
| `logging.level` | `error` `warn` `info` `debug` `trace` |

## License

GPL-3.0-or-later

## What's next

- Regression-watch: keep parity audits green, respond to fleet issues, and document behavior changes in `wiki/`.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-build-system](https://github.com/AaryanSinghChauhan09/SigmaOS-build-system) — Build orchestration
- [SigmaOS-update-system](https://github.com/AaryanSinghChauhan09/SigmaOS-update-system) — Update management
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — Live ISO build from manifest
- [SigmaOS-bottles](https://github.com/AaryanSinghChauhan09/SigmaOS-bottles) — Application container management
