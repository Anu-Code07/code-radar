use crate::defaults::EXAMPLE_CONFIG;
use crate::rules::init_rules;
use crate::schema::CodeRadarConfig;
use coderadar_core::CodeRadarError;
use std::path::{Path, PathBuf};
use thiserror::Error;
use tracing::{debug, info};

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("failed to read config file {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to parse config file {path}: {source}")]
    Parse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    #[error("failed to write config file {path}: {source}")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

/// Loads and merges CodeRadar configuration from disk.
pub struct ConfigLoader;

impl ConfigLoader {
  /// Load configuration from a directory, merging coderadar.toml if present.
    pub fn load_from_dir(root: &Path) -> Result<CodeRadarConfig, ConfigError> {
        let config_path = root.join("coderadar.toml");
        if config_path.exists() {
            Self::load_from_file(&config_path)
        } else {
            debug!(root = %root.display(), "no coderadar.toml found, using defaults");
            Ok(CodeRadarConfig::default())
        }
    }

    /// Load configuration from a specific file path.
    pub fn load_from_file(path: &Path) -> Result<CodeRadarConfig, ConfigError> {
        let content = std::fs::read_to_string(path).map_err(|source| ConfigError::Read {
            path: path.to_path_buf(),
            source,
        })?;
        let config: CodeRadarConfig =
            toml::from_str(&content).map_err(|source| ConfigError::Parse {
                path: path.to_path_buf(),
                source,
            })?;
        info!(path = %path.display(), "loaded configuration");
        Ok(config)
    }

    /// Write example configuration to a directory.
    pub fn init_config(root: &Path) -> Result<PathBuf, ConfigError> {
        let config_path = root.join("coderadar.toml");
        if !config_path.exists() {
            std::fs::write(&config_path, EXAMPLE_CONFIG).map_err(|source| ConfigError::Write {
                path: config_path.clone(),
                source,
            })?;
            info!(path = %config_path.display(), "created coderadar.toml");
        }

        let rules_path = init_rules(root)?;
        info!(path = %rules_path.display(), "created custom rules file");

        Ok(config_path)
    }

    /// Resolve cache directory from config.
    pub fn cache_dir(config: &CodeRadarConfig) -> PathBuf {
        if !config.cache.directory.is_empty() {
            PathBuf::from(&config.cache.directory)
        } else {
            dirs::cache_dir()
                .unwrap_or_else(|| PathBuf::from(".coderadar-cache"))
                .join("coderadar")
        }
    }
}

impl From<ConfigError> for CodeRadarError {
    fn from(err: ConfigError) -> Self {
        CodeRadarError::Config(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn loads_default_when_no_config() {
        let dir = TempDir::new().unwrap();
        let config = ConfigLoader::load_from_dir(dir.path()).unwrap();
        assert!(config.analyzers.duplicate);
    }

    #[test]
    fn init_creates_config_file() {
        let dir = TempDir::new().unwrap();
        let path = ConfigLoader::init_config(dir.path()).unwrap();
        assert!(path.exists());
        let content = std::fs::read_to_string(path).unwrap();
        assert!(content.contains("[analyzers]"));
    }

    #[test]
    fn loads_custom_config() {
        let dir = TempDir::new().unwrap();
        let config_content = r#"
[analyzers]
duplicate = false
security = true
"#;
        std::fs::write(dir.path().join("coderadar.toml"), config_content).unwrap();
        let config = ConfigLoader::load_from_dir(dir.path()).unwrap();
        assert!(!config.analyzers.duplicate);
        assert!(config.analyzers.security);
    }
}
