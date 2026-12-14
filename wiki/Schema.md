# Schema Reference

The `Config` struct has 11 top-level sections. Every section and field must be
present and parseable when loading a file — generate a config with
`sigmaos-config generate` and edit it rather than hand-writing a partial file.
`apply_defaults()` fills only a handful of empty string fields after parsing.

---

## `[desktop]`

| Field | Type | Default | Description |
|---|---|---|---|
| `theme` | String | `"sigmaos-dark"` | Desktop theme name |
| `icon_theme` | String | `"Papirus-Dark"` | Icon theme name |
| `cursor_theme` | String | `"Bibata-Modern-Amber"` | Cursor theme name |
| `wallpaper` | String | `/usr/share/sigmaos/wallpapers/default.jpg` | Wallpaper path |
| `font_family` | String | `"Inter"` | UI font family |
| `font_size` | u32 | `12` | UI font size (6–72) |
| `transparency` | f32 | `0.8` | Transparency (0.0–1.0) |
| `animations` | bool | `true` | Enable animations |
| `animation_speed` | String | `"normal"` | Animation speed |

## `[window_manager]`

| Field | Type | Default | Valid Values |
|---|---|---|---|
| `type_` | String | `"hyprland"` | See `VALID_WINDOW_MANAGERS` |
| `layout` | String | `"dwindle"` | — |
| `gaps` | u32 | `5` | 0–100 |
| `border_size` | u32 | `2` | — |
| `focus_follows_mouse` | bool | `true` | — |
| `mouse_warping` | bool | `false` | — |
| `keybindings` | Map\<String,String\> | `{}` | — |

**`VALID_WINDOW_MANAGERS`**: `hyprland`, `sway`, `i3`, `dwm`, `bspwm`, `awesome`, `qtile`, `xmonad`

## `[terminal]`

| Field | Type | Default |
|---|---|---|
| `emulator` | String | `"kitty"` |
| `font_family` | String | `"JetBrains Mono"` |
| `font_size` | u32 | `12` (6–72) |
| `color_scheme` | String | `"sigmaos-dark"` |
| `opacity` | f32 | `0.95` (0.0–1.0) |
| `padding` | u32 | `10` |
| `cursor_style` | String | `"block"` |
| `cursor_blink` | bool | `true` |

## `[shell]`

| Field | Type | Default | Valid Values |
|---|---|---|---|
| `type_` | String | `"zsh"` | See `VALID_SHELLS` |
| `prompt_theme` | String | `"sigmaos"` | — |
| `history_size` | u32 | `10000` | 100–1 000 000 |
| `auto_complete` | bool | `true` | — |
| `syntax_highlighting` | bool | `true` | — |
| `plugins` | Vec\<String\> | `[…]` | — |

**`VALID_SHELLS`**: `zsh`, `bash`, `fish`, `nushell`, `xonsh`

## `[network]`

| Field | Type | Default |
|---|---|---|
| `hostname` | String | `"sigmaos"` |
| `domain` | String | `"local"` |
| `dns_servers` | Vec\<String\> | `["8.8.8.8", "8.8.4.4"]` |
| `proxy` | Option\<ProxyConfig\> | `None` |
| `firewall` | FirewallConfig | (see below) |

### `[network.proxy]`

| Field | Type | Description |
|---|---|---|
| `type_` | String | Proxy type (e.g. `"http"`) |
| `host` | String | Proxy host |
| `port` | u16 | Proxy port |
| `username` | Option\<String\> | Proxy username |
| `password_env` | Option\<String\> | **Name** of env var holding the password |

> ⚠️ Never set `password_env` to an actual password.  Set it to the **name**
> of an environment variable (e.g. `"SIGMAOS_PROXY_PASS"`), then export that
> variable in the shell session.  See [Secret References](Secret-References.md).

### `[network.firewall]`

| Field | Type | Default |
|---|---|---|
| `enabled` | bool | `true` |
| `default_policy` | String | `"deny"` |
| `allowed_ports` | Vec\<u16\> | `[22, 80, 443]` |

## `[power]`

| Field | Type | Default | Valid Values |
|---|---|---|---|
| `power_profile` | String | `"balanced"` | See `VALID_POWER_PROFILES` |
| `screen_timeout` | u32 | `300` | 0–86 400 s |
| `sleep_timeout` | u32 | `600` | — |
| `hibernate_timeout` | u32 | `1800` | — |
| `battery_saver` | bool | `false` | — |
| `auto_brightness` | bool | `true` | — |

**`VALID_POWER_PROFILES`**: `power-saver`, `balanced`, `performance`

## `[accessibility]`

| Field | Type | Default |
|---|---|---|
| `screen_reader` | bool | `false` |
| `high_contrast` | bool | `false` |
| `large_text` | bool | `false` |
| `text_scale` | f32 | `1.0` (0.5–3.0) |
| `reduce_motion` | bool | `false` |
| `focus_indicators` | bool | `true` |
| `keyboard_navigation` | bool | `true` |

## `[performance]`

| Field | Type | Default | Valid Values |
|---|---|---|---|
| `gpu_acceleration` | bool | `true` | — |
| `compositing` | bool | `true` | — |
| `memory_management` | String | `"balanced"` | `aggressive`, `balanced`, `conservative` |
| `cpu_optimization` | String | `"performance"` | — |
| `io_optimization` | String | `"balanced"` | — |
| `startup_time` | String | `"fast"` | — |
| `resource_usage` | String | `"low"` | — |
| `battery_life` | String | `"optimized"` | — |

## `[security]`

| Field | Type | Default |
|---|---|---|
| `selinux` | bool | `true` |
| `apparmor` | bool | `false` |
| `firewall` | bool | `true` |
| `encryption` | bool | `true` |
| `audit_logging` | bool | `true` |
| `secure_boot` | bool | `true` |
| `disk_encryption` | bool | `false` |

> At least one of `selinux` or `apparmor` must be `true`.

## `[updates]`

| Field | Type | Default | Valid Values |
|---|---|---|---|
| `enabled` | bool | `true` | — |
| `auto_update` | bool | `false` | — |
| `update_channel` | String | `"stable"` | `stable`, `beta`, `nightly` |
| `check_interval` | u32 | `86400` | ≥ 3600 s |
| `notify_updates` | bool | `true` | — |

## `[logging]`

| Field | Type | Default | Valid Values |
|---|---|---|---|
| `level` | String | `"info"` | `error`, `warn`, `info`, `debug`, `trace` |
| `file` | String | `/var/log/sigmaos.log` | — |
| `max_size` | u64 | `10485760` | ≥ 1024 bytes |
| `max_files` | u32 | `5` | — |
| `syslog` | bool | `true` | — |
| `journal` | bool | `true` | — |
