# Secret References

## Why Not Plaintext Passwords?

Storing a plaintext password in a config file on disk violates the principle
of least surprise and least exposure.  Config files are often:

- Checked into version control by mistake.
- Readable by other users if permissions are loose.
- Included in system snapshots or backups.
- Logged or printed in debug output.

`SigmaOS-config-system` enforces a "never store secrets on disk" policy.

## How `password_env` Works

Instead of storing the proxy password directly, you store the **name** of an
environment variable that holds the password at runtime.

### In the config file

```toml
[network.proxy]
type_ = "http"
host = "proxy.example.com"
port = 8080
username = "alice"
# Set password_env to the NAME of an environment variable — not the password itself.
password_env = "SIGMAOS_PROXY_PASS"
```

### In the service session

```bash
export SIGMAOS_PROXY_PASS="my-actual-password"
```

The password is never written to disk.  `SigmaOS-config-system` calls
`std::env::var("SIGMAOS_PROXY_PASS")` at runtime when the value is needed.

## Validation Rules

| Condition | Result |
|---|---|
| `password_env` is absent (`None`) | Allowed — no proxy password |
| `password_env = "MY_VAR"` | Allowed — env var name stored, resolved at runtime |
| `password_env = ""` (empty string) | **Rejected** — `ConfigError::Validation("password_env must not be empty")` |
| Legacy `password = "..."` in TOML | Loaded with a `warn!` log; value silently discarded |

## Backward Compatibility

If you have an old config file that still contains:

```toml
[network.proxy]
password = "old-password"
```

Loading it will:
1. Emit a `warn!` log: `proxy.password field found in config — use password_env instead; the value has been ignored`
2. Discard the value.
3. Continue loading without error.

The plaintext password is **never** stored in memory in the `ProxyConfig` struct.

## Security Rationale

This design gives:

- **No secrets at rest**: the config file contains only a variable name, not the secret.
- **Auditability**: if the env var is set via a secrets manager, its origin is traceable.
- **Composability**: the same mechanism works with any service-unit
  environment file or secrets-manager injection that exports environment
  variables.
- **Fail-safe**: if the env var is not set, `resolve_password()` returns `None` — the system does not silently use a wrong value.
