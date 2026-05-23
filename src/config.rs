use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, Context};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub display: DisplayConfig,
    pub data: DataConfig,
    pub calculator: CalculatorConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplayConfig {
    pub theme: String,
    pub date_format: String,
    pub show_open_weights: bool,
    pub default_tab: usize,
    pub compact_mode: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataConfig {
    pub refresh_interval_seconds: u64,
    pub sources: Vec<String>,
    pub cache_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CalculatorConfig {
    pub default_input_tokens: u64,
    pub default_output_tokens: u64,
    pub default_requests_per_day: u64,
}

#[derive(Debug, Clone)]
pub struct LoadedConfig {
    pub config: Config,
    pub path: PathBuf,
    pub created: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            display: DisplayConfig {
                theme: "dark".to_string(),
                date_format: "%Y-%m-%d".to_string(),
                show_open_weights: true,
                default_tab: 1,
                compact_mode: false,
            },
            data: DataConfig {
                refresh_interval_seconds: 3600,
                sources: vec![
                    "artificial_analysis".to_string(),
                    "openrouter".to_string(),
                    "litellm".to_string(),
                ],
                cache_dir: String::new(),
            },
            calculator: CalculatorConfig {
                default_input_tokens: 1000,
                default_output_tokens: 500,
                default_requests_per_day: 1000,
            },
        }
    }
}

pub fn load_config(path: Option<&Path>) -> anyhow::Result<LoadedConfig> {
    let path = match path {
        Some(path) => path.to_path_buf(),
        None => default_config_path()?,
    };

    if path.exists() {
        let contents = fs::read_to_string(&path)
            .with_context(|| format!("failed to read config at {}", path.display()))?;
        let config = toml::from_str(&contents)
            .with_context(|| format!("failed to parse config at {}", path.display()))?;
        return Ok(LoadedConfig {
            config,
            path,
            created: false,
        });
    }

    let config = Config::default();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create config directory {}", parent.display()))?;
    }
    let contents = toml::to_string_pretty(&config).context("failed to serialize default config")?;
    fs::write(&path, contents).with_context(|| format!("failed to write config at {}", path.display()))?;
    Ok(LoadedConfig {
        config,
        path,
        created: true,
    })
}

fn default_config_path() -> anyhow::Result<PathBuf> {
    let dir = dirs::config_dir().ok_or_else(|| anyhow!("could not resolve user config directory"))?;
    Ok(dir.join("nyx").join("config.toml"))
}
