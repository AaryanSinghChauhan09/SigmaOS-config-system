# SigmaOS Config System

Declarative, NixOS-inspired configuration management for SigmaOS.  Manages
11 configuration sections through a type-safe Rust library and a
`sigmaos-config` CLI binary.

## Features

- **Declarative Configuration** — define system configuration declaratively in TOML, JSON, or YAML.
- **Schema Validation** — type-safe validation with clear error messages.
- **Atomic Writes** — config files are written via `.tmp-<pid>` + rename; never partial.
- **Secret References** — proxy passwords stored as env-var names, never plaintext.
- **JSON Output** — `--json` flag on `show` and `validate` for scripting.
- **Open/Closed Validator** — extend allowed values via `VALID_*` constants; no logic changes needed.
- **Structured Logging** — `tracing`-based logs, controlled by `SIGMAOS_LOG`.

## Installation

```bash
cargo install --git https://github.com/AaryanSinghChauhan09/SigmaOS-config-system sigmaos-config
```

## Usage

### Generate Default Configuration

```bash
sigmaos-config generate --output ~/.config/sigmaos
```

### Load Configuration

```bash
sigmaos-config load --file ~/.config/sigmaos/config.toml
```

### Validate Configuration

```bash
# Human-readable
sigmaos-config validate --file ~/.config/sigmaos/config.toml

# Machine-readable JSON
sigmaos-config validate --file ~/.config/sigmaos/config.toml --json
# Output: {"valid":true}
# or:     {"valid":false,"error":"Font size must be between 6 and 72"}
```

### Show Configuration

```bash
# Human-readable (pretty JSON)
sigmaos-config show

# Machine-readable JSON
sigmaos-config show --json
```

### Set a Configuration Value

```bash
sigmaos-config set desktop.theme sigmaos-dark
sigmaos-config set window_manager.type hyprland
sigmaos-config set terminal.font_size 14
sigmaos-config set power.power_profile performance
```

### Get a Configuration Value

```bash
sigmaos-config get desktop.theme
sigmaos-config get window_manager.type
sigmaos-config get terminal.font_size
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

### TOML Example

```toml
[desktop]
theme = "sigmaos-dark"
icon_theme = "Papirus-Dark"
cursor_theme = "Bibata-Modern-Amber"
wallpaper = "/usr/share/sigmaos/wallpapers/default.jpg"
font_family = "Inter"
font_size = 12
transparency = 0.8
animations = true
animation_speed = "normal"

[window_manager]
type_ = "hyprland"
layout = "dwindle"
gaps = 5
border_size = 2
focus_follows_mouse = true
mouse_warping = false

[terminal]
emulator = "kitty"
font_family = "JetBrains Mono"
font_size = 12
color_scheme = "sigmaos-dark"
opacity = 0.95
padding = 10
cursor_style = "block"
cursor_blink = true

[shell]
type_ = "zsh"
prompt_theme = "sigmaos"
history_size = 10000
auto_complete = true
syntax_highlighting = true
plugins = ["zsh-autosuggestions", "zsh-syntax-highlighting"]

[network]
hostname = "sigmaos"
domain = "local"
dns_servers = ["8.8.8.8", "8.8.4.4"]

# Proxy password: store the env var NAME here, never the password itself.
# [network.proxy]
# type_ = "http"
# host = "proxy.example.com"
# port = 8080
# password_env = "SIGMAOS_PROXY_PASS"  # set to env var name

[power]
power_profile = "balanced"
screen_timeout = 300
sleep_timeout = 600
hibernate_timeout = 1800
battery_saver = false
auto_brightness = true

[accessibility]
screen_reader = false
high_contrast = false
large_text = false
text_scale = 1.0
reduce_motion = false
focus_indicators = true
keyboard_navigation = true

[performance]
gpu_acceleration = true
compositing = true
memory_management = "balanced"
cpu_optimization = "performance"
io_optimization = "balanced"
startup_time = "fast"
resource_usage = "low"
battery_life = "optimized"

[security]
selinux = true
apparmor = false
firewall = true
encryption = true
audit_logging = true
secure_boot = true
disk_encryption = false

[updates]
enabled = true
auto_update = false
update_channel = "stable"
check_interval = 86400
notify_updates = true

[logging]
level = "info"
file = "/var/log/sigmaos.log"
max_size = 10485760
max_files = 5
syslog = true
journal = true
```

## Proxy Password Security

Proxy passwords are **never** stored on disk.  Use `password_env` to name
an environment variable that holds the password at runtime:

```toml
[network.proxy]
password_env = "SIGMAOS_PROXY_PASS"
```

Then set the variable in your shell or systemd unit:

```bash
export SIGMAOS_PROXY_PASS="my-actual-password"
```

See [wiki/Secret-References.md](wiki/Secret-References.md) for details.

## Extending Allowed Values

Allowed values for `window_manager.type_`, `shell.type_`, and `power.power_profile`
are exported as public constants in `src/schema.rs`:

```rust
pub const VALID_WINDOW_MANAGERS: &[&str] = &["hyprland", "sway", "i3", ...];
pub const VALID_SHELLS: &[&str] = &["zsh", "bash", "fish", ...];
pub const VALID_POWER_PROFILES: &[&str] = &["power-saver", "balanced", "performance"];
```

To add a new window manager, update the constant — no changes to validator
logic are required.

## Documentation

Full documentation lives in the [wiki/](wiki/) directory:

- [Home](wiki/Home.md) — overview and quick-start
- [Architecture](wiki/Architecture.md) — module map, Mermaid diagrams
- [Development](wiki/Development.md) — build/test, AI-agent rules
- [Schema](wiki/Schema.md) — all 11 config sections
- [Secret References](wiki/Secret-References.md) — proxy password security
- [Changelog](wiki/Changelog.md) — version history

## License

GPL-3.0-or-later

## See Also

Downstream components that consume `SigmaOS-config-system`:

- [SigmaOS-security-hardening](https://github.com/AaryanSinghChauhan09/SigmaOS-security-hardening) — reads the security config section
- [SigmaOS-first-boot](https://github.com/AaryanSinghChauhan09/SigmaOS-first-boot) — generates the initial config on first boot
- [SigmaOS-arch-system-optimizer](https://github.com/AaryanSinghChauhan09/SigmaOS-arch-system-optimizer) — reads the performance config section
- [SigmaOS-update-system](https://github.com/AaryanSinghChauhan09/SigmaOS-update-system) — reads the update channel from config
