use anyhow::{Context, Result};
use dirs::home_dir;
use serde::Deserialize;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::permission_rules::{
    check_rule, partition_rules, writable_settings_path, InspectedRule, PermissionInspection,
    PermissionRuleIssue, RuleList,
};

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
    #[serde(default)]
    pub allow: Vec<String>,
    /// List of denied commands.
    #[serde(default)]
    pub deny: Vec<String>,
}

#[derive(Debug, Deserialize, Clone, Default)]
pub struct KeybindingsSettings {
    /// Keybindings are a map from action to key sequence.
    pub bindings: HashMap<String, String>,
}

/// Claude Code settings.json layout: the top-level `hooks` object maps event
/// names (e.g. "PreToolUse", "Stop") directly to matcher groups:
/// `{"hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "..."}]}]}}`
/// `#[serde(transparent)]` makes this wrapper deserialize as that inner map.
#[derive(Debug, Deserialize, Clone, Default)]
#[serde(transparent)]
pub struct HooksSettings {
    /// Map from event name to matcher groups.
    pub hooks: HashMap<String, Vec<HookMatcher>>,
}

/// Default matcher: matches every tool (`*`).
fn default_hook_matcher() -> String {
    "*".to_string()
}

/// Default hook command type. Only `command` is supported.
fn default_hook_type() -> String {
    "command".to_string()
}

/// One matcher group for a hook event. `matcher` is a regex searched against
/// the (Claude Code style) tool name; missing/empty means match everything.
#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct HookMatcher {
    /// Regex matched against the tool name (search, not full match). Defaults to `*`.
    #[serde(default = "default_hook_matcher")]
    pub matcher: String,
    /// Hook commands to run when the matcher matches.
    #[serde(default)]
    pub hooks: Vec<HookCommand>,
}

impl Default for HookMatcher {
    fn default() -> Self {
        Self {
            matcher: default_hook_matcher(),
            hooks: Vec::new(),
        }
    }
}

/// A single hook command entry (`{"type": "command", "command": "..."}`).
#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct HookCommand {
    /// Hook type; only `command` is supported. Defaults to `command`.
    #[serde(rename = "type", default = "default_hook_type")]
    pub kind: String,
    /// Shell command executed via `sh -c`. Empty commands are skipped.
    #[serde(default)]
    pub command: String,
}

impl Default for HookCommand {
    fn default() -> Self {
        Self {
            kind: default_hook_type(),
            command: String::new(),
        }
    }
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
        Ok(Self::load_with_report(safe_mode).settings)
    }

    /// Load settings from the standard locations.
    ///
    /// Same resolution as [`Settings::load_with_report`], discarding the
    /// permission-rule report. Prefer `load_with_report` when startup
    /// warnings are needed (the CLI uses it to emit them).
    pub fn load() -> Result<Self> {
        Ok(Self::load_with_report(false).settings)
    }

    /// Load settings and report invalid permission rules (SA-125 / REQ-116).
    ///
    /// Sources, in order of precedence (single-file semantics preserved from
    /// the original implementation — the first readable file wins for
    /// non-permission keys):
    ///   1. managed settings: `$OMD_MANAGED_SETTINGS_FILE`, else
    ///      `/etc/oh-my-moda/managed-settings.json` (if present). Managed
    ///      rules are merged ahead of the user/project file's rules
    ///      (managed precedence) and are read-only for this process.
    ///   2. $OMD_SETTINGS_FILE (if set)
    ///   3. ./ommd.json or ./ommd.yaml (or ./ommd.yml)
    ///   4. ./.claude/settings.json or ./.claude/settings.yaml
    ///   5. ~/.claude/settings.json or ~/.claude/settings.yaml
    ///
    /// Invalid rules (see `permission_rules::check_rule`) are dropped from
    /// the effective `permissions.allow`/`deny` lists and reported via
    /// [`SettingsReport::issues`]; they are never silently kept and never
    /// block startup (FR-116-04/05/06).
    pub fn load_with_report(safe_mode: bool) -> SettingsReport {
        if safe_mode {
            return SettingsReport {
                settings: Self::default(),
                issues: Vec::new(),
                warnings: Vec::new(),
                sources: Vec::new(),
            };
        }

        let mut warnings = Vec::new();
        let mut sources: Vec<SettingsSource> = Vec::new();

        // 1. Managed settings (read-only layer, managed precedence for rules).
        let mut managed: Option<(String, PathBuf, Settings)> = None;
        if let Some((layer, path)) = resolve_managed_settings() {
            match Self::from_file(&path) {
                Ok(s) => {
                    sources.push(SettingsSource { layer: layer.clone(), path: path.clone() });
                    managed = Some((layer, path, s));
                }
                Err(e) => {
                    warnings.push(format!(
                        "managed settings 無法載入，已略過（啟動不中斷）：{}：{e:#}",
                        path.display()
                    ));
                }
            }
        }

        // 2-5. User/project file (first readable wins, as before).
        if let Ok(f) = env::var("OMD_SETTINGS_FILE") {
            if !f.is_empty() && !Path::new(&f).exists() {
                warnings.push(format!("OMD_SETTINGS_FILE 指向的檔案不存在，已略過：{f}"));
            }
        }
        let mut file_layer: Option<(String, PathBuf, Settings)> = None;
        for (layer, path) in candidate_settings_paths() {
            if !path.exists() {
                continue;
            }
            match Self::from_file(&path) {
                Ok(s) => {
                    sources.push(SettingsSource { layer: layer.clone(), path: path.clone() });
                    file_layer = Some((layer, path, s));
                    break;
                }
                Err(e) => {
                    // Preserve the historical fall-through behaviour, but say so.
                    warnings.push(format!(
                        "settings 檔無法解析，已略過：{}：{e:#}",
                        path.display()
                    ));
                }
            }
        }

        let (settings, issues) = merge_and_validate(managed, file_layer);

        SettingsReport { settings, issues, warnings, sources }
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

/// 合併 managed 與 user/project 層並驗證規則（純函式，供測試）。
/// managed 規則排在前面（managed 優先）；無效規則從有效清單中剔除並回報。
fn merge_and_validate(
    managed: Option<(String, PathBuf, Settings)>,
    file_layer: Option<(String, PathBuf, Settings)>,
) -> (Settings, Vec<PermissionRuleIssue>) {
    let mut settings = match (&file_layer, &managed) {
        (Some((_, _, f)), Some((_, _, m))) => {
            let mut s = f.clone();
            s.permissions.allow = [m.permissions.allow.clone(), f.permissions.allow.clone()].concat();
            s.permissions.deny = [m.permissions.deny.clone(), f.permissions.deny.clone()].concat();
            s
        }
        (Some((_, _, f)), None) => f.clone(),
        (None, Some((_, _, m))) => m.clone(),
        (None, None) => Settings::default(),
    };

    let mut issues = Vec::new();
    let mut valid_allow = Vec::new();
    let mut valid_deny = Vec::new();
    for (layer, path, s) in managed.iter().chain(file_layer.iter()) {
        let src = path.display().to_string();
        let (ok, mut bad) = partition_rules(&s.permissions.allow, RuleList::Allow, layer, &src);
        valid_allow.extend(ok);
        issues.append(&mut bad);
        let (ok, mut bad) = partition_rules(&s.permissions.deny, RuleList::Deny, layer, &src);
        valid_deny.extend(ok);
        issues.append(&mut bad);
    }
    settings.permissions.allow = valid_allow;
    settings.permissions.deny = valid_deny;
    (settings, issues)
}

/// 來源設定檔（用於警告與 `/permissions` 顯示）。
#[derive(Debug, Clone)]
pub struct SettingsSource {
    /// "managed" | "user" | "project" | "custom"
    pub layer: String,
    pub path: PathBuf,
}

/// `load_with_report` 的回傳值：settings 本體加上規則驗證報告。
#[derive(Debug)]
pub struct SettingsReport {
    pub settings: Settings,
    /// 被略過的無效規則（FR-116-04/05）。
    pub issues: Vec<PermissionRuleIssue>,
    /// 非規則性警告（例如 managed 檔無法解析）。
    pub warnings: Vec<String>,
    /// 實際讀取的 settings 檔案（layer 標籤 + 路徑）。
    pub sources: Vec<SettingsSource>,
}

impl SettingsReport {
    /// 逐筆 warning 行（stderr 用）。
    pub fn warning_lines(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .warnings
            .iter()
            .map(|w| format!("warning: {w}"))
            .collect();
        for i in &self.issues {
            out.push(format!(
                "warning: permission rule skipped: '{}' (layer: {}, source: {}): {}",
                i.rule, i.layer, i.source, i.reason
            ));
        }
        out
    }
}

/// managed settings 的路徑：`$OMD_MANAGED_SETTINGS_FILE` 優先，
/// 否則 `/etc/oh-my-moda/managed-settings.json`（存在時才採用）。
fn resolve_managed_settings() -> Option<(String, PathBuf)> {
    if let Ok(f) = env::var("OMD_MANAGED_SETTINGS_FILE") {
        if !f.is_empty() {
            return Some(("managed".to_string(), PathBuf::from(f)));
        }
    }
    let default = PathBuf::from("/etc/oh-my-moda/managed-settings.json");
    if default.exists() {
        return Some(("managed".to_string(), default));
    }
    None
}

/// 使用者／專案層設定檔候選（依優先序），附 layer 標籤。
fn candidate_settings_paths() -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    if let Ok(file) = env::var("OMD_SETTINGS_FILE") {
        if !file.is_empty() {
            out.push(("custom".to_string(), PathBuf::from(file)));
        }
    }
    for f in ["ommd.json", "ommd.yaml", "ommd.yml"] {
        out.push(("project".to_string(), PathBuf::from(f)));
    }
    for f in [".claude/settings.json", ".claude/settings.yaml", ".claude/settings.yml"] {
        out.push(("project".to_string(), PathBuf::from(f)));
    }
    if let Some(home) = home_dir() {
        for f in ["settings.json", "settings.yaml", "settings.yml"] {
            out.push(("user".to_string(), home.join(".claude").join(f)));
        }
    }
    out
}

/// 檢視所有來源的權限規則（供 `/permissions` 顯示）。
/// 直接讀磁碟，因此反映的是「下次啟動會看到的狀態」。
/// 有效規則照常列出；無效規則標示「將被略過」與原因。
pub fn inspect_permission_rules() -> PermissionInspection {
    let mut rules: Vec<InspectedRule> = Vec::new();
    let mut warnings = Vec::new();

    // managed
    if let Some((layer, path)) = resolve_managed_settings() {
        match Settings::from_file(&path) {
            Ok(s) => push_inspected(&mut rules, &s, &layer, &path),
            Err(e) => warnings.push(format!(
                "managed settings 無法載入：{}：{e:#}",
                path.display()
            )),
        }
    }
    // 使用者／專案層：只顯示第一個可讀檔（與載入邏輯一致）
    for (layer, path) in candidate_settings_paths() {
        if !path.exists() {
            continue;
        }
        match Settings::from_file(&path) {
            Ok(s) => {
                push_inspected(&mut rules, &s, &layer, &path);
                break;
            }
            Err(e) => warnings.push(format!(
                "settings 檔無法解析：{}：{e:#}",
                path.display()
            )),
        }
    }

    PermissionInspection {
        rules,
        warnings,
        writable_target: writable_settings_path(),
    }
}

fn push_inspected(
    out: &mut Vec<InspectedRule>,
    settings: &Settings,
    layer: &str,
    path: &Path,
) {
    let source = path.display().to_string();
    for (list, rules) in [
        (RuleList::Allow, &settings.permissions.allow),
        (RuleList::Deny, &settings.permissions.deny),
    ] {
        for rule in rules {
            out.push(InspectedRule {
                rule: rule.clone(),
                list,
                layer: layer.to_string(),
                source: source.clone(),
                error: check_rule(rule).err(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Serializes tests that mutate process env (HOME / ANTHROPIC_*) so they
    /// cannot race each other within the shared test process.
    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    #[test]
    fn parses_claude_code_hooks_and_missing_permissions_deny() {
        // 貼近真實 ~/.claude/settings.json：頂層含 hooks（Claude Code 格式）、
        // model、env 等未知鍵；permissions 缺 deny（BOOT-3 修復對象）。
        // 注意：不得複製真實 settings.json 內容；以下皆為自建 fixture。
        let json = r#"{
            "env": {"EXAMPLE_FLAG": "1", "EXAMPLE_TOKEN": "not-a-real-token"},
            "model": {"name": "example-model", "endpoint": "http://127.0.0.1:9", "api_key": "not-a-real-key"},
            "permissions": { "allow": ["Bash(cargo *)"] },
            "hooks": {
                "PreToolUse": [
                    { "matcher": "Bash", "hooks": [ { "type": "command", "command": "echo hi" } ] }
                ],
                "Stop": [
                    { "hooks": [ { "type": "command", "command": "echo stop" } ] }
                ]
            },
            "someUnknownFutureKey": {"nested": true}
        }"#;
        let settings: Settings = serde_json::from_str(json).expect("settings must parse");
        assert_eq!(settings.permissions.allow, vec!["Bash(cargo *)"]);
        assert!(settings.permissions.deny.is_empty(), "missing deny must default to empty");
        let pre = settings.hooks.hooks.get("PreToolUse").expect("PreToolUse present");
        assert_eq!(pre.len(), 1);
        assert_eq!(pre[0].matcher, "Bash");
        assert_eq!(pre[0].hooks[0].kind, "command");
        assert_eq!(pre[0].hooks[0].command, "echo hi");
        // Stop 群組缺 matcher → 預設 "*"
        let stop = settings.hooks.hooks.get("Stop").expect("Stop present");
        assert_eq!(stop[0].matcher, "*");
        assert_eq!(stop[0].hooks[0].command, "echo stop");
    }

    #[test]
    fn parses_settings_without_permissions_and_hooks() {
        // 極端情況：完全沒有 permissions / hooks 鍵，整檔仍須可解析。
        let settings: Settings = serde_json::from_str(
            r#"{"model": {"name": "m", "endpoint": "e", "api_key": "k"}}"#,
        )
        .unwrap();
        assert!(settings.permissions.allow.is_empty());
        assert!(settings.permissions.deny.is_empty());
        assert!(settings.hooks.hooks.is_empty());
    }

    #[test]
    fn parses_permissions_with_missing_allow() {
        let settings: Settings =
            serde_json::from_str(r#"{"permissions": {"deny": ["Bash(rm *)"]}}"#).unwrap();
        assert!(settings.permissions.allow.is_empty());
        assert_eq!(settings.permissions.deny, vec!["Bash(rm *)"]);
    }

    #[test]
    fn hook_command_type_defaults_to_command() {
        let json = r#"{"hooks": {"PreToolUse": [{"matcher": "*", "hooks": [{"command": "echo x"}]}]}}"#;
        let settings: Settings = serde_json::from_str(json).unwrap();
        let pre = &settings.hooks.hooks["PreToolUse"];
        assert_eq!(pre[0].hooks[0].kind, "command");
    }

    #[test]
    fn test_default_settings() {
        let _env_guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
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
        let _env_guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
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

    fn make_settings(allow: Vec<&str>, deny: Vec<&str>) -> Settings {
        let mut s = Settings::default();
        s.permissions.allow = allow.into_iter().map(String::from).collect();
        s.permissions.deny = deny.into_iter().map(String::from).collect();
        s
    }

    #[test]
    fn merge_and_validate_drops_invalid_rules_and_keeps_valid() {
        // FR-116-04/05：一條無效規則不影響其他有效規則
        let managed = (
            "managed".to_string(),
            PathBuf::from("/etc/oh-my-moda/managed-settings.json"),
            make_settings(vec!["rm -rf"], vec!["Bash(curl * | sh)"]),
        );
        let file = (
            "project".to_string(),
            PathBuf::from("ommd.json"),
            make_settings(
                vec!["Bash(cargo *)", "Frobnicate(x)"],
                vec!["Bash(rm -rf *)", "Bash()"],
            ),
        );
        let (merged, issues) = merge_and_validate(Some(managed), Some(file));
        // managed 的有效 deny 排在最前（managed 優先）
        assert_eq!(
            merged.permissions.deny,
            vec!["Bash(curl * | sh)".to_string(), "Bash(rm -rf *)".to_string()]
        );
        assert_eq!(merged.permissions.allow, vec!["Bash(cargo *)".to_string()]);
        // 3 條無效：managed allow `rm -rf`、file allow `Frobnicate(x)`、file deny `Bash()`
        assert_eq!(issues.len(), 3);
        assert!(issues.iter().any(|i| i.rule == "rm -rf" && i.layer == "managed"));
        assert!(issues.iter().any(|i| i.rule == "Frobnicate(x)" && i.layer == "project"));
        assert!(issues.iter().any(|i| i.rule == "Bash()" && i.layer == "project"));
    }

    #[test]
    fn merge_and_validate_without_managed_layer_keeps_file_rules() {
        let file = (
            "custom".to_string(),
            PathBuf::from("custom.json"),
            make_settings(vec!["Read(**/*.rs)"], vec!["Bash(rm -rf *)"]),
        );
        let (merged, issues) = merge_and_validate(None, Some(file));
        assert_eq!(merged.permissions.allow, vec!["Read(**/*.rs)".to_string()]);
        assert_eq!(merged.permissions.deny, vec!["Bash(rm -rf *)".to_string()]);
        assert!(issues.is_empty());
    }

    #[test]
    fn warning_lines_name_rule_layer_and_source() {
        // FR-116-06：警告必須含規則、原因與來源
        let report = SettingsReport {
            settings: Settings::default(),
            issues: vec![crate::permission_rules::PermissionRuleIssue {
                rule: "rm -rf".to_string(),
                list: crate::permission_rules::RuleList::Deny,
                layer: "managed".to_string(),
                source: "/etc/oh-my-moda/managed-settings.json".to_string(),
                reason: "規則缺少工具名稱".to_string(),
            }],
            warnings: vec![],
            sources: vec![],
        };
        let lines = report.warning_lines();
        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains("rm -rf"));
        assert!(lines[0].contains("managed"));
        assert!(lines[0].contains("/etc/oh-my-moda/managed-settings.json"));
        assert!(lines[0].contains("規則缺少工具名稱"));
    }

}
