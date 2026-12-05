use anyhow::{Context, Result};
use dirs::home_dir;
use serde::Deserialize;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Default model endpoint when nothing else is configured.
pub const DEFAULT_MODEL_ENDPOINT: &str = "http://127.0.0.1:4000";

/// Read the `env` object from `~/.claude/settings.json` (Claude Code style).
///
/// Returns an empty map when the file or the `env` key is missing or invalid.
/// Values are only used as a fallback when the process environment does not set them.
fn claude_settings_env() -> HashMap<String, String> {
    let mut map = HashMap::new();
    if let Some(home) = home_dir() {
        let path = home.join(".claude").join("settings.json");
        if let Ok(content) = fs::read_to_string(&path) {
            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&content) {
                if let Some(env_obj) = v.get("env").and_then(|e| e.as_object()) {
                    for (k, v) in env_obj {
                        if let Some(s) = v.as_str() {
                            if !s.is_empty() {
                                map.insert(k.clone(), s.to_string());
                            }
                        }
                    }
                }
            }
        }
    }
    map
}

/// Look up `key` in the process environment first, then in `~/.claude/settings.json`'s `env` block.
fn env_or_claude(key: &str) -> Option<String> {
    if let Ok(v) = env::var(key) {
        if !v.is_empty() {
            return Some(v);
        }
    }
    claude_settings_env().get(key).cloned()
}

/// Configuration settings for ommd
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
    /// Who answers permission prompts for the agent.
    #[serde(default)]
    pub prompts: PermissionPrompts,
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

/// Who answers permission prompts for the agent.
///
/// This is independent of [`PermissionMode`]: the mode decides *whether* a
/// prompt is needed; this setting decides *who answers* that prompt.
#[derive(Debug, Deserialize, Clone, Copy, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PermissionPrompts {
    /// Interactively ask the user to approve or deny (default).
    #[default]
    User,
    /// Automatically approve permission prompts without asking.
    Auto,
    /// Automatically deny permission prompts without asking.
    Deny,
}

impl PermissionPrompts {
    /// All valid target values, in canonical order.
    pub const ALL: [PermissionPrompts; 3] = [
        PermissionPrompts::User,
        PermissionPrompts::Auto,
        PermissionPrompts::Deny,
    ];

    /// Parse a target value (case-insensitive). Returns `Err` with a message listing valid values.
    pub fn from_str_value(value: &str) -> Result<Self, String> {
        match value.to_ascii_lowercase().as_str() {
            "user" => Ok(PermissionPrompts::User),
            "auto" => Ok(PermissionPrompts::Auto),
            "deny" => Ok(PermissionPrompts::Deny),
            other => Err(format!(
                "invalid permission-prompts target '{}': expected one of 'user', 'auto', 'deny'",
                other
            )),
        }
    }

    /// Canonical string form used for parsing and display.
    pub fn as_str(&self) -> &'static str {
        match self {
            PermissionPrompts::User => "user",
            PermissionPrompts::Auto => "auto",
            PermissionPrompts::Deny => "deny",
        }
    }
}

impl std::fmt::Display for PermissionPrompts {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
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
    /// Load settings, honoring safe mode.
    ///
    /// In safe mode, **no** custom configuration is read from disk:
    /// no settings files (`ommd.json`/`.claude/settings.json`/`~/.claude/settings.json`,
    /// `OMD_SETTINGS_FILE`), no keybindings, no hooks, no skills paths, no custom model.
    /// Factory defaults are returned, equivalent to a fresh, uncustomized installation.
    ///
    /// Outside safe mode this is identical to [`Settings::load`].
    pub fn load_with_safe_mode(safe_mode: bool) -> Result<Self> {
        if safe_mode {
            return Ok(Self::default());
        }
        Self::load()
    }

    /// Load settings from the standard locations.
    ///
    /// The locations are, in order of precedence:
    ///   1. $OMD_SETTINGS_FILE (if set)
    ///   2. ./ommd.json or ./ommd.yaml (or ./ommd.yml)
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

        // 2. Check local ommd.json/ommd.yaml in current directory
        for file in &["ommd.json", "ommd.yaml", "ommd.yml"] {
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

    /// Get the effective model name.
    ///
    /// Fallback chain: `model.name` in settings → `ANTHROPIC_MODEL` (env, then
    /// `~/.claude/settings.json` `env`) → `"moda"`.
    pub fn model_name(&self) -> String {
        if !self.model.name.is_empty() {
            return self.model.name.clone();
        }
        env_or_claude("ANTHROPIC_MODEL").unwrap_or_else(|| "moda".to_string())
    }

    /// Get the effective model endpoint.
    ///
    /// Fallback chain: `model.endpoint` in settings → `ANTHROPIC_BASE_URL` (env, then
    /// `~/.claude/settings.json` `env`) → `None` (callers apply [`DEFAULT_MODEL_ENDPOINT`]).
    pub fn model_endpoint(&self) -> Option<String> {
        if !self.model.endpoint.is_empty() {
            return Some(self.model.endpoint.clone());
        }
        env_or_claude("ANTHROPIC_BASE_URL")
    }

    /// The effective endpoint, falling back to [`DEFAULT_MODEL_ENDPOINT`].
    pub fn model_endpoint_or_default(&self) -> String {
        self.model_endpoint()
            .unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string())
    }

    /// Get the effective API key.
    ///
    /// Fallback chain: `model.api_key` in settings → `ANTHROPIC_AUTH_TOKEN` →
    /// `ANTHROPIC_API_KEY` (env first, then `~/.claude/settings.json` `env` for each) →
    /// `MODA_API_KEY` (legacy compatibility).
    pub fn model_api_key(&self) -> Option<String> {
        if !self.model.api_key.is_empty() {
            return Some(self.model.api_key.clone());
        }
        env_or_claude("ANTHROPIC_AUTH_TOKEN")
            .or_else(|| env_or_claude("ANTHROPIC_API_KEY"))
            .or_else(|| env::var("MODA_API_KEY").ok().filter(|v| !v.is_empty()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_settings() {
        // Isolate from the developer's shell environment and real ~/.claude/settings.json,
        // which may define ANTHROPIC_* variables.
        let keys = [
            "ANTHROPIC_BASE_URL",
            "ANTHROPIC_MODEL",
            "ANTHROPIC_AUTH_TOKEN",
            "ANTHROPIC_API_KEY",
            "MODA_API_KEY",
            "HOME",
        ];
        let saved: Vec<(&str, Option<String>)> =
            keys.iter().map(|k| (*k, env::var(k).ok())).collect();
        let tmp = std::env::temp_dir().join(format!("ommd-default-test-{}", std::process::id()));
        std::fs::create_dir_all(&tmp).unwrap();
        unsafe {
            for k in &keys {
                if *k == "HOME" {
                    std::env::set_var("HOME", &tmp);
                } else {
                    std::env::remove_var(k);
                }
            }
        }

        let settings = Settings::default();
        assert_eq!(settings.model_name(), "moda");
        assert!(settings.model_endpoint().is_none());
        assert_eq!(settings.model_endpoint_or_default(), DEFAULT_MODEL_ENDPOINT);
        assert!(settings.model_api_key().is_none());
        assert_eq!(settings.permissions.prompts, PermissionPrompts::User);

        unsafe {
            for (k, v) in &saved {
                match v {
                    Some(v) => std::env::set_var(k, v),
                    None => std::env::remove_var(k),
                }
            }
        }
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn test_permission_prompts_deserialize() {
        let settings: Settings = serde_json::from_str(r#"{"permissions":{"prompts":"deny","allow":[],"deny":[]}}"#).unwrap();
        assert_eq!(settings.permissions.prompts, PermissionPrompts::Deny);

        let settings: Settings = serde_json::from_str(r#"{"permissions":{"prompts":"auto","allow":[],"deny":[]}}"#).unwrap();
        assert_eq!(settings.permissions.prompts, PermissionPrompts::Auto);

        // Absent key falls back to the default
        let settings: Settings = serde_json::from_str(r#"{"permissions":{"allow":[],"deny":[]}}"#).unwrap();
        assert_eq!(settings.permissions.prompts, PermissionPrompts::User);

        // Invalid value is rejected at the serde layer
        assert!(serde_json::from_str::<Settings>(r#"{"permissions":{"prompts":"bogus"}}"#).is_err());
    }

    #[test]
    fn test_safe_mode_ignores_custom_settings_file() {
        // AC-051-02: a custom settings file on disk must not be applied in safe mode.
        // Isolate from the developer's shell env and real ~/.claude/settings.json,
        // which may define ANTHROPIC_* variables.
        let iso_keys = [
            "ANTHROPIC_BASE_URL",
            "ANTHROPIC_MODEL",
            "ANTHROPIC_AUTH_TOKEN",
            "ANTHROPIC_API_KEY",
            "MODA_API_KEY",
            "HOME",
        ];
        let saved: Vec<(&str, Option<String>)> =
            iso_keys.iter().map(|k| (*k, env::var(k).ok())).collect();
        let fake_home = std::env::temp_dir().join(format!("ommd-safe-mode-home-{}", std::process::id()));
        std::fs::create_dir_all(&fake_home).unwrap();
        unsafe {
            for k in &iso_keys {
                if *k == "HOME" {
                    std::env::set_var("HOME", &fake_home);
                } else {
                    std::env::remove_var(k);
                }
            }
        }

        let dir = std::env::temp_dir().join(format!("ommd-safe-mode-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let custom = dir.join("custom-settings.json");
        std::fs::write(
            &custom,
            r#"{"permissions":{"prompts":"deny","allow":[],"deny":["rm"]},"model":{"name":"custom-model","endpoint":"https://example.invalid/v1","api_key":"sk-custom"}}"#,
        )
        .unwrap();

        // Sanity check: the custom file is honored in normal mode.
        // SAFETY: single-threaded test binary section; we restore the var afterwards.
        unsafe { std::env::set_var("OMD_SETTINGS_FILE", &custom) };
        let normal = Settings::load_with_safe_mode(false).unwrap();
        assert_eq!(normal.permissions.prompts, PermissionPrompts::Deny);
        assert_eq!(normal.model.name, "custom-model");

        // In safe mode the same environment must yield factory defaults.
        let safe = Settings::load_with_safe_mode(true).unwrap();
        assert_eq!(safe.permissions.prompts, PermissionPrompts::User);
        assert_eq!(safe.model.name, "");
        assert_eq!(safe.model_name(), "moda");
        assert!(safe.permissions.deny.is_empty());
        assert!(safe.keybindings.bindings.is_empty());
        assert!(safe.hooks.hooks.is_empty());
        assert!(safe.skills.paths.is_empty());

        unsafe { std::env::remove_var("OMD_SETTINGS_FILE") };
        let _ = std::fs::remove_dir_all(&dir);
        unsafe {
            for (k, v) in &saved {
                match v {
                    Some(v) => std::env::set_var(k, v),
                    None => std::env::remove_var(k),
                }
            }
        }
        let _ = std::fs::remove_dir_all(&fake_home);
    }

    #[test]
    fn test_permission_prompts_from_str_value() {
        assert_eq!(PermissionPrompts::from_str_value("user").unwrap(), PermissionPrompts::User);
        assert_eq!(PermissionPrompts::from_str_value("AUTO").unwrap(), PermissionPrompts::Auto);
        assert_eq!(PermissionPrompts::from_str_value("Deny").unwrap(), PermissionPrompts::Deny);
        let err = PermissionPrompts::from_str_value("bogus").unwrap_err();
        assert!(err.contains("user") && err.contains("auto") && err.contains("deny"));
    }
}
