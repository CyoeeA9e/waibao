use anyhow::Context;
use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub provider: ProviderConfig,
    #[serde(default)]
    pub agent: AgentConfig,
    #[serde(default)]
    pub path: PathConfig,
    #[serde(default)]
    #[allow(dead_code)]
    pub logging: LoggingConfig,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ProviderConfig {
    #[serde(default = "default_base_url")]
    pub base_url: String,
    pub api_key: String,
    #[serde(default = "default_model")]
    pub model: String,
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            base_url: default_base_url(),
            api_key: String::new(),
            model: default_model(),
        }
    }
}

fn default_base_url() -> String {
    "https://api.openai.com/v1".into()
}

fn default_model() -> String {
    "gpt-4o".into()
}

#[derive(Debug, Clone, Deserialize)]
pub struct AgentConfig {
    #[serde(default = "default_max_iterations")]
    pub max_iterations: u32,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            max_iterations: default_max_iterations(),
        }
    }
}

fn default_max_iterations() -> u32 {
    100
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct PathConfig {
    #[serde(default)]
    pub config_dir: Option<String>,
    #[serde(default)]
    pub cache_dir: Option<String>,
    #[serde(default)]
    pub data_dir: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LoggingConfig {
    #[serde(default = "default_log_level")]
    #[allow(dead_code)]
    pub level: String,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: default_log_level(),
        }
    }
}

fn default_log_level() -> String {
    "info".into()
}

#[derive(Debug, Clone)]
pub struct ResolvedPaths {
    #[allow(dead_code)]
    pub config_dir: PathBuf,
    #[allow(dead_code)]
    pub cache_dir: PathBuf,
    #[allow(dead_code)]
    pub data_dir: PathBuf,
    pub skills_dir: PathBuf,
    pub tasks_dir: PathBuf,
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let config_path = Self::config_path()?;

        let config = if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)
                .with_context(|| format!("无法读取配置文件: {}", config_path.display()))?;
            toml::from_str(&content)
                .with_context(|| format!("配置文件格式错误: {}", config_path.display()))?
        } else {
            Config::default()
        };

        Ok(config)
    }

    fn config_path() -> anyhow::Result<PathBuf> {
        let config_dir = if let Some(dir) = std::env::var("XDG_CONFIG_HOME")
            .ok()
            .filter(|s| !s.is_empty())
        {
            PathBuf::from(dir)
        } else {
            let home = dirs::home_dir().context("无法获取 HOME 目录")?;
            home.join(".config")
        };
        Ok(config_dir.join("outsource").join("config.toml"))
    }

    pub fn resolve_paths(&self) -> anyhow::Result<ResolvedPaths> {
        let config_dir = self
            .path
            .config_dir
            .as_ref()
            .map(|p| expand_tilde(p))
            .unwrap_or_else(|| {
                Self::config_path()
                    .unwrap_or_default()
                    .parent()
                    .unwrap()
                    .to_path_buf()
            });

        let data_dir = self
            .path
            .data_dir
            .as_ref()
            .map(|p| expand_tilde(p))
            .or_else(|| {
                std::env::var("XDG_DATA_HOME")
                    .ok()
                    .filter(|s| !s.is_empty())
                    .map(PathBuf::from)
            })
            .unwrap_or_else(|| {
                let home = dirs::home_dir().unwrap_or_default();
                home.join(".local").join("share")
            })
            .join("outsource");

        let cache_dir = self
            .path
            .cache_dir
            .as_ref()
            .map(|p| expand_tilde(p))
            .or_else(|| {
                std::env::var("XDG_CACHE_HOME")
                    .ok()
                    .filter(|s| !s.is_empty())
                    .map(PathBuf::from)
            })
            .unwrap_or_else(|| {
                let home = dirs::home_dir().unwrap_or_default();
                home.join(".cache")
            })
            .join("outsource");

        let skills_dir = data_dir.join("skills");
        let tasks_dir = data_dir.join("tasks");

        Ok(ResolvedPaths {
            config_dir,
            cache_dir,
            data_dir,
            skills_dir,
            tasks_dir,
        })
    }
}

fn expand_tilde(path: &str) -> PathBuf {
    if path.starts_with('~') {
        if let Some(home) = dirs::home_dir() {
            if path == "~" {
                return home;
            }
            let rest = &path[2..];
            return home.join(rest);
        }
    }
    PathBuf::from(path)
}
