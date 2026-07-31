use crate::config::AppConfig;
use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use tracing::info;

/// Locate standard configuration file path.
pub fn get_config_path() -> PathBuf {
    if Path::new("sqladmin.toml").exists() {
        PathBuf::from("sqladmin.toml")
    } else if let Some(home) = dirs::home_dir() {
        home.join(".config").join("sqladmin").join("config.toml")
    } else {
        PathBuf::from("sqladmin.toml")
    }
}

/// Load configuration from file or fallback to defaults.
pub fn load_config(config_path: Option<&Path>) -> Result<AppConfig> {
    let path = match config_path {
        Some(p) => p.to_path_buf(),
        None => get_config_path(),
    };

    if path.exists() {
        info!("Loading configuration from {:?}", path);
        let content = fs::read_to_string(&path)
            .with_context(|| format!("Failed to read config file at {:?}", path))?;
        let config: AppConfig = toml::from_str(&content)
            .with_context(|| format!("Failed to parse TOML configuration from {:?}", path))?;
        Ok(config)
    } else {
        info!("No configuration file found at {:?}, using defaults", path);
        Ok(AppConfig::default())
    }
}

/// Save current configuration to specified or default path.
pub fn save_config(config: &AppConfig, config_path: Option<&Path>) -> Result<PathBuf> {
    let path = match config_path {
        Some(p) => p.to_path_buf(),
        None => get_config_path(),
    };

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("Failed to create directory structure for {:?}", parent))?;
    }

    let content =
        toml::to_string_pretty(config).context("Failed to serialize configuration to TOML")?;
    fs::write(&path, content)
        .with_context(|| format!("Failed to write configuration file to {:?}", path))?;

    info!("Saved configuration to {:?}", path);
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_load_save_config() {
        let temp_file = NamedTempFile::new().expect("create temp file");
        let mut config = AppConfig::default();
        config.default_profile = Some("prod".to_string());

        let saved_path = save_config(&config, Some(temp_file.path())).expect("save config");
        let loaded_config = load_config(Some(&saved_path)).expect("load config");

        assert_eq!(loaded_config.default_profile, Some("prod".to_string()));
    }
}
