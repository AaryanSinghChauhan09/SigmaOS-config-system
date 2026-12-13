#![forbid(unsafe_code)]

use clap::{Parser, Subcommand};
use std::path::PathBuf;

mod atomic;
mod config;
mod error;
mod json;
mod loader;
mod schema;
mod validator;

use config::ConfigManager;
use error::ConfigError;

#[derive(Parser)]
#[command(name = "sigmaos-config")]
#[command(about = "SigmaOS declarative configuration system")]
#[command(version = "0.2.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Load and validate configuration
    Load {
        /// Configuration file path
        #[arg(short, long)]
        file: Option<PathBuf>,

        /// Configuration directory
        #[arg(short, long, default_value = "~/.config/sigmaos")]
        config_dir: PathBuf,
    },
    /// Validate configuration
    Validate {
        /// Configuration file path
        #[arg(short, long)]
        file: PathBuf,

        /// Output result as JSON
        #[arg(long)]
        json: bool,
    },
    /// Generate default configuration
    Generate {
        /// Output directory
        #[arg(short, long, default_value = "~/.config/sigmaos")]
        output: PathBuf,
    },
    /// Show current configuration
    Show {
        /// Configuration file path
        #[arg(short, long)]
        file: Option<PathBuf>,

        /// Output as JSON
        #[arg(long)]
        json: bool,
    },
    /// Set configuration value
    Set {
        /// Configuration key (e.g., "desktop.theme")
        key: String,
        /// Configuration value
        value: String,
        /// Configuration file path
        #[arg(short, long)]
        file: Option<PathBuf>,
    },
    /// Get configuration value
    Get {
        /// Configuration key (e.g., "desktop.theme")
        key: String,
        /// Configuration file path
        #[arg(short, long)]
        file: Option<PathBuf>,
    },
}

fn main() -> Result<(), ConfigError> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_env("SIGMAOS_LOG"))
        .init();

    let cli = Cli::parse();
    let config_manager = ConfigManager::new()?;

    match cli.command {
        Commands::Load { file, config_dir } => {
            let config = config_manager.load_config(file, config_dir)?;
            println!("Configuration loaded successfully");
            println!("{}", serde_json::to_string_pretty(&config)?);
        }
        Commands::Validate { file, json } => {
            let result = config_manager.validate_config(&file);
            if json {
                let out = match &result {
                    Ok(()) => crate::json::validate_result_to_json(Ok(())),
                    Err(e) => crate::json::validate_result_to_json(Err(e)),
                };
                // Machine-readable path: stdout carries only the JSON document;
                // failure is signalled through the exit code.
                print!("{out}");
                if result.is_err() {
                    std::process::exit(1);
                }
            } else {
                result?;
                println!("Configuration is valid");
            }
        }
        Commands::Generate { output } => {
            config_manager.generate_default_config(&output)?;
            println!("Default configuration generated in {}", output.display());
        }
        Commands::Show { file, json } => {
            let config = config_manager.load_config(
                file,
                std::env::var_os("XDG_CONFIG_HOME")
                    .map(PathBuf::from)
                    .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
                    .unwrap_or_else(|| PathBuf::from("/tmp/.config"))
                    .join("sigmaos"),
            )?;
            if json {
                print!("{}", crate::json::config_to_json(&config)?);
            } else {
                println!("{}", serde_json::to_string_pretty(&config)?);
            }
        }
        Commands::Set { key, value, file } => {
            config_manager.set_value(&key, &value, file)?;
            println!("Configuration value set: {} = {}", key, value);
        }
        Commands::Get { key, file } => {
            let value = config_manager.get_value(&key, file)?;
            println!("{}", value);
        }
    }

    Ok(())
}
