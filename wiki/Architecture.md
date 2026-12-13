# Architecture

## Module layout

```
src/
  lib.rs        — crate root; re-exports public API
  main.rs       — CLI entry point (clap); subcommand dispatch
  schema.rs     — Config structs, Default impls, set_value/get_value, validator constants
  validator.rs  — ConfigValidator; validates all sections
  config.rs     — ConfigManager; load, validate, generate, set, get
  loader.rs     — ConfigLoader; file-format dispatch (TOML / JSON / YAML)
  atomic.rs     — atomic_write; crash-safe file persistence
  error.rs      — ConfigError enum
  json.rs       — config_to_json, validate_result_to_json
tests/
  integration.rs — end-to-end round-trip tests
  prop_tests.rs  — property-based tests (proptest)
```

## Data flow

```
CLI args
  └─► ConfigManager
        ├─► ConfigLoader  ──► toml::from_str / serde_json / serde_yaml
        ├─► Config::apply_defaults
        ├─► ConfigValidator::validate
        └─► atomic_write (on set / generate)
```

## Schema sections

| Section | Key fields |
|---|---|
| `desktop` | theme, font_size (6–72), transparency (0–1), animations |
| `window_manager` | type_ (see constants), layout, gaps (0–100), border_size |
| `terminal` | emulator, font_size (6–72), opacity (0–1), color_scheme |
| `shell` | type_ (see constants), history_size (100–1 000 000) |
| `network` | hostname, dns_servers, proxy (optional), firewall |
| `power` | power_profile (see constants), screen_timeout (0–86400) |
| `accessibility` | text_scale (0.5–3.0), screen_reader, high_contrast |
| `performance` | memory_management (aggressive/balanced/conservative) |
| `security` | selinux, apparmor (at least one must be true) |
| `updates` | update_channel (stable/beta/nightly), check_interval (≥3600) |
| `logging` | level (error/warn/info/debug/trace), max_size (≥1024) |

## Validator constants (Open/Closed)

Defined in `src/schema.rs` and imported into `src/validator.rs`:

```rust
pub const VALID_WINDOW_MANAGERS: &[&str] = &[
    "hyprland", "sway", "i3", "dwm", "bspwm", "awesome", "qtile", "xmonad",
];
pub const VALID_SHELLS: &[&str] = &["zsh", "bash", "fish", "nushell", "xonsh"];
pub const VALID_POWER_PROFILES: &[&str] = &["power-saver", "balanced", "performance"];
```

Adding a new valid value requires a one-line change to the constant; the validator
picks it up automatically.

## Proxy password handling

`ProxyConfig.password_env` holds the **name** of an environment variable, never
the password itself. `ProxyConfig::resolve_password()` calls `std::env::var` at
runtime.

Old configs with a bare `password = "..."` field are accepted: the value is
consumed by a `LegacyPassword` deserialiser that discards it and logs a `warn`.

## Atomic writes

`atomic_write(path, contents)` in `src/atomic.rs`:

1. Creates `<dir>/<name>.tmp-<pid>` on the same filesystem
2. Writes all bytes and calls `sync_all()`
3. Renames the temp file over the target (atomic on POSIX)
4. Removes the temp file on any error

Readers never see a half-written file.

## JSON output

`src/json.rs` provides two functions used by the `--json` flag:

- `config_to_json(&Config) -> Result<String, ConfigError>` — pretty-printed JSON + newline
- `validate_result_to_json(Result<(), &ConfigError>) -> String` — `{"valid":true}\n` or `{"valid":false,"error":"..."}\n`
