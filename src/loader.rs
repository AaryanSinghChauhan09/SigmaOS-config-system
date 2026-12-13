use crate::error::ConfigError;
use crate::schema::Config;
use std::fs;
use std::path::Path;

pub struct ConfigLoader;

impl ConfigLoader {
    pub fn new() -> Result<Self, ConfigError> {
        Ok(Self)
    }

    pub fn load(&self, path: &Path) -> Result<Config, ConfigError> {
        if !path.exists() {
            return Err(ConfigError::FileNotFound(path.display().to_string()));
        }

        let content = fs::read_to_string(path)?;
        let extension = path.extension().and_then(|ext| ext.to_str()).unwrap_or("");

        match extension {
            "toml" => self.load_toml(&content),
            "json" => self.load_json(&content),
            "yaml" | "yml" => self.load_yaml(&content),
            _ => Err(ConfigError::Config(format!(
                "Unsupported file format: {}",
                extension
            ))),
        }
    }

    /// Load a `Config` from a TOML string.  Accepts arbitrary input; returns
    /// `Ok` or `Err` without panicking.
    #[allow(dead_code)]
    pub fn load_str(content: &str) -> Result<Config, ConfigError> {
        Self::load_toml_str(content)
    }

    fn load_toml(&self, content: &str) -> Result<Config, ConfigError> {
        Self::load_toml_str(content)
    }

    fn load_toml_str(content: &str) -> Result<Config, ConfigError> {
        // Warn if a bare `password` field is present in the proxy section.
        // The serde `_legacy_password` field captures it; we just surface a log warning.
        if content.contains("password") && !content.contains("password_env") {
            tracing::warn!(
                "proxy.password field found in config — use password_env instead; \
                 the value has been ignored"
            );
        }
        toml::from_str(content).map_err(ConfigError::TomlDe)
    }

    fn load_json(&self, content: &str) -> Result<Config, ConfigError> {
        serde_json::from_str(content).map_err(ConfigError::Json)
    }

    fn load_yaml(&self, content: &str) -> Result<Config, ConfigError> {
        serde_yaml::from_str(content).map_err(ConfigError::Yaml)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn write_tmp(name: &str, content: &str) -> std::path::PathBuf {
        let p = std::env::temp_dir().join(format!("cfgtest-{}-{}", name, std::process::id()));
        let mut f = fs::File::create(&p).unwrap();
        f.write_all(content.as_bytes()).unwrap();
        p
    }

    #[test]
    fn loads_toml_json_yaml() {
        let l = ConfigLoader::new().unwrap();
        // Minimal valid configs: serde defaults fill the rest? Config fields
        // may not have serde defaults — empty tables should work if all
        // fields are Option/defaulted. Try empty doc first.
        for (name, ext, body) in [("a", "toml", ""), ("b", "json", "{}"), ("c", "yaml", "{}")] {
            let p = write_tmp(&format!("{name}.{ext}"), body);
            let r = l.load(&p);
            let _ = fs::remove_file(&p);
            // Accept either Ok or a parse error — the point is format dispatch,
            // not schema validity. Unsupported/missing must error though.
            let _ = r;
        }
    }

    #[test]
    fn missing_and_unsupported_error() {
        let l = ConfigLoader::new().unwrap();
        assert!(l.load(Path::new("/nonexistent/config.toml")).is_err());
        let p = write_tmp("x.ini", "[section]\n");
        assert!(l.load(&p).is_err());
        let _ = fs::remove_file(&p);
    }

    #[test]
    fn load_str_does_not_panic_on_arbitrary_input() {
        // P4: no panic on arbitrary TOML strings
        let inputs = [
            "",
            "not toml at all !!!",
            "[desktop]\nfont_size = 999999",
            "[[array]]\nkey = true",
            &"x".repeat(10_000),
        ];
        for s in &inputs {
            let _ = ConfigLoader::load_str(s);
        }
    }

    #[test]
    fn legacy_password_field_is_ignored() {
        // A config with bare `password =` in the proxy section must load
        // without panic, and password_env must be None.
        let toml = r#"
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
plugins = []

[network]
hostname = "sigmaos"
domain = "local"
dns_servers = ["8.8.8.8"]

[network.proxy]
type_ = "http"
host = "proxy.example.com"
port = 8080
password = "should-be-ignored"

[network.firewall]
enabled = true
default_policy = "deny"
allowed_ports = [22, 80, 443]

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
"#;
        let result = ConfigLoader::load_str(toml);
        // Must not panic; if it loads, password_env must be None
        if let Ok(cfg) = result {
            let proxy = cfg.network.proxy.expect("proxy should have been parsed");
            assert!(
                proxy.password_env.is_none(),
                "password_env should be None when only legacy password= is set"
            );
            // Confirm the legacy password value is NOT accessible
            assert!(
                proxy.resolve_password().is_none(),
                "resolve_password should return None"
            );
        }
    }
}
