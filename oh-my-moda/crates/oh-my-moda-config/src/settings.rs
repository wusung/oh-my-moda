use anyhow::{Context, Result};
use dirs::home_dir;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

mod context;
mod worktree;
pub use context::ContextSettings;
pub use worktree::WorktreeSettings;

use crate::model_policy::{DefaultResolution, ModelPolicy};
use crate::permission_gate;
use crate::permission_rules::{
    check_rule, partition_rules, writable_settings_path, InspectedRule, PermissionInspection,
    PermissionRuleIssue, RuleList,
};

fn deserialize_tools<'de, D>(deserializer: D) -> Result<Option<Vec<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    // Accept either a string or a sequence of strings.
    // If string, split by commas and/or whitespace.
    // If sequence, collect strings.
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum ToolsValue {
        String(String),
        Seq(Vec<String>),
    }
    match ToolsValue::deserialize(deserializer)? {
        ToolsValue::String(s) => {
            let mut v = Vec::new();
            for part in s.split(|c: char| c == ',' || c.is_whitespace()) {
                let part = part.trim();
                if !part.is_empty() {
                    v.push(part.to_string());
                }
            }
            Ok(Some(v))
        }
        ToolsValue::Seq(seq) => Ok(Some(seq)),
    }
}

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

/// Look up `key` (an `OMMD_*` name) in the process environment — new name first,
/// then its legacy `OMD_*`／`ANTHROPIC_*` aliases with a once-per-process warning —
/// then in `~/.claude/settings.json`'s `env` block (deprecated fallback; the file
/// itself triggers a once-per-process warning when a value is taken from it).
fn env_or_claude(key: &str) -> Option<String> {
    if let Some(v) = crate::env::lookup_env(key) {
        return Some(v);
    }
    let claude = claude_settings_env();
    if let Some(v) = claude.get(key) {
        crate::env::warn_claude_settings_once();
        return Some(v.clone());
    }
    for legacy in crate::env::legacy_names(key) {
        if let Some(v) = claude.get(*legacy) {
            crate::env::warn_legacy_env_once();
            crate::env::warn_claude_settings_once();
            return Some(v.clone());
        }
    }
    None
}

/// 單條 auto mode 規則（對應 settings `autoMode.<category>[]` 中的項目）。
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct AutoModeRule {
    /// 規則標籤，用於識別與過濾（--label 前綿比對）。
    pub label: String,
    /// 人類可讀的說明。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// 適用的工具名稱（如 bash、read、write）。
    pub tool: String,
    /// 可選的參數 pattern（Tool(pattern) 語法）。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
}

/// Auto mode 設定區段（對應 settings 檔的 `autoMode` 鍵）。
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct AutoModeSettings {
    #[serde(default)]
    pub environment: Option<Vec<AutoModeRule>>,
    #[serde(default)]
    pub allow: Option<Vec<AutoModeRule>>,
    #[serde(default)]
    pub soft_deny: Option<Vec<AutoModeRule>>,
    #[serde(default)]
    pub hard_deny: Option<Vec<AutoModeRule>>,
}

/// 內建預設的 auto mode 規則（供 `auto-mode defaults` 與 `auto-mode config` 缺省填充）。
pub fn default_auto_mode_settings() -> AutoModeSettings {
    AutoModeSettings {
        environment: Some(vec![
            AutoModeRule {
                label: "env:workdir".to_string(),
                description: Some("限制操作於目前工作目錄內".to_string()),
                tool: "bash".to_string(),
                pattern: Some("pwd".to_string()),
            },
        ]),
        allow: Some(vec![
            AutoModeRule {
                label: "bash:read-only".to_string(),
                description: Some("允許唯讀 bash 命令".to_string()),
                tool: "bash".to_string(),
                pattern: Some("ls *".to_string()),
            },
            AutoModeRule {
                label: "fs:read".to_string(),
                description: Some("允許檔案讀取".to_string()),
                tool: "fs".to_string(),
                pattern: None,
            },
        ]),
        soft_deny: Some(vec![
            AutoModeRule {
                label: "bash:destructive".to_string(),
                description: Some("需確認的破壞性 bash 命令".to_string()),
                tool: "bash".to_string(),
                pattern: Some("rm *".to_string()),
            },
        ]),
        hard_deny: Some(vec![
            AutoModeRule {
                label: "bash:rm-rf".to_string(),
                description: Some("禁止遞迴刪除".to_string()),
                tool: "bash".to_string(),
                pattern: Some("rm -rf *".to_string()),
            },
        ]),
    }
}

/// Configuration settings for ommd
#[derive(Debug, Deserialize, Clone)]
pub struct Settings {
    /// Model configuration (string or object form; see `ModelSettings`' Deserialize impl)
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
    /// Worktree configuration (REQ-189).
    #[serde(default)]
    pub worktree: WorktreeSettings,
    /// Sandbox configuration (FR-153-17/18 Phase 1：denyRead 軟檢查規格草案)
    #[serde(default)]
    pub sandbox: SandboxSettings,
    /// settings（尤其 permissions 區段）解析失敗時為 true：權限相關呼叫一律拒絕
    /// （互動且 prompts==user 時退回逐次詢問）。不寫回磁碟。
    #[serde(skip)]
    pub permissions_fail_closed: bool,
    /// 觸發 fail-closed 的來源檔案（僅路徑，不含內容）。
    #[serde(skip)]
    pub fail_closed_source: Option<String>,
    #[serde(default)]
    #[serde(rename = "disableAutoMode")]
    pub disable_auto_mode: permission_gate::GateValue,
    /// REQ-175：政策鍵的 per-layer 原始值（由 `from_file` 填入；serde 不處理）。
    #[serde(skip)]
    pub model_policy_raw: PolicyRaw,
    /// REQ-175：合併後的有效 policy（由 `merge_and_validate` 填入）。
    #[serde(skip)]
    pub model_policy: ModelPolicy,
    /// 解析後的 `fallbackModel` 鏈（REQ-174）。`None`＝未設／全無效；元素已去重、上限 3、
    /// `"default"` 已依 `model_name()` 展開。不寫回磁碟。
    #[serde(skip)]
    pub fallback_model: Option<Vec<String>>,
    /// Built-in tools to make available (from `--tools` CLI or settings.tools).
    /// None means use the built-in default (which is bash-only for ommd, per REQ-204).
    /// Some(Vec) means exactly those tools (after validation).
    #[serde(default)]
    #[serde(deserialize_with = "deserialize_tools")]
    pub tools: Option<Vec<String>>,

    /// Allowed tools list (from `--allowed-tools` CLI).
    /// None means no allowlist restriction (all tools allowed unless denied).
    /// Some(Vec) means only these tools are allowed (after applying denylist).
    #[serde(default)]
    #[serde(deserialize_with = "deserialize_tools")]
    pub allowed_tools: Option<Vec<String>>,

    /// Disallowed tools list (from `--disallowed-tools` CLI).
    /// None means no denylist restriction.
    /// Some(Vec) means these tools are disallowed.
    #[serde(default)]
    #[serde(deserialize_with = "deserialize_tools")]
    pub disallowed_tools: Option<Vec<String>>,
    /// Auto mode 規則設定（settings 檔的 `autoMode` 鍵）。
    #[serde(default, rename = "autoMode")]
    pub auto_mode: AutoModeSettings,
    #[serde(skip)]
    pub disable_bypass_gate: permission_gate::GateState,
    #[serde(skip)]
    pub disable_auto_gate: permission_gate::GateState,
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
            worktree: WorktreeSettings::default(),
            sandbox: SandboxSettings::default(),
            permissions_fail_closed: false,
                fail_closed_source: None,
                disable_auto_mode: permission_gate::GateValue::default(),
                model_policy_raw: PolicyRaw::default(),
                model_policy: ModelPolicy::default(),
                fallback_model: None,
                tools: None,
                allowed_tools: None,
                disallowed_tools: None,
                auto_mode: AutoModeSettings::default(),
                disable_bypass_gate: permission_gate::GateState::default(),
                disable_auto_gate: permission_gate::GateState::default(),
        }
    }
}

/// REQ-175：單一 settings 層中 policy 四鍵的原始解析結果。
/// `None` = 該層未出現此鍵；`Some(Err(()))` = 型別錯誤（視同未設＋警告）；`Some(Ok(v))` = 有效值。
#[derive(Debug, Clone, Default)]
pub struct PolicyRaw {
    pub available_models: Option<Result<Vec<String>, ()>>,
    pub denied_models: Option<Result<Vec<String>, ()>>,
    pub available_models_match: Option<Result<String, ()>>,
    pub enforce_available_models: Option<Result<bool, ()>>,
}

/// 從 settings 檔頂層 JSON object 抽出 policy 四鍵（未知鍵照舊忽略）。
/// 型別錯誤不造成該層整體失敗（FR-175-15），僅就該鍵視同未設。
fn take_policy_keys(obj: &serde_json::Map<String, serde_json::Value>) -> PolicyRaw {
    fn get<T: serde::de::DeserializeOwned>(
        obj: &serde_json::Map<String, serde_json::Value>,
        key: &str,
    ) -> Option<Result<T, ()>> {
        obj.get(key)
            .map(|v| serde_json::from_value::<T>(v.clone()).map_err(|_| ()))
    }
    PolicyRaw {
        available_models: get(obj, "availableModels"),
        denied_models: get(obj, "deniedModels"),
        available_models_match: get(obj, "availableModelsMatch"),
        enforce_available_models: get(obj, "enforceAvailableModels"),
    }
}

/// Default 模型（無 settings `model.name`）的 base 值：`OMMD_MODEL`（含 `~/.claude/settings.json`
/// `env` 後備）解析後，再對裸字串別名（opus／sonnet／haiku）展開為對應的
/// `OMMD_DEFAULT_*_MODEL`（語意同 [`resolve_model_alias`]：別名先展開、policy 再作用於
/// 展開後的值，順序與 model_policy 的 `entry_matches` 一致）。對應 env 未設時保留字面值。
fn default_env_model_base() -> String {
    let base = env_or_claude("OMMD_MODEL").unwrap_or_else(|| "moda".to_string());
    crate::model_policy::resolve_alias_str(&base)
}

/// Claude Code parity（裁決 BOOT-3-redo 選項 A）：字串形式的 `model`
/// 恰為 `opus`／`sonnet`／`haiku`（小寫、整串相等）時，依序改用
/// `OMMD_DEFAULT_OPUS_MODEL`／`OMMD_DEFAULT_SONNET_MODEL`／`OMMD_DEFAULT_HAIKU_MODEL`
/// （舊名 `ANTHROPIC_DEFAULT_*_MODEL` 後備，見 env.rs）。
/// 對應 env 未設或為空字串時保留原字面值並於 stderr 印一行警告（含變數名），不報錯、不自創 fallback。
/// 物件形式、其他任何字串、以及 `opus `／`Opus` 等不完全相符者，一律原樣通過。
fn resolve_model_alias(model: &ModelSettings) -> String {
    if !model.from_bare_string {
        return model.name.clone();
    }
    let var = match model.name.as_str() {
        "opus" => Some("OMMD_DEFAULT_OPUS_MODEL"),
        "sonnet" => Some("OMMD_DEFAULT_SONNET_MODEL"),
        "haiku" => Some("OMMD_DEFAULT_HAIKU_MODEL"),
        _ => None,
    };
    let Some(var) = var else {
        return model.name.clone();
    };
    match crate::env::lookup_env(var) {
        Some(v) => v,
        _ => {
            eprintln!(
                "warning: settings model \"{}\" 是內建別名，但環境變數 {var} 未設定；以原字面值送出",
                model.name
            );
            model.name.clone()
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ModelSettings {
    /// The default model to use. If empty, we use the moda model.
    pub name: String,
    /// API endpoint for the model service. If empty, we use the moda default.
    pub endpoint: String,
    /// API key for the model service. If empty, we read from environment variable MODA_API_KEY.
    pub api_key: String,
    /// True when deserialized from a bare string (`"model": "opus"`).
    /// Only bare strings participate in alias resolution (裁決 BOOT-3-redo：
    /// 物件形式 `{name: ...}` 不解析 alias)。
    pub from_bare_string: bool,
}

/// `model` accepts either a bare string (Claude Code writes `"model": "opus"`)
/// or an object (`{"name": ..., "endpoint": ..., "api_key": ...}`).
/// A string maps to `ModelSettings { name, ..Default::default() }`.
/// The object form keeps the pre-existing required-fields behaviour
/// (`name` / `endpoint` / `api_key` all required); anything else (e.g. a number)
/// is a hard error. Implemented as Deserialize on `ModelSettings` itself so that
/// BOTH paths honour it: the whole-`Settings` derive (tests) and the SA-153
/// per-section parser (`section!("model", ModelSettings)`), which is the
/// production path.
impl<'de> Deserialize<'de> for ModelSettings {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum ModelRepr {
            String(String),
            Object {
                name: String,
                endpoint: String,
                api_key: String,
            },
        }

        match ModelRepr::deserialize(deserializer)? {
            ModelRepr::String(name) => Ok(ModelSettings {
                name,
                endpoint: String::new(),
                api_key: String::new(),
                from_bare_string: true,
            }),
            ModelRepr::Object { name, endpoint, api_key } => Ok(ModelSettings {
                name,
                endpoint,
                api_key,
                from_bare_string: false,
            }),
        }
    }
}

fn default_plans_directory() -> String {
    "~/.moda/plans".to_string()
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
    /// List of commands requiring interactive confirmation (命中即詢問；非互動環境拒絕)。
    #[serde(default)]
    pub ask: Vec<String>,
    #[serde(default)]
    #[serde(rename = "disableBypassPermissionsMode")]
    pub disable_bypass_permissions_mode: permission_gate::GateValue,
    #[serde(default)]
    #[serde(rename = "disableAutoMode")]
    pub disable_auto_mode: permission_gate::GateValue,
    /// Directory for saving plan files (default: "~/.moda/plans")
    #[serde(default = "default_plans_directory")]
    pub plans_directory: String,
    /// 設為 true 時整體封鎖所有寫入工作樹外的檔案嘗試（REQ-189 FR-189-10）。
    #[serde(default)]
    pub block_writes_outside_working_directories: bool,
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
#[derive(Debug, Deserialize, Clone, Copy, Default, PartialEq)]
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

/// Sandbox configuration（FR-153-17/18 Phase 1，規格草案，非 OS 強制）。
#[derive(Debug, Deserialize, Clone, Default)]
pub struct SandboxSettings {
    #[serde(default)]
    pub filesystem: SandboxFilesystem,
}

/// `sandbox.filesystem`：目前僅定義 denyRead（路徑前綴清單）。
#[derive(Debug, Deserialize, Clone, Default)]
pub struct SandboxFilesystem {
    /// 禁止 Bash 命令字串中出現的路徑前綴（絕對路徑或 `~` 開頭）。
    /// 比對為「詞法正規化後的元件前綴」；命中即拒絕該呼叫。
    /// 這是軟邊界，不是 OS 層強制隔離（FR-153-18 Phase 1 聲明）。
    #[serde(rename = "denyRead", default)]
    pub deny_read: Vec<String>,
}

/// settings 檔案的分段解析結果：每個 section 獨立解析（FR-153-13）。
/// `failures` 記錄各 section 的失敗原因（已去除可能夾帶的檔案內容）；
/// `fail_closed` 為 true 代表 permissions 或 sandbox section 解析失敗。
#[derive(Debug)]
pub struct ParsedSettings {
    pub settings: Settings,
    /// "section：reason" 清單；空 = 全部成功。
    pub failures: Vec<String>,
    /// permissions 或 sandbox section 解析失敗（或整檔無法解析）。
    pub fail_closed: bool,
    /// `fallbackModel` 頂層鍵的解析結果（REQ-174）。
    pub fallback: FallbackParse,
}

/// `fallbackModel` 頂層鍵的解析結果（REQ-174 / FR-174-01/02）。
#[derive(Debug, Clone, Default)]
pub struct FallbackParse {
    /// 鍵是否存在（不論值是否合法）。
    pub present: bool,
    /// 有效鏈：已移除非法條目、依序去重、截斷至前 3 條；`"default"` 未展開。
    pub chain: Vec<String>,
    /// 解析警告（不含 `warning: ` 前綴）。
    pub warnings: Vec<String>,
}

/// 條目正規化（FR-174-02）：移除非字串／空字串（各一條警告）→ 依序去重（靜默）→
/// 上限 3（超出忽略＋一條 `fallbackModel: N entries ignored (max 3)` 警告）。
fn normalize_fallback_entries(entries: Vec<serde_json::Value>) -> (Vec<String>, Vec<String>) {
    let mut chain: Vec<String> = Vec::new();
    let mut warnings = Vec::new();
    for entry in entries {
        match entry {
            serde_json::Value::String(s) => {
                if s.is_empty() {
                    warnings.push("fallbackModel: ignoring empty string entry".to_string());
                    continue;
                }
                if chain.iter().any(|c| c == &s) {
                    continue;
                }
                chain.push(s);
            }
            _ => warnings.push("fallbackModel: ignoring non-string entry".to_string()),
        }
    }
    if chain.len() > 3 {
        let ignored = chain.len() - 3;
        chain.truncate(3);
        warnings.push(format!("fallbackModel: {ignored} entries ignored (max 3)"));
    }
    (chain, warnings)
}

/// 解析單一層 settings 的 `fallbackModel` 原始值（`None` = 該鍵缺席）。
/// 非陣列值視為未設（FR-174-01）並產生一條 `fallbackModel ignored: expected array of strings` 警告。
pub fn parse_fallback_value(value: Option<&serde_json::Value>) -> FallbackParse {
    let Some(v) = value else { return FallbackParse::default() };
    match v {
        serde_json::Value::Array(items) => {
            let (chain, warnings) = normalize_fallback_entries(items.clone());
            FallbackParse { present: true, chain, warnings }
        }
        _ => FallbackParse {
            present: true,
            chain: Vec::new(),
            warnings: vec!["fallbackModel ignored: expected array of strings".to_string()],
        },
    }
}

/// 解析單一層 settings 的 `tools` 原始值（`None` = 該鍵缺席）。
/// 可以是字串（以逗號或空白分隔）或字串陣列。
fn parse_tools_value(value: Option<&serde_json::Value>) -> Option<Vec<String>> {
    value.and_then(|v| {
        if v.is_string() {
            let s = v.as_str().unwrap();
            // Split by comma or whitespace, trim, drop empty
            let mut vec = Vec::new();
            for part in s.split(|c: char| c == ',' || c.is_whitespace()) {
                let part = part.trim();
                if !part.is_empty() {
                    vec.push(part.to_string());
                }
            }
            Some(vec)
        } else if v.is_array() {
            let mut vec = Vec::new();
            if let Some(arr) = v.as_array() {
                for item in arr {
                    if item.is_string() {
                        vec.push(item.as_str().unwrap().to_string());
                    }
                }
            }
            Some(vec)
        } else {
            None
        }
    })
}

/// 將有效鏈中的 `"default"` 展開為 `primary`（FR-174-03；大小寫敏感、完全符合才算）。
fn expand_fallback_defaults(chain: &[String], primary: &str) -> Vec<String> {
    chain
        .iter()
        .map(|e| if e == "default" { primary.to_string() } else { e.clone() })
        .collect()
}

/// 有效鏈判定：鍵存在且至少一條有效條目（FR-174-01/02(d)：全無效視為未設）。
fn effective_chain(f: &FallbackParse) -> Option<&[String]> {
    if f.present && !f.chain.is_empty() {
        Some(f.chain.as_slice())
    } else {
        None
    }
}

/// `--fallback-model` 旗標解析（FR-174-05）：逗號分隔、各條目 trim；規則同 settings；
/// `"default"` 依 `primary` 展開。全部無效或無有效條目 → `(None, warnings)`（視同未指定，settings 鏈生效）。
/// FR-174-13／FR-175-10：展開後依模型政策過濾；被移除條目計入 warnings；全部被移除 → `(None, warnings)`。
pub fn parse_fallback_model_flag(
    raw: &str,
    primary: &str,
    policy: &ModelPolicy,
) -> (Option<Vec<String>>, Vec<String>) {
    let entries: Vec<serde_json::Value> = raw
        .split(',')
        .map(|s| serde_json::Value::String(s.trim().to_string()))
        .collect();
    let (chain, mut warnings) = normalize_fallback_entries(entries);
    if chain.is_empty() {
        return (None, warnings);
    }
    let chain = expand_fallback_defaults(&chain, primary);
    let (kept, removed) = crate::model_policy::filter_fallback_chain(&chain, policy);
    if removed > 0 {
        warnings.push(format!("fallbackModel：{removed} 個條目被模型政策移除"));
    }
    if kept.is_empty() {
        return (None, warnings);
    }
    (Some(kept), warnings)
}

/// 去除 serde 錯誤訊息中夾帶的引號字串內容，避免把 settings 內容（可能含敏感值）印到 stderr（NFR-153-06）。
fn sanitize_parse_error(msg: &str) -> String {
    let mut out = String::with_capacity(msg.len());
    let mut in_quote = false;
    for c in msg.chars() {
        match c {
            '"' => {
                in_quote = !in_quote;
                out.push('"');
                if in_quote {
                    out.push('…');
                }
            }
            _ if in_quote => {} // 內容不輸出
            _ => out.push(c),
        }
    }
    out
}

impl Settings {
    /// Load settings, honoring safe mode.
    ///
    /// In safe mode, **no** custom configuration is read from disk:
    /// no settings files (`ommd.json`/`.claude/settings.json`/`~/.ommd/settings.json`/`~/.claude/settings.json`,
    /// `OMMD_SETTINGS_FILE`), no keybindings, no hooks, no skills paths, no custom model.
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
    /// Sources, in order of precedence (first readable file wins for non-permission keys):
    ///   1. managed settings (`$OMMD_MANAGED_SETTINGS_FILE`; else `/etc/oh-my-moda/managed-settings.json`).
    ///   2. $OMMD_SETTINGS_FILE (legacy `OMD_SETTINGS_FILE`)
    ///   3. ./ommd.json or ./ommd.yaml|yml
    ///   4. ./.claude/settings.json|yaml
    ///   5. ~/.ommd/settings.json|yaml or ~/.ommd/settings.yml
    ///   6. ~/.claude/settings.json|yaml (deprecated fallback; warns once per process)
    /// Invalid rules are dropped from `permissions.allow`/`deny` and reported via [`SettingsReport::issues`] (FR-116-04/05/06).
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
        let mut fail_closed = false;
        let mut fail_closed_source: Option<String> = None;
        let note_failure = |label: &str, source: &str, warnings: &mut Vec<String>| {
            warnings.push(format!(
                "{label}（fail-closed）：{source}；settings 權限規則可能包含未知的 deny，權限相關呼叫將被拒絕"
            ));
        };

        // 1. Managed settings (read-only layer, managed precedence for rules).
        let mut managed: Option<(String, PathBuf, Settings, FallbackParse)> = None;
        if let Some((layer, path)) = resolve_managed_settings() {
            match Self::from_file(&path) {
                Ok(parsed) => {
                    for f in &parsed.failures {
                        warnings.push(format!(
                            "managed settings 區段無法解析（fail-closed: {}）：{}：{}",
                            if parsed.fail_closed { "是" } else { "否" },
                            path.display(),
                            f
                        ));
                    }
                    if parsed.fail_closed {
                        fail_closed = true;
                        fail_closed_source = Some(path.display().to_string());
                    }
                    sources.push(SettingsSource { layer: layer.clone(), path: path.clone() });
                    managed = Some((layer, path, parsed.settings, parsed.fallback));
                }
                Err(e) => {
                    fail_closed = true;
                    fail_closed_source = Some(path.display().to_string());
                    note_failure(
                        "managed settings 無法載入",
                        &format!("{}：{e:#}", path.display()),
                        &mut warnings,
                    );
                }
            }
        }

        // 2-5. User/project file (first readable wins, as before).
        if let Some(f) = crate::env::lookup_env("OMMD_SETTINGS_FILE") {
            if !Path::new(&f).exists() {
                warnings.push(format!("OMMD_SETTINGS_FILE 指向的檔案不存在，已略過：{f}"));
            }
        }
        let mut file_layer: Option<(String, PathBuf, Settings, FallbackParse)> = None;
        for (layer, path) in candidate_settings_paths() {
            if !path.exists() {
                continue;
            }
            if is_user_claude_settings(&path) {
                crate::env::warn_claude_settings_once();
            }
            match Self::from_file(&path) {
                Ok(parsed) => {
                    for f in &parsed.failures {
                        warnings.push(format!(
                            "settings 區段無法解析（fail-closed: {}）：{}：{}",
                            if parsed.fail_closed { "是" } else { "否" },
                            path.display(),
                            f
                        ));
                    }
                    if parsed.fail_closed {
                        fail_closed = true;
                        if fail_closed_source.is_none() {
                            fail_closed_source = Some(path.display().to_string());
                        }
                    }
                    sources.push(SettingsSource { layer: layer.clone(), path: path.clone() });
                    file_layer = Some((layer, path, parsed.settings, parsed.fallback));
                    break;
                }
                Err(e) => {
                    // 語法損毀：不得 fall-through 到後續候選檔（其 deny 規則可能因此被靜默略過）。
                    // 標記 fail-closed 並停止搜尋；不採用任何 allow 效果。
                    fail_closed = true;
                    if fail_closed_source.is_none() {
                        fail_closed_source = Some(path.display().to_string());
                    }
                    note_failure(
                        "settings 檔無法解析",
                        &format!("{}：{e:#}", path.display()),
                        &mut warnings,
                    );
                    break;
                }
            }
        }
        let (bypass_gate, auto_gate) = permission_gate::eval_gates(&managed, &file_layer, &mut warnings); // REQ-173：merge 取走各層前評估
        let (mut settings, issues, policy_warnings) = merge_and_validate(managed, file_layer); // 彙總 fallback（前）與 policy（後）警告
        settings.permissions_fail_closed = fail_closed;
        settings.fail_closed_source = fail_closed_source;
        permission_gate::apply_gates_to_settings(&mut settings, bypass_gate, auto_gate, &mut warnings);
        // FR-175-07：Default 被 enforce 改道時發一條警告（stderr／warning_lines）。
        if settings.model.name.is_empty() {
            let base = default_env_model_base();
            if let DefaultResolution::Rerouted { from, to } = settings.model_policy.resolve_default(&base) {
                warnings.push(format!(
                    "enforceAvailableModels：Default 模型 '{from}' 不在 availableModels 清單，已改解析為 '{to}'"
                ));
            }
        }
        warnings.extend(policy_warnings);

        SettingsReport { settings, issues, warnings, sources }
    }

    /// 分段解析 settings 檔（FR-153-12/13/15）：各 section 獨立解析；permissions/sandbox 失敗 → `fail_closed`；整檔不可讀 → `Err`。
    fn from_file<P: AsRef<Path>>(path: P) -> Result<ParsedSettings> {
        let path = path.as_ref();
        if !path.exists() {
            anyhow::bail!("File does not exist: {}", path.display());
        }

        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read settings file: {}", path.display()))?;

        let is_yaml = matches!(
            path.extension().and_then(|s| s.to_str()),
            Some("yaml") | Some("yml")
        );
        let value: serde_json::Value = if is_yaml {
            let y: serde_yaml::Value = serde_yaml::from_str(&content).with_context(|| {
                format!("Failed to parse YAML settings file: {}", path.display())
            })?;
            serde_json::to_value(&y).with_context(|| {
                format!("Failed to convert YAML settings file: {}", path.display())
            })?
        } else {
            serde_json::from_str(&content).with_context(|| {
                format!("Failed to parse JSON settings file: {}", path.display())
            })?
        };
        let obj = match value {
            serde_json::Value::Object(m) => m,
            _ => {
                anyhow::bail!(
                    "settings 檔頂層必須是 JSON 物件：{}",
                    path.display()
                )
            }
        };

        let mut failures: Vec<String> = Vec::new();
        macro_rules! section {
            ($key:literal, $ty:ty) => {{
                match obj.get($key) {
                    None => <$ty>::default(),
                    Some(v) => match serde_json::from_value::<$ty>(v.clone()) {
                        Ok(s) => s,
                        Err(e) => {
                            failures.push(format!("{}：{}", $key, sanitize_parse_error(&e.to_string())));
                            <$ty>::default()
                        }
                    },
                }
            }};
        }
        let model = section!("model", ModelSettings);
        let permissions = section!("permissions", PermissionsSettings);
        let keybindings = section!("keybindings", KeybindingsSettings);
        let hooks = section!("hooks", HooksSettings);
        let skills = section!("skills", SkillsSettings);
        let context = section!("context", ContextSettings);
        let worktree = section!("worktree", WorktreeSettings);
        let sandbox = section!("sandbox", SandboxSettings);
        let auto_mode = section!("autoMode", AutoModeSettings);
        let model_policy_raw = take_policy_keys(&obj);
        let fallback = parse_fallback_value(obj.get("fallbackModel"));

        let fail_closed = failures
            .iter()
            .any(|f| f.starts_with("permissions：") || f.starts_with("sandbox："));

        let settings = Settings {
            model,
            permissions,
            keybindings,
            hooks,
            skills,
            context,
            worktree,
            sandbox,
            auto_mode,
            permissions_fail_closed: fail_closed,
            fail_closed_source: fail_closed.then(|| path.display().to_string()),
            // REQ-173：頂層 `disableAutoMode`（GateValue 反序列化不會失敗：任何值皆歸類）
            disable_auto_mode: obj.get("disableAutoMode").and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default(),
            model_policy_raw,
            tools: parse_tools_value(obj.get("tools")),
            // fallback_model 等 per-層欄位在 merge_and_validate 合併後填入；閘門狀態由 apply_gates_to_settings 填入
            ..Settings::default()
        };
        Ok(ParsedSettings { settings, failures, fail_closed, fallback })
    }

    /// Get the effective model name.
    ///
    /// Fallback chain: `model.name` in settings → `OMMD_MODEL` (env, then
    /// `~/.claude/settings.json` `env`; legacy `ANTHROPIC_MODEL` honored with a warning) → `"moda"`.
    ///
    /// `OMMD_MODEL` 為裸字串別名時先展開為 `OMMD_DEFAULT_*_MODEL`，再套用上述 policy
    /// （別名先於 policy 生效，與 `model_policy::entry_matches` 的順序一致）。
    ///
    /// REQ-175 FR-175-07：Default 路徑（未設 `model.name`）在
    /// `enforceAvailableModels=true` 且解析結果不在 availableModels 時，
    /// 改解析為清單中第一個未被 deny 的條目；無可用條目時原樣回傳
    /// （啟動失敗由 [`Settings::startup_model_error`] 負責）。
    pub fn model_name(&self) -> String {
        if !self.model.name.is_empty() {
            return resolve_model_alias(&self.model);
        }
        let base = default_env_model_base();
        match self.model_policy.resolve_default(&base) {
            DefaultResolution::Rerouted { to, .. } => to,
            _ => base,
        }
    }

    /// REQ-175：模型是否可被選用／執行（deny 優先於 allow；未設清單視為全可用）。
    pub fn model_allowed(&self, model: &str) -> bool {
        self.model_policy.is_allowed(model)
    }

    fn policy_detail(&self) -> String {
        format!(
            "允許清單：{}；deniedModels：{}",
            self.model_policy.allowed_display(),
            self.model_policy.denied_display()
        )
    }

    /// REQ-175 FR-175-08(a)／FR-175-05(b)(c)：模型不合規時的拒絕訊息
    /// （含允許清單與被 deny 者，不含憑證）。`None` 代表該模型可用。
    pub fn model_reject_message(&self, model: &str) -> Option<String> {
        if self.model_policy.is_allowed(model) {
            return None;
        }
        Some(format!(
            "模型 '{model}' 不在 availableModels 清單內或被 deniedModels 封鎖。{}",
            self.policy_detail()
        ))
    }

    /// REQ-175 啟動守門：回傳 `Some(訊息)` 表示啟動必須失敗（exit ≠ 0）。
    /// - settings `model.name` 指定的模型不合規（FR-175-08(a)）；
    /// - Default 路徑解析結果被 deny，或 enforce 下無任何可用條目（FR-175-05(d)／FR-175-07／AC-175-15）。
    /// 訊息含允許清單與被 deny 者，不含憑證。
    pub fn startup_model_error(&self) -> Option<String> {
        if !self.model.name.is_empty() {
            let resolved = resolve_model_alias(&self.model);
            return self.model_reject_message(&resolved).map(|m| {
                format!("settings model.name 指定的模型不被允許。{m}")
            });
        }
        let base = default_env_model_base();
        match self.model_policy.resolve_default(&base) {
            DefaultResolution::Blocked => Some(format!(
                "Default 模型 '{base}' 不被允許，且 availableModels 中沒有任何可用條目。{}",
                self.policy_detail()
            )),
            _ => None,
        }
    }

    /// Get the effective model endpoint.
    ///
    /// Fallback chain: `model.endpoint` in settings → `OMMD_BASE_URL` (env, legacy
/// `ANTHROPIC_BASE_URL` honored with a warning; then `~/.claude/settings.json` `env`) →
    /// `None` (callers apply [`DEFAULT_MODEL_ENDPOINT`]).
    pub fn model_endpoint(&self) -> Option<String> {
        if !self.model.endpoint.is_empty() {
            return Some(self.model.endpoint.clone());
        }
        env_or_claude("OMMD_BASE_URL")
    }

    /// The effective endpoint, falling back to [`DEFAULT_MODEL_ENDPOINT`].
    pub fn model_endpoint_or_default(&self) -> String {
        self.model_endpoint()
            .unwrap_or_else(|| DEFAULT_MODEL_ENDPOINT.to_string())
    }

    /// Get the effective API key.
    ///
    /// Fallback chain: `model.api_key` in settings → `OMMD_AUTH_TOKEN` →
    /// `OMMD_API_KEY` (env first, then `~/.claude/settings.json` `env` for each;
    /// legacy `ANTHROPIC_AUTH_TOKEN`/`ANTHROPIC_API_KEY` honored with a warning) →
    /// `MODA_API_KEY` (legacy compatibility).
    pub fn model_api_key(&self) -> Option<String> {
        if !self.model.api_key.is_empty() {
            return Some(self.model.api_key.clone());
        }
        env_or_claude("OMMD_AUTH_TOKEN")
            .or_else(|| env_or_claude("OMMD_API_KEY"))
            .or_else(|| env::var("MODA_API_KEY").ok().filter(|v| !v.is_empty()))
    }
}

/// policy 鍵的單層解析結果（`src` = 非機密來源路徑描述；值引用自 PolicyRaw）。
type PolicyLayerRef<'a, T> = Option<(String, &'a Option<Result<T, ()>>)>;

fn layer_ref<'a, T>(
    layer: Option<&'a (String, PathBuf, Settings, FallbackParse)>,
    pick: fn(&'a PolicyRaw) -> &'a Option<Result<T, ()>>,
) -> PolicyLayerRef<'a, T> {
    layer.map(|(_, p, s, _)| (p.display().to_string(), pick(&s.model_policy_raw)))
}

/// managed-only 的字串陣列鍵（deniedModels）：file 層出現即忽略＋一條警告；
/// managed 型別錯誤 → 視同未設＋警告（FR-175-01／OQ-1）。
fn resolve_managed_only_string_array(
    key: &str,
    managed: PolicyLayerRef<'_, Vec<String>>,
    file: PolicyLayerRef<'_, Vec<String>>,
    warnings: &mut Vec<String>,
) -> Vec<String> {
    if let Some((src, Some(_))) = &file {
        warnings.push(format!("{key} 僅 managed settings 生效，已忽略 {src} 的設定"));
    }
    match managed {
        Some((_, Some(Ok(v)))) => v.clone(),
        Some((src, Some(Err(())))) => {
            warnings.push(format!("{key} 型別錯誤（應為 string 陣列），視同未設：{src}"));
            Vec::new()
        }
        _ => Vec::new(),
    }
}

/// enforceAvailableModels：managed 存在（含無效值）則僅讀 managed，否則讀 file；
/// 型別錯誤 → false＋警告。file 出現且 managed 生效時忽略 file＋一條警告（OQ-1）。
fn resolve_enforce(
    managed: PolicyLayerRef<'_, bool>,
    file: PolicyLayerRef<'_, bool>,
    warnings: &mut Vec<String>,
) -> bool {
    let managed_present = managed.as_ref().map(|(_, r)| r.is_some()).unwrap_or(false);
    let file_present = file.as_ref().map(|(_, r)| r.is_some()).unwrap_or(false);
    if managed_present && file_present {
        let src = file.as_ref().map(|(s, _)| s.as_str()).unwrap_or("file settings");
        warnings.push(format!(
            "enforceAvailableModels 已由 managed settings 設定，已忽略 {src} 的設定"
        ));
    }
    let chosen = if managed_present { managed } else { file };
    match chosen {
        Some((_, Some(Ok(v)))) => *v,
        Some((src, Some(Err(())))) => {
            warnings.push(format!(
                "enforceAvailableModels 型別錯誤（應為 boolean），視同未設：{src}"
            ));
            false
        }
        _ => false,
    }
}

/// availableModels：managed 存在（含無效值）時 managed 勝出、file 同鍵忽略＋一條警告；
/// 型別錯誤 → 視同未設＋警告；空陣列 → 視同未設＋一條警告（OQ-2）。
fn resolve_available(
    managed: PolicyLayerRef<'_, Vec<String>>,
    file: PolicyLayerRef<'_, Vec<String>>,
    warnings: &mut Vec<String>,
) -> Option<Vec<String>> {
    let managed_present = managed.as_ref().map(|(_, r)| r.is_some()).unwrap_or(false);
    let file_present = file.as_ref().map(|(_, r)| r.is_some()).unwrap_or(false);
    if managed_present && file_present {
        let src = file.as_ref().map(|(s, _)| s.as_str()).unwrap_or("file settings");
        warnings.push(format!(
            "availableModels 已由 managed settings 設定，已忽略 {src} 的設定"
        ));
    }
    let chosen = if managed_present { &managed } else { &file };
    let chosen_src = chosen.as_ref().map(|(s, _)| s.clone());
    match chosen {
        Some((_, Some(Ok(v)))) => {
            if v.is_empty() {
                let src = chosen_src.unwrap_or_default();
                warnings.push(format!("availableModels 為空陣列，視同未設：{src}"));
                return None;
            }
            // FR-175-04：best/opusplan/default 保留字一律忽略（過濾後為空 → 視同未設）
            let (reserved, kept): (Vec<&String>, Vec<&String>) = v
                .iter()
                .partition(|e| crate::model_policy::is_reserved_entry(e));
            if !reserved.is_empty() {
                let list = reserved
                    .iter()
                    .map(|s| format!("\"{s}\""))
                    .collect::<Vec<_>>()
                    .join("、");
                warnings.push(format!(
                    "availableModels 中的保留字條目 {list} 已忽略（best/opusplan/default）"
                ));
            }
            if kept.is_empty() {
                let src = chosen_src.unwrap_or_default();
                warnings.push(format!(
                    "availableModels 過濾保留字後為空，視同未設：{src}"
                ));
                None
            } else {
                Some(kept.into_iter().cloned().collect())
            }
        }
        Some((src, Some(Err(())))) => {
            warnings.push(format!(
                "availableModels 型別錯誤（應為 string 陣列），視同未設：{src}"
            ));
            None
        }
        _ => None,
    }
}

/// availableModelsMatch：僅 managed 生效；非 "prefix"/"exact" 或型別錯誤 → "prefix"＋一條警告。
fn resolve_match_mode(
    managed: PolicyLayerRef<'_, String>,
    file: PolicyLayerRef<'_, String>,
    warnings: &mut Vec<String>,
) -> crate::model_policy::MatchMode {
    use crate::model_policy::MatchMode;
    if let Some((src, Some(_))) = &file {
        warnings.push(format!(
            "availableModelsMatch 僅 managed settings 生效，已忽略 {src} 的設定"
        ));
    }
    match managed {
        Some((_, Some(Ok(v)))) => match v.as_str() {
            "exact" => MatchMode::Exact,
            "prefix" => MatchMode::Prefix,
            other => {
                warnings.push(format!(
                    "availableModelsMatch \"{other}\" 無效，視為 \"prefix\""
                ));
                MatchMode::Prefix
            }
        },
        Some((src, Some(Err(())))) => {
            warnings.push(format!(
                "availableModelsMatch 型別錯誤（應為 \"prefix\" 或 \"exact\"），視為 \"prefix\"：{src}"
            ));
            MatchMode::Prefix
        }
        _ => MatchMode::Prefix,
    }
}

/// 從 deniedModels 剔除保留字（best/opusplan/default，REQ-175 OQ-4/FR-175-05）。
fn filter_reserved_denied(denied: Vec<String>, warnings: &mut Vec<String>) -> Vec<String> {
    denied
        .into_iter()
        .filter(|e| {
            if crate::model_policy::is_reserved_entry(e) {
                warnings.push(format!(
                    "deniedModels 中的保留字條目 \"{e}\" 已忽略（best/opusplan/default）"
                ));
                false
            } else {
                true
            }
        })
        .collect()
}

/// 合併 managed 與 user/project 層並驗證規則（純函式，供測試）。
/// managed 規則排在前面（managed 優先）；無效規則從有效清單中剔除並回報。
/// 回傳 `(settings, 權限規則疑義, policy 警告)`。
fn merge_and_validate(
    managed: Option<(String, PathBuf, Settings, FallbackParse)>,
    file_layer: Option<(String, PathBuf, Settings, FallbackParse)>,
) -> (Settings, Vec<PermissionRuleIssue>, Vec<String>) {
    let mut settings = match (&file_layer, &managed) {
        (Some((_, _, f, _)), Some((_, _, m, _))) => {
            let mut s = f.clone();
            s.permissions.allow = [m.permissions.allow.clone(), f.permissions.allow.clone()].concat();
            s.permissions.deny = [m.permissions.deny.clone(), f.permissions.deny.clone()].concat();
            s.permissions.ask = [m.permissions.ask.clone(), f.permissions.ask.clone()].concat();
            s
        }
        (Some((_, _, f, _)), None) => f.clone(),
        (None, Some((_, _, m, _))) => m.clone(),
        (None, None) => Settings::default(),
    };

    // REQ-174 FR-174-04（PM OQ-1 裁決）：fallbackModel 整體取代、不拼接。
    // managed 層（若有效鏈非空）勝出；否則 file 層；否則未設。
    // 兩層的解析警告都會向上傳遞。
    let mut fallback_warnings = Vec::new();
    for layer in managed.iter().chain(file_layer.iter()) {
        fallback_warnings.extend(layer.3.warnings.iter().cloned());
    }
    let effective = managed
        .as_ref()
        .and_then(|m| effective_chain(&m.3))
        .or_else(|| file_layer.as_ref().and_then(|f| effective_chain(&f.3)))
        .map(|chain| expand_fallback_defaults(chain, &settings.model_name()));
    settings.fallback_model = effective;

    let mut issues = Vec::new();
    let mut valid_allow = Vec::new();
    let mut valid_deny = Vec::new();
    let mut valid_ask = Vec::new();
    for (layer, path, s, _) in managed.iter().chain(file_layer.iter()) {
        let src = path.display().to_string();
        let (ok, mut bad) = partition_rules(&s.permissions.allow, RuleList::Allow, layer, &src);
        valid_allow.extend(ok);
        issues.append(&mut bad);
        let (ok, mut bad) = partition_rules(&s.permissions.deny, RuleList::Deny, layer, &src);
        valid_deny.extend(ok);
        issues.append(&mut bad);
        let (ok, mut bad) = partition_rules(&s.permissions.ask, RuleList::Ask, layer, &src);
        valid_ask.extend(ok);
        issues.append(&mut bad);
    }
    settings.permissions.allow = valid_allow;
    settings.permissions.deny = valid_deny;
    settings.permissions.ask = valid_ask;
    // ===== REQ-175：policy 四鍵裁決（OQ-1 層序） =====
    let mut policy_warnings: Vec<String> = Vec::new();
    let m_denied = layer_ref(managed.as_ref(), |r| &r.denied_models);
    let f_denied = layer_ref(file_layer.as_ref(), |r| &r.denied_models);
    let denied = filter_reserved_denied(
        resolve_managed_only_string_array("deniedModels", m_denied, f_denied, &mut policy_warnings),
        &mut policy_warnings,
    );
    let match_mode = resolve_match_mode(
        layer_ref(managed.as_ref(), |r| &r.available_models_match),
        layer_ref(file_layer.as_ref(), |r| &r.available_models_match),
        &mut policy_warnings,
    );
    let enforce = resolve_enforce(
        layer_ref(managed.as_ref(), |r| &r.enforce_available_models),
        layer_ref(file_layer.as_ref(), |r| &r.enforce_available_models),
        &mut policy_warnings,
    );
    let available = resolve_available(
        layer_ref(managed.as_ref(), |r| &r.available_models),
        layer_ref(file_layer.as_ref(), |r| &r.available_models),
        &mut policy_warnings,
    );
    settings.model_policy = ModelPolicy {
        available,
        denied,
        match_mode,
        enforce,
    };
    // Merge tools: managed overrides file, if both are None then None.
    let tools = if let Some((_, _, m, _)) = managed.as_ref() {
        m.tools.clone()
    } else if let Some((_, _, f, _)) = file_layer.as_ref() {
        f.tools.clone()
    } else {
        None
    };
    settings.tools = tools;

    // Merge allowed_tools: managed overrides file, if both are None then None.
    let allowed_tools = if let Some((_, _, m, _)) = managed.as_ref() {
        m.allowed_tools.clone()
    } else if let Some((_, _, f, _)) = file_layer.as_ref() {
        f.allowed_tools.clone()
    } else {
        None
    };
    settings.allowed_tools = allowed_tools;

    // Merge disallowed_tools: managed overrides file, if both are None then None.
    let disallowed_tools = if let Some((_, _, m, _)) = managed.as_ref() {
        m.disallowed_tools.clone()
    } else if let Some((_, _, f, _)) = file_layer.as_ref() {
        f.disallowed_tools.clone()
    } else {
        None
    };
    settings.disallowed_tools = disallowed_tools;

    // FR-174-13／FR-175-10：file/managed 鏈依模型政策過濾；移除後為空視同未設。
    if let Some(chain) = settings.fallback_model.take() {
        let (kept, removed) =
            crate::model_policy::filter_fallback_chain(&chain, &settings.model_policy);
        if removed > 0 {
            policy_warnings.push(format!("fallbackModel：{removed} 個條目被模型政策移除"));
        }
        settings.fallback_model = if kept.is_empty() { None } else { Some(kept) };
    }
    // 聚合兩類警告：fallback 解析警告在前，policy 裁決警告在後。
    let mut merged_warnings = fallback_warnings;
    merged_warnings.extend(policy_warnings);
    (settings, issues, merged_warnings)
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

/// 已印出過的警告行（process 級去重）。確保每條問題規則每次啟動至多輸出一條，
/// 不因多次 `load_with_report` 呼叫而洗版（D-007 (d)）。
static PRINTED_WARNINGS: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<String>>> =
    std::sync::OnceLock::new();

impl SettingsReport {
    /// 同 [`SettingsReport::warning_lines`]，但同一行程內相同內容只回傳一次。
    pub fn warning_lines_once(&self) -> Vec<String> {
        let set = PRINTED_WARNINGS.get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()));
        let mut guard = set.lock().unwrap_or_else(|e| e.into_inner());
        self.warning_lines().into_iter().filter(|l| guard.insert(l.clone())).collect()
    }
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
                "warning: permission rule not in effect: '{}' (layer: {}, source: {}): {}; 此規則不生效，請修正或移除後重新啟動",
                i.rule, i.layer, i.source, i.reason
            ));
        }
        out
    }
}

/// managed settings 的路徑：`$OMMD_MANAGED_SETTINGS_FILE` 優先
/// （舊名 `OMD_MANAGED_SETTINGS_FILE` 後備，命中時警告一次），
/// 否則 `/etc/oh-my-moda/managed-settings.json`（存在時才採用）。
fn resolve_managed_settings() -> Option<(String, PathBuf)> {
    if let Some(f) = crate::env::lookup_env("OMMD_MANAGED_SETTINGS_FILE") {
        return Some(("managed".to_string(), PathBuf::from(f)));
    }
    let default = PathBuf::from("/etc/oh-my-moda/managed-settings.json");
    if default.exists() {
        return Some(("managed".to_string(), default));
    }
    None
}

/// `~/.claude/settings.json|yaml|yml` 是否為「使用者層後備」（相對於專案層 `./.claude/...`）。
fn is_user_claude_settings(path: &Path) -> bool {
    home_dir()
        .map(|home| {
            let base = home.join(".claude");
            ["settings.json", "settings.yaml", "settings.yml"]
                .iter()
                .any(|f| path == base.join(f))
        })
        .unwrap_or(false)
}

/// 使用者／專案層設定檔候選（依優先序），附 layer 標籤。
/// user 層新增 `~/.ommd/settings.json`（優先）；`~/.claude/settings.json` 降為後備。
fn candidate_settings_paths() -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    // Custom settings file (from OMMD_SETTINGS_FILE) always has highest priority
    if let Some(file) = crate::env::lookup_env("OMMD_SETTINGS_FILE") {
        out.push(("custom".to_string(), PathBuf::from(file)));
    }
    // Parse setting sources filter
    let allowed_sources = if let Some(sources) = crate::env::lookup_env("OMMD_SETTING_SOURCES") {
        sources
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect::<HashSet<String>>()
    } else {
        // Default: all sources allowed
        HashSet::from(["user".to_string(), "project".to_string(), "local".to_string()])
    };
    // Project sources
    if allowed_sources.contains(&"project".to_string()) {
        for f in ["ommd.json", "ommd.yaml", "ommd.yml"] {
            out.push(("project".to_string(), PathBuf::from(f)));
        }
        for f in [".claude/settings.json", ".claude/settings.yaml", ".claude/settings.yml"] {
            out.push(("project".to_string(), PathBuf::from(f)));
        }
    }
    // User sources
    if allowed_sources.contains(&"user".to_string()) {
        if let Some(home) = home_dir() {
            for f in ["settings.json", "settings.yaml", "settings.yml"] {
                out.push(("user".to_string(), home.join(".ommd").join(f)));
            }
            for f in ["settings.json", "settings.yaml", "settings.yml"] {
                out.push(("user".to_string(), home.join(".claude").join(f)));
            }
        }
    }
    // Local source (if needed) - we ignore for now as not implemented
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
            Ok(parsed) => {
                for f in &parsed.failures {
                    warnings.push(format!("managed settings 區段無法解析：{}：{}", path.display(), f));
                }
                push_inspected(&mut rules, &parsed.settings, &layer, &path);
            }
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
        if is_user_claude_settings(&path) {
            crate::env::warn_claude_settings_once();
        }
        match Settings::from_file(&path) {
            Ok(parsed) => {
                for f in &parsed.failures {
                    warnings.push(format!("settings 區段無法解析：{}：{}", path.display(), f));
                }
                push_inspected(&mut rules, &parsed.settings, &layer, &path);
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
        (RuleList::Ask, &settings.permissions.ask),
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
mod tests;
