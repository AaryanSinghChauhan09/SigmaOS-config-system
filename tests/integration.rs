use sigmaos_config_system::{Config, ConfigManager};
use std::path::PathBuf;

fn tmp_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("sigmaos-integration-{tag}-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

// 6.1 — generate → validate round-trip
#[test]
fn generate_then_validate_passes() {
    let dir = tmp_dir("gen-validate");
    let mgr = ConfigManager::new().unwrap();
    mgr.generate_default_config(&dir).unwrap();
    let config_file = dir.join("config.toml");
    mgr.validate_config(&config_file).unwrap();
}

// 6.2 — set → get round-trip
#[test]
fn set_then_get_roundtrip() {
    let dir = tmp_dir("set-get");
    let mgr = ConfigManager::new().unwrap();
    mgr.generate_default_config(&dir).unwrap();
    let config_file = dir.join("config.toml");
    mgr.set_value("desktop.theme", "sigmaos-dark", Some(config_file.clone()))
        .unwrap();
    let value = mgr.get_value("desktop.theme", Some(config_file)).unwrap();
    assert_eq!(value, "sigmaos-dark");
}

// 6.3 — show --json: output parses as serde_json::Value and contains desktop key
#[test]
fn show_json_contains_desktop_key() {
    let dir = tmp_dir("show-json");
    let mgr = ConfigManager::new().unwrap();
    mgr.generate_default_config(&dir).unwrap();
    let config_file = dir.join("config.toml");
    let config = mgr.load_config(Some(config_file), dir.clone()).unwrap();
    let out = sigmaos_config_system::json::config_to_json(&config).unwrap();
    let v: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert!(v.get("desktop").is_some());
}

// 6.4 — validate --json on valid file: {"valid":true}
#[test]
fn validate_json_valid_file() {
    let dir = tmp_dir("validate-json-valid");
    let mgr = ConfigManager::new().unwrap();
    mgr.generate_default_config(&dir).unwrap();
    let config_file = dir.join("config.toml");
    let result = mgr.validate_config(&config_file);
    let out = match &result {
        Ok(()) => sigmaos_config_system::json::validate_result_to_json(Ok(())),
        Err(e) => sigmaos_config_system::json::validate_result_to_json(Err(e)),
    };
    let v: serde_json::Value = serde_json::from_str(out.trim()).unwrap();
    assert_eq!(v["valid"], true);
}

// 6.5 — validate --json on file with desktop.font_size = 0: valid == false, error non-empty
#[test]
fn validate_json_invalid_font_size() {
    let dir = tmp_dir("validate-json-invalid");
    let mgr = ConfigManager::new().unwrap();
    mgr.generate_default_config(&dir).unwrap();
    let config_file = dir.join("config.toml");
    // Patch file to set font_size = 0
    let content = std::fs::read_to_string(&config_file).unwrap();
    let content = content.replace("font_size = 12", "font_size = 0");
    std::fs::write(&config_file, content).unwrap();
    let result = mgr.validate_config(&config_file);
    let err = result.unwrap_err();
    let out = sigmaos_config_system::json::validate_result_to_json(Err(&err));
    let v: serde_json::Value = serde_json::from_str(out.trim()).unwrap();
    assert_eq!(v["valid"], false);
    assert!(!v["error"].as_str().unwrap_or("").is_empty());
}

// 6.6 — Old config with bare `password =` in [network.proxy]: loads without panic,
//        value is not stored (password_env remains None)
#[test]
fn old_config_legacy_password_loads_without_panic() {
    let dir = tmp_dir("legacy-password");
    let mgr = ConfigManager::new().unwrap();
    mgr.generate_default_config(&dir).unwrap();
    let config_file = dir.join("config.toml");
    // Inject a legacy proxy section with plaintext password into the existing config
    let mut content = std::fs::read_to_string(&config_file).unwrap();
    // Remove any trailing comment proxy stub if present, then add a real proxy section
    content.push_str(
        "\n[network.proxy]\ntype_ = \"http\"\nhost = \"proxy.example.com\"\nport = 8080\npassword = \"hunter2\"\n",
    );
    std::fs::write(&config_file, &content).unwrap();
    // Should parse without panic; password must NOT be stored
    let cfg: Config = toml::from_str(&content).expect("must not panic on legacy password field");
    let proxy = cfg.network.proxy.expect("proxy section should be present");
    assert_eq!(
        proxy.resolve_password(),
        None,
        "legacy password must not be stored"
    );
}
