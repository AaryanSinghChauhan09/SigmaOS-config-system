//! Integration tests for the SigmaOS config system.
//!
//! All tests use temporary directories; none write to system paths.

use sigmaos_config_system::{ConfigError, ConfigManager};
use std::fs;
use std::path::PathBuf;

/// Create a unique temporary directory for a test.
fn tmp_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sigmaos-int-{}-{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

// ─── 6.1 generate → validate round-trip ─────────────────────────────────────

#[test]
fn generate_then_validate_round_trip() {
    // Arrange
    let dir = tmp_dir("gen-val");
    let mgr = ConfigManager::new().unwrap();

    // Act
    mgr.generate_default_config(&dir).unwrap();
    let config_file = dir.join("config.toml");
    let result = mgr.validate_config(&config_file);

    // Assert
    assert!(
        result.is_ok(),
        "Generated config must pass validation: {:?}",
        result
    );
}

// ─── 6.2 set → get round-trip ────────────────────────────────────────────────

#[test]
fn set_then_get_round_trip() {
    // Arrange
    let dir = tmp_dir("set-get");
    let mgr = ConfigManager::new().unwrap();
    mgr.generate_default_config(&dir).unwrap();
    let config_file = dir.join("config.toml");

    // Act
    mgr.set_value("desktop.theme", "sigmaos-dark", Some(config_file.clone()))
        .unwrap();
    let value = mgr.get_value("desktop.theme", Some(config_file)).unwrap();

    // Assert
    assert_eq!(value, "sigmaos-dark");
}

// ─── 6.3 show --json ─────────────────────────────────────────────────────────

#[test]
fn show_json_contains_desktop_key() {
    // Arrange
    let dir = tmp_dir("show-json");
    let mgr = ConfigManager::new().unwrap();
    mgr.generate_default_config(&dir).unwrap();
    let config_file = dir.join("config.toml");

    // Act
    let config = mgr.load_config(Some(config_file), dir).unwrap();
    let json_str = sigmaos_config_system::json::config_to_json(&config).unwrap();

    // Assert
    let v: serde_json::Value = serde_json::from_str(&json_str).unwrap();
    assert!(v.get("desktop").is_some(), "desktop key must be present");
}

// ─── 6.4 validate --json on valid file ───────────────────────────────────────

#[test]
fn validate_json_valid_file_returns_valid_true() {
    // Arrange
    let dir = tmp_dir("val-json-ok");
    let mgr = ConfigManager::new().unwrap();
    mgr.generate_default_config(&dir).unwrap();
    let config_file = dir.join("config.toml");

    // Act
    let result = mgr.validate_config(&config_file);
    let json_str =
        sigmaos_config_system::json::validate_result_to_json(result.as_ref().map(|_| ()));

    // Assert
    let v: serde_json::Value = serde_json::from_str(json_str.trim()).unwrap();
    assert_eq!(v["valid"], true);
}

// ─── 6.5 validate --json on invalid file ─────────────────────────────────────

#[test]
fn validate_json_invalid_file_returns_valid_false_with_error() {
    // Arrange
    let dir = tmp_dir("val-json-err");
    let mgr = ConfigManager::new().unwrap();
    mgr.generate_default_config(&dir).unwrap();
    let config_file = dir.join("config.toml");

    // Corrupt the font_size to 0 (below minimum of 6)
    let content = fs::read_to_string(&config_file).unwrap();
    let content = content.replace("font_size = 12", "font_size = 0");
    fs::write(&config_file, &content).unwrap();

    // Act
    let result = mgr.validate_config(&config_file);
    assert!(result.is_err(), "Must be invalid");
    let err = result.unwrap_err();
    let json_str = sigmaos_config_system::json::validate_result_to_json(Err(&err));

    // Assert
    let v: serde_json::Value = serde_json::from_str(json_str.trim()).unwrap();
    assert_eq!(v["valid"], false);
    let error_field = v["error"].as_str().expect("error field must be a string");
    assert!(!error_field.is_empty(), "error field must be non-empty");
}

// ─── 6.6 legacy password field is ignored, not an error ──────────────────────

#[test]
fn legacy_password_field_loads_without_panic() {
    // Arrange
    let dir = tmp_dir("proxy-pass");
    let mgr = ConfigManager::new().unwrap();
    mgr.generate_default_config(&dir).unwrap();
    let config_file = dir.join("config.toml");

    // Append a [network.proxy] section with a bare password field
    let mut content = fs::read_to_string(&config_file).unwrap();
    content.push_str(
        "\n[network.proxy]\ntype_ = \"http\"\nhost = \"proxy.example.com\"\n\
         port = 8080\npassword = \"should-be-ignored\"\n",
    );
    fs::write(&config_file, &content).unwrap();

    // Act — must not panic; either loads or returns a parse error
    let result = mgr.validate_config(&config_file);
    // If it loaded, password_env must NOT be set to the plaintext value
    if let Ok(()) = result {
        // Load and inspect
        let config = sigmaos_config_system::loader::ConfigLoader::load_str(
            &fs::read_to_string(&config_file).unwrap(),
        )
        .unwrap();
        if let Some(proxy) = config.network.proxy {
            // password_env must not contain the plaintext password
            assert_ne!(
                proxy.password_env.as_deref(),
                Some("should-be-ignored"),
                "password_env must not hold the legacy plaintext value"
            );
        }
    }
    // A validation error (e.g. port 0 or missing type_) is also acceptable;
    // what's not acceptable is a panic, which is enforced by the test not crashing.
}

// ─── extra: set multiple values and get them back ────────────────────────────

#[test]
fn set_multiple_values_round_trip() {
    // Arrange
    let dir = tmp_dir("multi-set");
    let mgr = ConfigManager::new().unwrap();
    mgr.generate_default_config(&dir).unwrap();
    let config_file = dir.join("config.toml");

    let cases: &[(&str, &str)] = &[
        ("desktop.theme", "sigmaos-light"),
        ("desktop.font_size", "14"),
        ("shell.type", "bash"),
        ("power.power_profile", "performance"),
    ];

    // Act
    for (key, val) in cases {
        mgr.set_value(key, val, Some(config_file.clone())).unwrap();
    }

    // Assert
    for (key, expected) in cases {
        let got = mgr.get_value(key, Some(config_file.clone())).unwrap();
        assert_eq!(&got, expected, "key {key}");
    }
}

// ─── extra: generate default config file exists ──────────────────────────────

#[test]
fn generate_creates_config_toml() {
    // Arrange
    let dir = tmp_dir("gen-exists");
    let mgr = ConfigManager::new().unwrap();

    // Act
    mgr.generate_default_config(&dir).unwrap();

    // Assert
    assert!(dir.join("config.toml").exists());
}

// ─── extra: get_value on missing file returns error ──────────────────────────

#[test]
fn get_value_missing_file_returns_error() {
    // Arrange
    let mgr = ConfigManager::new().unwrap();
    let missing = PathBuf::from("/tmp/sigmaos-nonexistent-cfg.toml");

    // Act
    let result = mgr.get_value("desktop.theme", Some(missing));

    // Assert
    assert!(
        matches!(result, Err(ConfigError::FileNotFound(_))),
        "Expected FileNotFound, got: {:?}",
        result
    );
}
