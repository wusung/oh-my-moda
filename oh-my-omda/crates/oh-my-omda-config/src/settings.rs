use anyhow::{Context, Result};
use dirs::home_dir;
use serde::Deserialize;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Configuration settings for omd
#[derive(Debug, Deserialize, Clone)]
pub struct Settings {
    /// Model configuration
    #[serde(default)]
    pub model: ModelSettings,
    /// Permissions configuration
    #[serde(default)]
    pub permissions: PermissionsSettings,
    /// Keybindings configuration
    #[serde(default)]
    pub keybindings: KeybindingsSettings,
    /// Hooks configuration
    #[serde(default)]
    pub hooks: HooksSettings,
    /// Skills configuration
    #[serde(default)]
    pub skills: SkillsSettings,
    /// Context management configuration
    #[serde(default)]
    pub context: ContextSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            model: ModelSettings::default(),
            permissions: PermissionsSettings::default(),
            keybindings: KeybindingsSettings::default(),
            hooks: HooksSettings::default(),
                skills: SkillsSettings::default(),
                context: ContextSettings::default(),
        }
    }
}

#[derive(Debug, Deserialize, Clone, Default)]
pub struct ModelSettings {
    /// The default model to use. If empty, we use the moda model.
    pub name: String,
    /// API endpoint for the model service. If empty, we use the moda default.
    pub endpoint: String,
    /// API key for the model service. If empty, we read from environment variable MODA_API_KEY.
    pub api_key: String,
}

#[derive(Debug, Deserialize, Clone, Default)]
pub struct PermissionsSettings {
    /// Permission mode for the agent.
    #[serde(default)]
    pub mode: PermissionMode,
    /// List of allowed commands (for bash tool). Empty means all allowed (not recommended for production).
    pub allow: Vec<String>,
    /// List of denied commands.
    pub deny: Vec<String>,
}

#[derive(Debug, Deserialize, Clone, Default)]
pub struct KeybindingsSettings {
    /// Keybindings are a map from action to key sequence.
    pub bindings: HashMap<String, String>,
}

#[derive(Debug, Deserialize, Clone, Default)]
pub struct HooksSettings {
    /// Hooks are a map from hook name to a list of command strings to execute.
    pub hooks: HashMap<String, Vec<String>>,
}

/// Permission mode for the agent.
#[derive(Debug, Deserialize, Clone, Copy, Default)]
pub enum PermissionMode {
    /// Require approval for each tool invocation.
    #[default]
    Manual,
    /// Allow the agent to auto-accept tool invocations that are read-only and have no side effects.
    Plan,
    /// Allow the agent to auto-accept tool invocations that are read-only and have no side effects, and also allow the agent to create files and directories.
    Accept,
    /// Allow auto-accept with edits (legacy name).
    AcceptEdits,
    /// Auto mode (legacy name).
    Auto,
    /// BypassPermissions (legacy name).
    BypassPermissions,
    /// DontAsk (legacy name).
    DontAsk,
}

/// Skills configuration
#[derive(Debug, Deserialize, Clone, Default)]
pub struct SkillsSettings {
    /// List of directories to search for skills. Empty means use built-in skills only.
    #[serde(default)]
    pub paths: Vec<String>,
    /// Whether to automatically load skills from the configured paths on startup.
    #[serde(default = "SkillsSettings::default_auto_load")]
    pub auto_load: bool,
}

impl SkillsSettings {
    fn default_auto_load() -> bool {
        true
    }
}

/// Context management configuration
#[derive(Debug, Deserialize, Clone, Default)]
pub struct ContextSettings {
    /// Enable automatic context compaction. Can be "auto", "tokens:<threshold>", or "disabled"
    #[serde(default)]
    pub autocompact: String,
    /// Maximum summary length as percentage of original (0-100)
    #[serde(default = "ContextSettings::default_summary_length")]
    pub summary_length: u8,
    /// Whether to preserve /remember items during compaction
    #[serde(default = "ContextSettings::default_preserve_remember")]
    pub preserve_remember: bool,
}

impl ContextSettings {
    fn default_summary_length() -> u8 {
        30 // 30% of original length by default
    }

    fn default_preserve_remember() -> bool {
        true
    }
}

impl Settings {
    /// Load settings from the standard locations.
    ///
    /// The locations are, in order of precedence:
    ///   1. $OMD_SETTINGS_FILE (if set)
    ///   2. ./omd.json or ./omd.yaml (or ./omd.yml)
    ///   3. ./.claude/settings.json or ./.claude/settings.yaml
    ///   4. ~/.claude/settings.json or ~/.claude/settings.yaml
    ///
    /// If no file is found, returns the default settings.
    pub fn load() -> Result<Self> {
        // 1. Check environment variable OMD_SETTINGS_FILE
        if let Ok(file) = env::var("OMD_SETTINGS_FILE") {
            if !file.is_empty() {
                if let Ok(settings) = Self::from_file(&file) {
                    return Ok(settings);
                }
            }
        }

        // 2. Check local omd.json/omd.yaml in current directory
        for file in &["omd.json", "omd.yaml", "omd.yml"] {
            if let Ok(settings) = Self::from_file(file) {
                return Ok(settings);
            }
        }

        // 3. Check .claude directory in current directory
        for file in &[".claude/settings.json", ".claude/settings.yaml", ".claude/settings.yml"] {
            if let Ok(settings) = Self::from_file(file) {
                return Ok(settings);
            }
        }

        // 4. Check ~/.claude directory
        if let Some(home) = home_dir() {
            let claude_dir = home.join(".claude");
            for file in &["settings.json", "settings.yaml", "settings.yml"] {
                let path = claude_dir.join(file);
                if let Ok(settings) = Self::from_file(&path) {
                    return Ok(settings);
                }
            }
        }

        // If none found, return default
        Ok(Self::default())
    }

    fn from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path = path.as_ref();
        if !path.exists() {
            anyhow::bail!("File does not exist: {}", path.display());
        }

        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read settings file: {}", path.display()))?;

        let settings = if path.extension().and_then(|s| s.to_str()) == Some("yaml")
            || path.extension().and_then(|s| s.to_str()) == Some("yml")
        {
            serde_yaml::from_str(&content)
                .with_context(|| format!("Failed to parse YAML settings file: {}", path.display()))?
        } else {
            // Assume JSON
            serde_json::from_str(&content)
                .with_context(|| format!("Failed to parse JSON settings file: {}", path.display()))?
        };

        Ok(settings)
    }

    /// Get the effective model name. If the model name is empty, we return "moda" to indicate the default moda model.
    pub fn model_name(&self) -> String {
        if self.model.name.is_empty() {
            "moda".to_string()
        } else {
            self.model.name.clone()
        }
    }

    /// Get the effective model endpoint. If empty, we return a default (to be implemented by the model crate).
    pub fn model_endpoint(&self) -> Option<String> {
        if self.model.endpoint.is_empty() {
            None
        } else {
            Some(self.model.endpoint.clone())
        }
    }

    /// Get the effective API key. If empty, we try to read from the environment variable MODA_API_KEY.
    pub fn model_api_key(&self) -> Option<String> {
        if !self.model.api_key.is_empty() {
            return Some(self.model.api_key.clone());
        }
        env::var("MODA_API_KEY").ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_settings() {
        let settings = Settings::default();
        assert_eq!(settings.model_name(), "moda");
        assert!(settings.model_endpoint().is_none());
        assert!(settings.model_api_key().is_none());
    }
}
