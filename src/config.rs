use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

use crate::expansion;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct EnvConfig {
    #[serde(default)]
    pub global: HashMap<String, String>,
    #[serde(default)]
    pub path: PathConfig,
    #[serde(default)]
    pub os: OsConfig,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct PathConfig {
    #[serde(default)]
    pub prepend: Vec<String>,
    #[serde(default)]
    pub append: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
pub struct OsConfig {
    #[serde(default)]
    pub macos: HashMap<String, String>,
    #[serde(default)]
    pub linux: HashMap<String, String>,
}

impl EnvConfig {
    /// Load config from ~/.config/envctl/env.toml
    pub fn load() -> Result<Self> {
        let config_path = Self::config_path();

        if !config_path.exists() {
            anyhow::bail!("Config file not found: {}", config_path.display());
        }

        let content = std::fs::read_to_string(&config_path)?;
        let config: EnvConfig = toml::from_str(&content)?;
        Ok(config)
    }

    /// Get the config file path
    /// Respects XDG Base Directory specification: $XDG_CONFIG_HOME/envctl/env.toml
    /// Falls back to ~/.config/envctl/env.toml if XDG_CONFIG_HOME is not set
    pub fn config_path() -> PathBuf {
        if let Ok(xdg_config) = std::env::var("XDG_CONFIG_HOME") {
            PathBuf::from(xdg_config).join("envctl").join("env.toml")
        } else {
            dirs::home_dir()
                .map(|p| p.join(".config").join("envctl").join("env.toml"))
                .unwrap_or_else(|| PathBuf::from("~/.config/envctl/env.toml"))
        }
    }

    /// Compute the final environment map with variable expansion
    /// Resolution order:
    /// 1. Merge global and OS-specific variables (static values)
    /// 2. Expand commands $(...)
    /// 3. Expand variable references ${VAR}
    pub fn compute_env(&self) -> Result<HashMap<String, String>> {
        let mut env = self.global.clone();

        // Apply OS-specific overrides
        let os_specific = if cfg!(target_os = "macos") {
            &self.os.macos
        } else if cfg!(target_os = "linux") {
            &self.os.linux
        } else {
            &HashMap::new()
        };

        env.extend(os_specific.clone());

        // Expand all values (commands first, then variables)
        // We need to collect keys first to avoid borrow checker issues
        let keys: Vec<String> = env.keys().cloned().collect();
        let mut expanded = HashMap::new();

        for key in keys {
            if let Some(value) = env.get(&key) {
                let expanded_value = expansion::expand_value(value, &env, 10)?;
                expanded.insert(key, expanded_value);
            }
        }

        Ok(expanded)
    }

    /// Compute the PATH variable with prepend/append logic and expansion
    pub fn compute_path(&self, env: &HashMap<String, String>) -> Result<String> {
        let mut paths = Vec::new();

        // Add prepend items
        for item in &self.path.prepend {
            let expanded = expansion::expand_value(item, env, 10)?;
            if !paths.contains(&expanded) {
                paths.push(expanded);
            }
        }

        // Add existing PATH items (deduplicated)
        if let Ok(current_path) = std::env::var("PATH") {
            for item in current_path.split(':') {
                if !paths.contains(&item.to_string()) {
                    paths.push(item.to_string());
                }
            }
        }

        // Add append items
        for item in &self.path.append {
            let expanded = expansion::expand_value(item, env, 10)?;
            if !paths.contains(&expanded) {
                paths.push(expanded);
            }
        }

        Ok(paths.join(":"))
    }

    // Note: expand_home is no longer needed as expansion module handles all variable expansion
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_parsing() {
        let toml_str = r#"
[global]
EDITOR = "nvim"

[path]
prepend = ["$HOME/.local/bin"]
"#;
        let config: EnvConfig = toml::from_str(toml_str).unwrap();
        assert_eq!(config.global.get("EDITOR").unwrap(), "nvim");
    }
}
