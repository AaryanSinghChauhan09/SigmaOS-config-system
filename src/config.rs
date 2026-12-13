use crate::atomic::atomic_write;
use crate::error::ConfigError;
use crate::loader::ConfigLoader;
use crate::schema::Config;
use crate::validator::ConfigValidator;
use std::fs;
use std::path::{Path, PathBuf};

pub struct ConfigManager {
    loader: ConfigLoader,
    validator: ConfigValidator,
}

impl ConfigManager {
    pub fn new() -> Result<Self, ConfigError> {
        Ok(Self {
            loader: ConfigLoader::new()?,
            validator: ConfigValidator::new()?,
        })
    }

    pub fn load_config(
        &self,
        file: Option<PathBuf>,
        config_dir: PathBuf,
    ) -> Result<Config, ConfigError> {
        let config_path = file.unwrap_or_else(|| config_dir.join("config.toml"));

        // Load configuration
        let mut config = self.loader.load(&config_path)?;

        // Apply defaults
        config.apply_defaults();

        // Validate configuration
        self.validator.validate(&config)?;

        Ok(config)
    }

    pub fn validate_config(&self, file: &Path) -> Result<(), ConfigError> {
        let config = self.loader.load(file)?;
        self.validator.validate(&config)?;
        Ok(())
    }

    pub fn generate_default_config(&self, output_dir: &Path) -> Result<(), ConfigError> {
        fs::create_dir_all(output_dir)?;

        let default_config = Config::default();
        let config_path = output_dir.join("config.toml");

        let mut toml_content = toml::to_string_pretty(&default_config)?;
        // Append a commented placeholder for the proxy password_env field.
        toml_content.push_str(
            "\n# [network.proxy]\n\
             # Set password_env to the name of an environment variable holding the password.\n\
             # Never store a password value here.\n\
             # password_env = \"SIGMAOS_PROXY_PASS\"  # set to env var name\n",
        );

        atomic_write(&config_path, &toml_content)?;

        tracing::info!(
            path = %config_path.display(),
            "Generated default configuration"
        );
        Ok(())
    }

    pub fn set_value(
        &self,
        key: &str,
        value: &str,
        file: Option<PathBuf>,
    ) -> Result<(), ConfigError> {
        let config_path = file.unwrap_or_else(|| {
            directories::ProjectDirs::from("org", "sigmaos", "sigmaos")
                .map(|p| p.config_dir().to_path_buf())
                .unwrap_or_else(|| {
                    std::env::var_os("XDG_CONFIG_HOME")
                        .map(PathBuf::from)
                        .or_else(|| {
                            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config"))
                        })
                        .unwrap_or_else(|| PathBuf::from("/tmp/.config"))
                })
                .join("sigmaos")
                .join("config.toml")
        });

        let mut config = self.loader.load(&config_path)?;
        config.set_value(key, value)?;

        let toml_content = toml::to_string_pretty(&config)?;
        atomic_write(&config_path, &toml_content)?;

        tracing::info!(key = %key, value = %value, "Set configuration value");
        Ok(())
    }

    pub fn get_value(&self, key: &str, file: Option<PathBuf>) -> Result<String, ConfigError> {
        let config_path = file.unwrap_or_else(|| {
            directories::ProjectDirs::from("org", "sigmaos", "sigmaos")
                .map(|p| p.config_dir().to_path_buf())
                .unwrap_or_else(|| {
                    std::env::var_os("XDG_CONFIG_HOME")
                        .map(PathBuf::from)
                        .or_else(|| {
                            std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config"))
                        })
                        .unwrap_or_else(|| PathBuf::from("/tmp/.config"))
                })
                .join("sigmaos")
                .join("config.toml")
        });

        let config = self.loader.load(&config_path)?;
        config.get_value(key)
    }
}
