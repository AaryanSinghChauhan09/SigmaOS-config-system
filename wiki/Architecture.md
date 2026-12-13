# Architecture

## Module Map

```mermaid
graph TD
    CLI["sigmaos-config CLI\n(src/main.rs)"]
    LIB["sigmaos_config_system library\n(src/lib.rs)"]
    CONFIG["config module\n(src/config.rs — ConfigManager)"]
    SCHEMA["schema module\n(src/schema.rs — Config + constants)"]
    LOADER["loader module\n(src/loader.rs)"]
    VALIDATOR["validator module\n(src/validator.rs)"]
    ATOMIC["atomic module\n(src/atomic.rs)"]
    JSON["json module\n(src/json.rs)"]
    LOG["tracing subscriber\n(SIGMAOS_LOG env)"]

    CLI --> LIB
    CLI --> LOG
    LIB --> CONFIG
    LIB --> JSON
    CONFIG --> LOADER
    CONFIG --> VALIDATOR
    CONFIG --> ATOMIC
    LOADER --> SCHEMA
    VALIDATOR --> SCHEMA
    ATOMIC -->|fsync + rename| FILE["~/.config/sigmaos/config.toml"]
```

## Cross-Component Relationships

```mermaid
graph LR
    CFG["SigmaOS-config-system"]
    SEC["SigmaOS-security-hardening"]
    UPDATE["SigmaOS-update-system"]
    FIRSTBOOT["SigmaOS-first-boot"]
    OPT["SigmaOS-arch-system-optimizer"]
    BUILD["SigmaOS-build-system"]

    CFG -->|security section| SEC
    CFG -->|update channel| UPDATE
    FIRSTBOOT -->|generates initial config| CFG
    CFG -->|performance section| OPT
    BUILD -->|build toolchain| CFG
```

## Data Flow

```
User / other component
        │
        ▼
sigmaos-config CLI ──► ConfigManager
                              │
              ┌───────────────┼───────────────┐
              ▼               ▼               ▼
        ConfigLoader   ConfigValidator   atomic_write
              │               │
              ▼               ▼
           Config ◄──── VALID_* constants
        (src/schema.rs)
```

## Design Decisions

| Decision | Choice | Rationale |
|---|---|---|
| Logging | `tracing` / `SIGMAOS_LOG` | Fleet-wide structured log consistency |
| Proxy password | `password_env: Option<String>` — env-var name, not value | Secrets must never rest on disk |
| Validator extension | Export `VALID_*` constants; validator reads them | Open/Closed: add a new type by updating a constant, not the logic |
| JSON output | `serde_json` (already a dependency) | Enables scripting and GUI integration at zero cost |
| Atomic write | `src/atomic.rs` write-to-tmp then rename | `fsync` + rename; crash-safe, readers never see partial writes |
| Property tests | `proptest` | Native Rust, fleet standard |
| Binary name | `sigmaos-config` explicit `[[bin]]` | Prevents implicit name from crate name |

## Security Properties

- `#![forbid(unsafe_code)]` at both library and binary crate roots.
- No plaintext credentials stored: `ProxyConfig` uses `password_env` (env-var name reference only).
- Validator rejects `password_env = ""` to prevent accidental misconfiguration.
- Loading a legacy config file containing `password =` emits a `warn!` log and ignores the value.
- All config file writes are atomic (`.tmp-<pid>` + rename); no partial files are ever visible.
