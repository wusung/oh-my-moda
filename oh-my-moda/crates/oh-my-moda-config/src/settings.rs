use anyhow::{Context, Result};
use dirs::home_dir;
use serde::Deserialize;
use std::collections::HashMap;
use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use crate::model_policy::{DefaultResolution, ModelPolicy};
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
                sandbox: SandboxSettings::default(),
                permissions_fail_closed: false,
                fail_closed_source: None,
                model_policy_raw: PolicyRaw::default(),
                model_policy: ModelPolicy::default(),
                fallback_model: None,
                tools: None,
                allowed_tools: None,
                disallowed_tools: None,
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
    /// Directory for saving plan files (default: "~/.moda/plans")
    #[serde(default = "default_plans_directory")]
    pub plans_directory: String,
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
    ///
    /// Sources, in order of precedence (single-file semantics preserved from
    /// the original implementation — the first readable file wins for
    /// non-permission keys):
    ///   1. managed settings: `$OMMD_MANAGED_SETTINGS_FILE` (legacy `OMD_MANAGED_SETTINGS_FILE`
    ///      honored with a once-per-process warning), else
    ///      `/etc/oh-my-moda/managed-settings.json` (if present). Managed
    ///      rules are merged ahead of the user/project file's rules
    ///      (managed precedence) and are read-only for this process.
    ///   2. $OMMD_SETTINGS_FILE (if set; legacy `OMD_SETTINGS_FILE` honored with a
    ///      once-per-process warning)
    ///   3. ./ommd.json or ./ommd.yaml (or ./ommd.yml)
    ///   4. ./.claude/settings.json or ./.claude/settings.yaml
    ///   5. ~/.ommd/settings.json or ~/.ommd/settings.yaml (or ~/.ommd/settings.yml)
    ///   6. ~/.claude/settings.json or ~/.claude/settings.yaml (deprecated fallback;
    ///      warns once per process when used)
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

        // merge_and_validate 彙總 policy 與 fallback 兩類警告（fallback 在前、policy 在後）。
        let (mut settings, issues, policy_warnings) = merge_and_validate(managed, file_layer);
        settings.permissions_fail_closed = fail_closed;
        settings.fail_closed_source = fail_closed_source;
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

    /// 分段解析 settings 檔（FR-153-12/13/15）：
    /// 各 section（model/permissions/keybindings/hooks/skills/context/sandbox）獨立解析，
    /// 單一 section 失敗不影響其他 section；permissions 或 sandbox 失敗 → `fail_closed`。
    /// 整檔無法讀取／非物件頂層／YAML 無法轉換 → `Err`（呼叫端應視為 fail-closed）。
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
        let sandbox = section!("sandbox", SandboxSettings);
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
            sandbox,
            permissions_fail_closed: fail_closed,
            fail_closed_source: fail_closed.then(|| path.display().to_string()),
            model_policy_raw,
            model_policy: ModelPolicy::default(),
            // per-層解析在 merge_and_validate 合併後填入
            fallback_model: None,
            tools: parse_tools_value(obj.get("tools")),
            allowed_tools: None,
            disallowed_tools: None,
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

    fn set_env_var(key: &str, value: Option<&str>) -> Option<String> {
        let saved = env::var(key).ok();
        unsafe {
            match value {
                Some(v) => std::env::set_var(key, v),
                None => std::env::remove_var(key),
            }
        }
        saved
    }

    fn restore_env_var(key: &str, saved: Option<String>) {
        unsafe {
            match saved {
                Some(v) => std::env::set_var(key, v),
                None => std::env::remove_var(key),
            }
        }
    }

    #[test]
    fn alias_opus_sonnet_haiku_resolve_from_env() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut saved = [
            set_env_var("OMMD_DEFAULT_OPUS_MODEL", Some("test-opus-id")),
            set_env_var("OMMD_DEFAULT_SONNET_MODEL", Some("test-sonnet-id")),
            set_env_var("OMMD_DEFAULT_HAIKU_MODEL", Some("test-haiku-id")),
        ];
        for (alias, var) in [("opus", "test-opus-id"), ("sonnet", "test-sonnet-id"), ("haiku", "test-haiku-id")] {
            let json = format!(r#"{{"model": "{alias}"}}"#);
            let settings: Settings = serde_json::from_str(&json).unwrap();
            assert_eq!(settings.model_name(), var, "alias {alias} should resolve from env");
        }
        restore_env_var("OMMD_DEFAULT_OPUS_MODEL", std::mem::take(&mut saved[0]));
        restore_env_var("OMMD_DEFAULT_SONNET_MODEL", std::mem::take(&mut saved[1]));
        restore_env_var("OMMD_DEFAULT_HAIKU_MODEL", std::mem::take(&mut saved[2]));
    }

    #[test]
    fn alias_without_env_falls_back_to_literal() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let saved = [
            set_env_var("OMMD_DEFAULT_OPUS_MODEL", None),
            set_env_var("OMMD_DEFAULT_SONNET_MODEL", None),
            set_env_var("OMMD_DEFAULT_HAIKU_MODEL", None),
            set_env_var("ANTHROPIC_DEFAULT_OPUS_MODEL", None),
            set_env_var("ANTHROPIC_DEFAULT_SONNET_MODEL", None),
            set_env_var("ANTHROPIC_DEFAULT_HAIKU_MODEL", None),
        ];
        for alias in ["opus", "sonnet", "haiku"] {
            let json = format!(r#"{{"model": "{alias}"}}"#);
            let settings: Settings = serde_json::from_str(&json).unwrap();
            assert_eq!(settings.model_name(), alias, "alias {alias} without env must stay literal");
        }
        for (idx, var) in [
            "OMMD_DEFAULT_OPUS_MODEL",
            "OMMD_DEFAULT_SONNET_MODEL",
            "OMMD_DEFAULT_HAIKU_MODEL",
            "ANTHROPIC_DEFAULT_OPUS_MODEL",
            "ANTHROPIC_DEFAULT_SONNET_MODEL",
            "ANTHROPIC_DEFAULT_HAIKU_MODEL",
        ]
        .iter()
        .enumerate()
        {
            set_env_var(var, saved[idx].as_deref());
        }
    }

    #[test]
    fn alias_not_applied_to_object_form() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let saved = set_env_var("OMMD_DEFAULT_OPUS_MODEL", Some("test-opus-id"));
        let settings: Settings =
            serde_json::from_str(r#"{"model": {"name": "opus", "endpoint": "", "api_key": ""}}"#).unwrap();
        assert_eq!(settings.model_name(), "opus");
        set_env_var("OMMD_DEFAULT_OPUS_MODEL", saved.as_deref());
    }

    #[test]
    fn alias_requires_exact_lowercase_match() {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let saved = set_env_var("OMMD_DEFAULT_OPUS_MODEL", Some("test-opus-id"));
        for name in ["Opus", "opus ", " opus", "OPUS", "opusplan"] {
            let json = format!(r#"{{"model": {name:?}}}"#);
            let settings: Settings = serde_json::from_str(&json).unwrap();
            assert_eq!(settings.model_name(), name, "{name:?} must not be treated as alias");
        }
        set_env_var("OMMD_DEFAULT_OPUS_MODEL", saved.as_deref());
    }

    #[test]
    fn model_as_bare_string_maps_to_name() {
        // Claude Code 真實格式：`"model": "opus"`（字串）。
        // 載入成功、name=="opus"，permissions/deny 與 hooks 仍可讀。
        let json = r#"{
            "model": "opus",
            "permissions": { "deny": ["Bash(git stash*)"] },
            "hooks": {
                "PreToolUse": [
                    { "matcher": "Bash", "hooks": [ { "type": "command", "command": "echo guard" } ] }
                ]
            }
        }"#;
        let settings: Settings = serde_json::from_str(json).expect("string model must parse");
        assert_eq!(settings.model.name, "opus");
        assert_eq!(settings.model.endpoint, "");
        assert_eq!(settings.model.api_key, "");
        assert_eq!(settings.permissions.deny, vec!["Bash(git stash*)"]);
        let pre = settings.hooks.hooks.get("PreToolUse").expect("PreToolUse present");
        assert_eq!(pre[0].hooks[0].command, "echo guard");
    }

    #[test]
    fn model_as_object_keeps_existing_behavior() {
        let json = r#"{"model": {"name": "example-model", "endpoint": "http://127.0.0.1:9", "api_key": "not-a-real-key"}}"#;
        let settings: Settings = serde_json::from_str(json).expect("object model must parse");
        assert_eq!(settings.model.name, "example-model");
        assert_eq!(settings.model.endpoint, "http://127.0.0.1:9");
        assert_eq!(settings.model.api_key, "not-a-real-key");
    }

    #[test]
    fn model_as_number_is_rejected() {
        // Settings 層直接解析：數字 model → 解析失敗。
        let json = r#"{"model": 123, "permissions": {"deny": ["Bash(rm *)"]}}"#;
        assert!(serde_json::from_str::<Settings>(json).is_err());
    }

    #[test]
    fn model_number_section_degrades_via_from_file() {
        // SA-153 生產路徑：section 級降級——model 回退預設、permissions 不受影響、warnings 指明 model。
        let content = r#"{"model": 123, "permissions": {"deny": ["Bash(rm *)"]}}"#;
        let (report, base) = load_isolated(content);
        assert_eq!(report.settings.model.name, "", "model 區段回退預設值");
        assert_eq!(report.settings.permissions.deny, vec!["Bash(rm *)".to_string()]);
        assert!(!report.settings.permissions_fail_closed, "model 失敗不得觸發 fail-closed");
        assert!(
            report.warnings.iter().any(|w| w.contains("model")),
            "warnings 應指出 model 區段，實際: {:?}",
            report.warnings
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn alias_opus_resolves_via_from_file() {
        // 生產路徑（load_with_report → from_file → section!）：
        // 字串 model "opus" + env 設 → 解析為 env 值（§3-1 關鍵路徑）。
        // 注意：不可在外層再拿 ENV_LOCK（load_isolated 內部已持鎖，Mutex 不可重入），
        // 故此處以單一臨界區塊自行完成 env 注入與還原。
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let saved_opus = env::var("OMMD_DEFAULT_OPUS_MODEL").ok();
        // 同 load_isolated 的隔離：HOME/OMMD_SETTINGS_FILE 指向暫存目錄
        let (base, file) = isolated_settings_env("alias-from-file", r#"{"model": "opus"}"#);
        let saved: Vec<(&str, Option<String>)> = ["HOME", "OMMD_SETTINGS_FILE", "OMMD_MANAGED_SETTINGS_FILE"]
            .iter()
            .map(|k| (*k, env::var(k).ok()))
            .collect();
        unsafe {
            std::env::set_var("HOME", base.join("home"));
            std::env::set_var("OMMD_SETTINGS_FILE", &file);
            std::env::set_var("OMMD_DEFAULT_OPUS_MODEL", "test-opus-id-e2e");
            std::env::remove_var("OMMD_MANAGED_SETTINGS_FILE");
        }
        let report = Settings::load_with_report(false);
        let resolved = report.settings.model_name();
        unsafe {
            for (k, v) in &saved {
                match v {
                    Some(v) => std::env::set_var(k, v),
                    None => std::env::remove_var(k),
                }
            }
            match saved_opus {
                Some(v) => std::env::set_var("OMMD_DEFAULT_OPUS_MODEL", v),
                None => std::env::remove_var("OMMD_DEFAULT_OPUS_MODEL"),
            }
        }
        assert_eq!(resolved, "test-opus-id-e2e");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn model_string_loads_via_from_file() {
        // 生產路徑：字串 model 不再觸發 section 失敗，hooks/deny 正常載入且無 model 警告。
        let content = r#"{
            "model": "opus",
            "permissions": {"deny": ["Bash(git stash)"]},
            "hooks": {"PreToolUse": [{"matcher": "Bash", "hooks": [{"type": "command", "command": "echo guard"}]}]}
        }"#;
        let (report, base) = load_isolated(content);
        assert_eq!(report.settings.model.name, "opus");
        assert_eq!(report.settings.permissions.deny, vec!["Bash(git stash)".to_string()]);
        assert!(
            !report.warnings.iter().any(|w| w.contains("model")),
            "字串 model 不應產生 model 警告，實際: {:?}",
            report.warnings
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn model_key_missing_uses_default() {
        let settings: Settings = serde_json::from_str(r#"{"permissions": {"deny": ["Bash(rm *)"]}}"#).unwrap();
        assert_eq!(settings.model.name, "");
        assert_eq!(settings.model.endpoint, "");
        assert_eq!(settings.model.api_key, "");
        assert_eq!(settings.permissions.deny, vec!["Bash(rm *)"]);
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
        // which may define ANTHROPIC_* variables (legacy names honored as fallback).
        let keys = [
            "OMMD_BASE_URL",
            "OMMD_MODEL",
            "OMMD_AUTH_TOKEN",
            "OMMD_API_KEY",
            "MODA_API_KEY",
            "ANTHROPIC_BASE_URL",
            "ANTHROPIC_MODEL",
            "ANTHROPIC_AUTH_TOKEN",
            "ANTHROPIC_API_KEY",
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
        // which may define ANTHROPIC_* variables (legacy names honored as fallback).
        let iso_keys = [
            "OMMD_BASE_URL",
            "OMMD_MODEL",
            "OMMD_AUTH_TOKEN",
            "OMMD_API_KEY",
            "MODA_API_KEY",
            "ANTHROPIC_BASE_URL",
            "ANTHROPIC_MODEL",
            "ANTHROPIC_AUTH_TOKEN",
            "ANTHROPIC_API_KEY",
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
        unsafe { std::env::set_var("OMMD_SETTINGS_FILE", &custom) };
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

        unsafe { std::env::remove_var("OMMD_SETTINGS_FILE") };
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
            FallbackParse::default(),
        );
        let file = (
            "project".to_string(),
            PathBuf::from("ommd.json"),
            make_settings(
                vec!["Bash(cargo *)", "Frobnicate(x)"],
                vec!["Bash(rm -rf *)", "Bash()"],
            ),
            FallbackParse::default(),
        );
        let (merged, issues, _policy_warnings) = merge_and_validate(Some(managed), Some(file));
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
            FallbackParse::default(),
        );
        let (merged, issues, _policy_warnings) = merge_and_validate(None, Some(file));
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
        // D-007：警告必須引述規則原文並明示「不生效」
        assert!(lines[0].contains("not in effect"), "實際：{}", lines[0]);
        assert!(lines[0].contains("不生效"), "實際：{}", lines[0]);
    }

    /// 建立隔離的 settings 載入環境：暫存 HOME、暫存 OMMD_SETTINGS_FILE，
    /// 並移除 managed 層干擾。回傳 (temp_dir, settings_path)；呼叫端負責 remove_dir_all。
    fn isolated_settings_env(test_name: &str, content: &str) -> (PathBuf, PathBuf) {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let seq = SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let base = std::env::temp_dir().join(format!(
            "ommd-settings-test-{}-{}-{}",
            test_name,
            std::process::id(),
            seq
        ));
        let home = base.join("home");
        std::fs::create_dir_all(&home).unwrap();
        let file = base.join("settings.json");
        std::fs::write(&file, content).unwrap();
        (base, file)
    }

    /// 以隔離環境呼叫 load_with_report；還原所有 env。
    /// ANTHROPIC_MODEL 與 ANTHROPIC_DEFAULT_*_MODEL（以及 OMMD_MODEL／OMMD_DEFAULT_*_MODEL 新名）於 load 期間亦清除，
    /// 避免外部環境變數改變 `model_name()`／alias 解析結果使測試不具決定性。
    fn load_isolated(content: &str) -> (SettingsReport, PathBuf) {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let (base, file) = isolated_settings_env("load", content);
        let saved: Vec<(&str, Option<String>)> = [
            "HOME",
            "OMMD_SETTINGS_FILE",
            "OMD_SETTINGS_FILE",
            "OMMD_MANAGED_SETTINGS_FILE",
            "OMD_MANAGED_SETTINGS_FILE",
            "OMMD_MODEL",
            "OMMD_DEFAULT_OPUS_MODEL",
            "OMMD_DEFAULT_SONNET_MODEL",
            "OMMD_DEFAULT_HAIKU_MODEL",
            "ANTHROPIC_MODEL",
            "ANTHROPIC_DEFAULT_OPUS_MODEL",
            "ANTHROPIC_DEFAULT_SONNET_MODEL",
            "ANTHROPIC_DEFAULT_HAIKU_MODEL",
        ]
        .iter()
        .map(|k| (*k, env::var(k).ok()))
        .collect();
        unsafe {
            std::env::set_var("HOME", base.join("home"));
            std::env::set_var("OMMD_SETTINGS_FILE", &file);
            std::env::remove_var("OMD_SETTINGS_FILE");
            std::env::remove_var("OMMD_MANAGED_SETTINGS_FILE");
            std::env::remove_var("OMD_MANAGED_SETTINGS_FILE");
            std::env::remove_var("OMMD_MODEL");
            std::env::remove_var("OMMD_DEFAULT_OPUS_MODEL");
            std::env::remove_var("OMMD_DEFAULT_SONNET_MODEL");
            std::env::remove_var("OMMD_DEFAULT_HAIKU_MODEL");
            std::env::remove_var("ANTHROPIC_MODEL");
            std::env::remove_var("ANTHROPIC_DEFAULT_OPUS_MODEL");
            std::env::remove_var("ANTHROPIC_DEFAULT_SONNET_MODEL");
            std::env::remove_var("ANTHROPIC_DEFAULT_HAIKU_MODEL");
        }
        let report = Settings::load_with_report(false);
        unsafe {
            for (k, v) in &saved {
                match v {
                    Some(v) => std::env::set_var(k, v),
                    None => std::env::remove_var(k),
                }
            }
        }
        (report, base)
    }

    #[test]
    fn fail_closed_on_truncated_json_ac153_04() {
        // AC-153-04：語法損毀 → fail-closed 啟動警告；非互動環境權限呼叫將被拒（矩陣見 decide 單元測試）
        let (report, base) = load_isolated(r#"{"permissions": {"allow": ["Bash(cargo *)"],"#);
        assert!(report.settings.permissions_fail_closed, "語法損毀必須 fail-closed");
        assert!(report.settings.fail_closed_source.is_some());
        assert!(
            report.warnings.iter().any(|w| w.contains("fail-closed")),
            "warnings 應含 fail-closed 提示，實際: {:?}",
            report.warnings
        );
        // 語法損毀時不得產生任何 allow 效果（permissions 退回預設空清單）
        assert!(report.settings.permissions.allow.is_empty());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn fail_closed_permissions_type_error_other_sections_load_ac153_05() {
        // AC-153-05：permissions 區段型別錯誤 → 該區段 fail-closed；其他區段照常載入
        let content = r#"{
            "model": {"name": "example-model", "endpoint": "http://127.0.0.1:9", "api_key": "k"},
            "permissions": {"deny": "not-a-list"}
        }"#;
        let (report, base) = load_isolated(content);
        assert!(report.settings.permissions_fail_closed, "permissions 型別錯誤 → fail-closed");
        assert_eq!(report.settings.model.name, "example-model", "其他區段照常載入");
        assert!(report.settings.permissions.deny.is_empty());
        assert!(report.settings.permissions.allow.is_empty());
        assert!(
            report.warnings.iter().any(|w| w.contains("permissions")),
            "warnings 應指出 permissions 區段，實際: {:?}",
            report.warnings
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn non_permissions_type_error_does_not_fail_closed() {
        // 非 permissions/sandbox 區段型別錯誤：fail_closed 保持 false，permissions 正常生效
        let content = r#"{
            "model": {"name": 123},
            "permissions": {"allow": ["Bash(cargo *)"]}
        }"#;
        let (report, base) = load_isolated(content);
        assert!(!report.settings.permissions_fail_closed);
        assert_eq!(report.settings.permissions.allow, vec!["Bash(cargo *)".to_string()]);
        assert_eq!(report.settings.model.name, "", "model 區段回退預設值");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn sandbox_section_type_error_fails_closed() {
        // sandbox 區段型別錯誤同樣觸發 fail-closed（其內容與權限決策相關）
        let content = r#"{"sandbox": {"filesystem": {"denyRead": "not-a-list"}}}"#;
        let (report, base) = load_isolated(content);
        assert!(report.settings.permissions_fail_closed);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn sandbox_deny_read_parses_and_defaults_empty() {
        let report_src = r#"{"sandbox": {"filesystem": {"denyRead": ["~/.ssh", "/etc/secrets"]}}}"#;
        let (report, base) = load_isolated(report_src);
        assert!(!report.settings.permissions_fail_closed);
        assert_eq!(
            report.settings.sandbox.filesystem.deny_read,
            vec!["~/.ssh".to_string(), "/etc/secrets".to_string()]
        );
        let _ = std::fs::remove_dir_all(&base);

        let (report2, base2) = load_isolated(r#"{"model": {"name": "m"}}"#);
        assert!(report2.settings.sandbox.filesystem.deny_read.is_empty());
        let _ = std::fs::remove_dir_all(&base2);
    }

    #[test]
    fn ask_rules_are_merged_and_validated() {
        let mut file = make_settings(vec!["Bash(cargo *)"], vec![]);
        file.permissions.ask = vec!["Bash(git push *)".to_string(), "not-a-rule".to_string()];
        let (merged, issues, _policy_warnings) = merge_and_validate(None, Some(("project".to_string(), PathBuf::from("ommd.json"), file, FallbackParse::default())));
        // 有效 ask 規則被保留；無效的被剔除並回報
        assert_eq!(merged.permissions.ask, vec!["Bash(git push *)".to_string()]);
        assert!(issues.iter().any(|i| i.list == crate::permission_rules::RuleList::Ask && i.rule == "not-a-rule"));
    }

    #[test]
    fn fail_closed_parse_failure_yields_no_allow_effect() {
        // 直接驗證 from_file：parse 失敗的 sections 一律回退預設值（無 allow 效果）
        let base = std::env::temp_dir().join(format!("ommd-fromfile-{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        let file = base.join("bad.json");
        std::fs::write(&file, r#"{"permissions": {"allow": 123}}"#).unwrap();
        let parsed = Settings::from_file(&file).expect("整檔仍是合法 JSON，應走 section 級降級");
        assert!(parsed.fail_closed);
        assert!(parsed.settings.permissions.allow.is_empty());
        assert!(parsed.failures.iter().any(|f| f.starts_with("permissions：")));
        let _ = std::fs::remove_dir_all(&base);
    }

    // ===== REQ-175：模型選擇治理測試 =====

    use crate::model_policy::{filter_fallback_chain, MatchMode, ModelPolicy};

    /// 隔離環境載入：可同時提供 managed 層與 file 層；OMMD_MODEL 與
    /// ANTHROPIC_DEFAULT_*_MODEL 於 load 期間清除（避免外部環境別名相等污染判定）。
    /// 注意：還原後斷言階段看得到外部環境，斷言不得依賴這些變數的值。
    fn load_policy_isolated(
        file_content: Option<&str>,
        managed_content: Option<&str>,
    ) -> (SettingsReport, PathBuf) {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let base = std::env::temp_dir().join(format!(
            "ommd-policy-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(base.join("home")).unwrap();
        let file = base.join("settings.json");
        if let Some(c) = file_content {
            std::fs::write(&file, c).unwrap();
        }
        let managed_path = base.join("managed.json");
        if let Some(c) = managed_content {
            std::fs::write(&managed_path, c).unwrap();
        }
        let saved: Vec<(&str, Option<String>)> = [
            "HOME",
            "OMMD_SETTINGS_FILE",
            "OMMD_MANAGED_SETTINGS_FILE",
            "OMMD_MODEL",
            "OMMD_DEFAULT_OPUS_MODEL",
            "OMMD_DEFAULT_SONNET_MODEL",
            "OMMD_DEFAULT_HAIKU_MODEL",
            "ANTHROPIC_MODEL",
            "ANTHROPIC_DEFAULT_OPUS_MODEL",
            "ANTHROPIC_DEFAULT_SONNET_MODEL",
            "ANTHROPIC_DEFAULT_HAIKU_MODEL",
            "OMD_SETTINGS_FILE",
            "OMD_MANAGED_SETTINGS_FILE",
        ]
        .iter()
        .map(|k| (*k, env::var(k).ok()))
        .collect();
        unsafe {
            std::env::set_var("HOME", base.join("home"));
            match file_content {
                Some(_) => std::env::set_var("OMMD_SETTINGS_FILE", &file),
                None => std::env::remove_var("OMMD_SETTINGS_FILE"),
            }
            match managed_content {
                Some(_) => std::env::set_var("OMMD_MANAGED_SETTINGS_FILE", &managed_path),
                None => std::env::remove_var("OMMD_MANAGED_SETTINGS_FILE"),
            }
            std::env::remove_var("OMMD_MODEL");
            std::env::remove_var("OMMD_DEFAULT_OPUS_MODEL");
            std::env::remove_var("OMMD_DEFAULT_SONNET_MODEL");
            std::env::remove_var("OMMD_DEFAULT_HAIKU_MODEL");
            std::env::remove_var("ANTHROPIC_MODEL");
            std::env::remove_var("ANTHROPIC_DEFAULT_OPUS_MODEL");
            std::env::remove_var("ANTHROPIC_DEFAULT_SONNET_MODEL");
            std::env::remove_var("ANTHROPIC_DEFAULT_HAIKU_MODEL");
        }
        let report = Settings::load_with_report(false);
        unsafe {
            for (k, v) in &saved {
                match v {
                    Some(v) => std::env::set_var(k, v),
                    None => std::env::remove_var(k),
                }
            }
        }
        (report, base)
    }

    /// 以隔離環境呼叫 load_with_report（同時設定 managed 層檔案）。
    fn load_isolated_with_managed(content: &str, managed_content: &str) -> (SettingsReport, PathBuf) {
        let _guard = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let (base, file) = isolated_settings_env("load-managed", content);
        let managed_file = base.join("managed-settings.json");
        std::fs::write(&managed_file, managed_content).unwrap();
        let saved: Vec<(&str, Option<String>)> = ["HOME", "OMD_SETTINGS_FILE", "OMD_MANAGED_SETTINGS_FILE"]
            .iter()
            .map(|k| (*k, env::var(k).ok()))
            .collect();
        unsafe {
            std::env::set_var("HOME", base.join("home"));
            std::env::set_var("OMD_SETTINGS_FILE", &file);
            std::env::set_var("OMD_MANAGED_SETTINGS_FILE", &managed_file);
        }
        let report = Settings::load_with_report(false);
        unsafe {
            for (k, v) in &saved {
                match v {
                    Some(v) => std::env::set_var(k, v),
                    None => std::env::remove_var(k),
                }
            }
        }
        (report, base)
    }

    fn policy(available: Option<Vec<&str>>, denied: &[&str], match_mode: MatchMode, enforce: bool) -> ModelPolicy {
        ModelPolicy {
            available: available.map(|v| v.into_iter().map(str::to_string).collect()),
            denied: denied.iter().map(|s| s.to_string()).collect(),
            match_mode,
            enforce,
        }
    }

    #[test]
    fn req175_prefix_blocks_and_allows_by_version() {
        // FR-175-03／AC-175-06：prefix（預設）
        let p = policy(Some(vec!["claude-opus-5"]), &[], MatchMode::Prefix, false);
        assert!(p.is_allowed("claude-opus-5"));
        assert!(p.is_allowed("claude-opus-5-5"));
        assert!(p.is_allowed("claude-opus-5-20250901"));
        assert!(!p.is_allowed("claude-opus-6"));
        assert!(!p.is_allowed("claude-sonnet-5"));
        assert!(!p.is_allowed("claude-opus-50")); // 無 "-" 分隔不成立
    }

    #[test]
    fn req175_exact_dated_exception_ac175_05() {
        // FR-175-04／AC-175-05：exact 模式
        let p = policy(Some(vec!["claude-opus-5"]), &[], MatchMode::Exact, false);
        assert!(!p.is_allowed("claude-opus-5-5"));
        assert!(p.is_allowed("claude-opus-5"));
        assert!(p.is_allowed("claude-opus-5-20250901")); // dated 例外
        assert!(!p.is_allowed("claude-opus-5-20250901x")); // 非 8 位日期
        assert!(!p.is_allowed("claude-opus-5-2025091")); // 7 位
        let q = policy(Some(vec!["claude-opus-4-5"]), &[], MatchMode::Exact, false);
        assert!(q.is_allowed("claude-opus-4-5"));
        assert!(q.is_allowed("claude-opus-4-5-20251101"));
        assert!(!q.is_allowed("claude-opus-4-6"));
    }

    #[test]
    fn req175_family_alias_both_modes() {
        // FR-175-03(c)／FR-175-04：家族別名放行整個家族（prefix 與 exact 皆然）
        for mode in [MatchMode::Prefix, MatchMode::Exact] {
            let p = policy(Some(vec!["opus"]), &[], mode, false);
            assert!(p.is_allowed("opus"));
            assert!(p.is_allowed("claude-opus-5"));
            assert!(p.is_allowed("claude-opus-5-5"));
            assert!(p.is_allowed("claude-opus-5-20250901"));
            assert!(!p.is_allowed("claude-sonnet-5"));
            assert!(!p.is_allowed("claude-haiku-4-5"));
        }
    }

    #[test]
    fn req175_denied_wins_over_allowed() {
        // FR-175-05／FR-175-06：deny 優先於 allow
        let p = policy(Some(vec!["opus"]), &["claude-opus-5-5"], MatchMode::Prefix, false);
        assert!(!p.is_allowed("claude-opus-5-5"));
        assert!(p.is_allowed("claude-opus-5"));
        // 家族 deny 封鎖整族
        let p2 = policy(Some(vec!["opus"]), &["opus"], MatchMode::Prefix, false);
        assert!(!p2.is_allowed("claude-opus-5-5"));
        // deny「無次版本 ID 封鎖後續次版本」
        let p3 = policy(Some(vec!["claude-opus-5-5"]), &["claude-opus-5"], MatchMode::Prefix, false);
        assert!(!p3.is_allowed("claude-opus-5-5"));
        assert!(!p3.is_allowed("claude-opus-5-0"));
    }

    #[test]
    fn req175_denied_not_in_available_list_still_blocks() {
        // FR-175-05：末端 deny 即使 allow 清單未涵蓋也封鎖（防禦）
        let p = policy(Some(vec!["sonnet"]), &["claude-opus-5-5"], MatchMode::Prefix, false);
        assert!(!p.is_allowed("claude-opus-5-5"));
        assert!(p.is_allowed("claude-sonnet-4-5"));
    }

    #[test]
    fn req175_enforce_reroutes_default_to_first_available() {
        // FR-175-07／OQ-6／AC-175-07 對應：enforce + 清單 → Default 改解析為清單首個未 deny 條目
        // 條目用非別名，避免外部 ANTHROPIC_DEFAULT_*_MODEL 環境變數干擾判定
        let p = policy(Some(vec!["claude-haiku-4-5"]), &[], MatchMode::Prefix, true);
        match p.resolve_default("moda") {
            crate::model_policy::DefaultResolution::Rerouted { from, to } => {
                assert_eq!(from, "moda");
                assert_eq!(to, "claude-haiku-4-5");
            }
            other => panic!("expect Rerouted, got {other:?}"),
        }
        // 首個被 deny → 次個可用（用非別名條目，避免環境變數影響判定）
        let p2 = policy(
            Some(vec!["claude-haiku-4-5", "claude-sonnet-4-5"]),
            &["claude-haiku-4-5"],
            MatchMode::Prefix,
            true,
        );
        match p2.resolve_default("moda") {
            crate::model_policy::DefaultResolution::Rerouted { to, .. } => {
                assert_eq!(to, "claude-sonnet-4-5")
            }
            other => panic!("expect Rerouted, got {other:?}"),
        }
    }

    #[test]
    fn req175_enforce_all_denied_blocks_default() {
        // FR-175-05(d)／FR-175-07：全部被 deny → Blocked（非別名條目）
        let p = policy(Some(vec!["claude-haiku-4-5"]), &["claude-haiku-4-5"], MatchMode::Prefix, true);
        assert_eq!(
            p.resolve_default("moda"),
            crate::model_policy::DefaultResolution::Blocked
        );
    }

    #[test]
    fn req175_enforce_false_keeps_default() {
        // FR-175-07／FR-175-14：enforce=false 且 Default 未被 deny → 原樣
        let p = policy(Some(vec!["sonnet"]), &[], MatchMode::Prefix, false);
        assert_eq!(
            p.resolve_default("opus-something"),
            crate::model_policy::DefaultResolution::Unchanged
        );
    }

    #[test]
    fn req175_denied_default_blocked_even_without_enforce() {
        // FR-175-05(d)／OQ-5 fail-closed：Default 被 deny → Blocked，即使 enforce=false
        let p = policy(None, &["moda"], MatchMode::Prefix, false);
        assert_eq!(
            p.resolve_default("moda"),
            crate::model_policy::DefaultResolution::Blocked
        );
    }

    #[test]
    fn req175_fallback_chain_filtering() {
        // FR-175-10：剔除清單外／被 deny 條目，回傳剩餘與剔除數
        let p = policy(Some(vec!["a", "b"]), &[], MatchMode::Prefix, false);
        let (kept, removed) = filter_fallback_chain(
            &["a".to_string(), "b".to_string(), "c".to_string()],
            &p,
        );
        assert_eq!(kept, vec!["a".to_string(), "b".to_string()]);
        assert_eq!(removed, 1);
        let (kept, removed) = filter_fallback_chain(&["x".to_string()], &p);
        assert!(kept.is_empty());
        assert_eq!(removed, 1);
        let denied = policy(Some(vec!["a", "b"]), &["a"], MatchMode::Prefix, false);
        let (kept, removed) =
            filter_fallback_chain(&["a".to_string(), "b".to_string()], &denied);
        assert_eq!(kept, vec!["b".to_string()]);
        assert_eq!(removed, 1);
    }

    #[test]
    fn req175_file_denied_models_ignored_with_warning() {
        // AC-175-04／FR-175-02：file 層 deniedModels 忽略＋恰一條警告
        let (report, base) = load_policy_isolated(
            Some(r#"{"deniedModels": ["claude-opus-5-5"]}"#),
            None,
        );
        assert!(report.settings.model_policy.denied.is_empty());
        let hits: Vec<_> = report
            .warnings
            .iter()
            .filter(|w| w.contains("deniedModels"))
            .collect();
        assert_eq!(hits.len(), 1, "應恰一條 deniedModels 警告，實際: {:?}", report.warnings);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn req175_managed_denied_applies_and_file_ignored() {
        // FR-175-02：managed deniedModels 生效；file 同名鍵忽略＋警告
        let (report, base) = load_policy_isolated(
            Some(r#"{"deniedModels": ["claude-sonnet-5"]}"#),
            Some(r#"{"deniedModels": ["claude-opus-5-5"]}"#),
        );
        assert_eq!(report.settings.model_policy.denied, vec!["claude-opus-5-5".to_string()]);
        assert!(report
            .warnings
            .iter()
            .any(|w| w.contains("deniedModels") && w.contains("忽略")));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn req175_managed_denied_overrides_file_available() {
        // AC-175-03：managed deniedModels 勝出；file availableModels 仍生效（兩鍵不互斥），deny 勝出
        let (report, base) = load_policy_isolated(
            Some(r#"{"availableModels": ["opus"]}"#),
            Some(r#"{"deniedModels": ["claude-opus-5-5"]}"#),
        );
        assert!(!report.settings.model_allowed("claude-opus-5-5"));
        assert!(report.settings.model_allowed("claude-opus-5"));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn req175_file_available_match_ignored_with_warning() {
        // FR-175-02：availableModelsMatch 僅 managed 生效；file 出現 → 忽略＋警告
        let (report, base) = load_policy_isolated(
            Some(r#"{"availableModelsMatch": "exact", "availableModels": ["claude-opus-5"]}"#),
            None,
        );
        assert_eq!(report.settings.model_policy.match_mode, MatchMode::Prefix);
        assert!(report
            .warnings
            .iter()
            .any(|w| w.contains("availableModelsMatch") && w.contains("忽略")));
        assert!(report.settings.model_allowed("claude-opus-5-5"));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn req175_exact_mode_from_managed() {
        // AC-175-05（經 managed 層頒布 exact）
        let (report, base) = load_policy_isolated(
            Some(r#"{"availableModels": ["claude-opus-5"]}"#),
            Some(r#"{"availableModelsMatch": "exact"}"#),
        );
        assert_eq!(report.settings.model_policy.match_mode, MatchMode::Exact);
        assert!(!report.settings.model_allowed("claude-opus-5-5"));
        assert!(report.settings.model_allowed("claude-opus-5-20250901"));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn req175_exact_mode_invalid_value_falls_back_to_prefix() {
        // AC-175-14：availableModelsMatch: "bogus" → prefix＋警告
        let (report, base) = load_policy_isolated(
            None,
            Some(r#"{"availableModelsMatch": "bogus"}"#),
        );
        assert_eq!(report.settings.model_policy.match_mode, MatchMode::Prefix);
        assert!(report
            .warnings
            .iter()
            .any(|w| w.contains("bogus") && w.contains("prefix")));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn req175_enforce_managed_beats_file() {
        // AC-175-08／FR-175-02：managed enforce=true 勝過 file enforce=false＋警告
        let (report, base) = load_policy_isolated(
            Some(r#"{"enforceAvailableModels": false}"#),
            Some(r#"{"enforceAvailableModels": true}"#),
        );
        assert!(report.settings.model_policy.enforce);
        assert!(report
            .warnings
            .iter()
            .any(|w| w.contains("enforceAvailableModels") && w.contains("忽略")));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn req175_enforce_from_file_when_no_managed() {
        // FR-175-02：無 managed 層時讀 file
        let (report, base) = load_policy_isolated(
            Some(r#"{"enforceAvailableModels": true}"#),
            None,
        );
        assert!(report.settings.model_policy.enforce);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn req175_available_models_managed_wins_over_file() {
        // FR-175-02：managed availableModels 勝出；file 同鍵忽略＋警告
        let (report, base) = load_policy_isolated(
            Some(r#"{"availableModels": ["sonnet"]}"#),
            Some(r#"{"availableModels": ["haiku"]}"#),
        );
        assert_eq!(
            report.settings.model_policy.available.as_deref(),
            Some(&["haiku".to_string()][..])
        );
        assert!(report
            .warnings
            .iter()
            .any(|w| w.contains("availableModels") && w.contains("忽略")));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn req175_empty_available_array_treated_as_unset() {
        // AC-175-09／OQ-2：[] 視同未設＋恰一條警告
        let (report, base) = load_policy_isolated(Some(r#"{"availableModels": []}"#), None);
        assert!(report.settings.model_policy.available.is_none());
        let hits: Vec<_> = report
            .warnings
            .iter()
            .filter(|w| w.contains("availableModels"))
            .collect();
        assert_eq!(hits.len(), 1, "實際: {:?}", report.warnings);
        // 未設清單：任意模型可用
        assert!(report.settings.model_allowed("claude-opus-5-5"));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn req175_wrong_type_available_models_no_panic() {
        // AC-175-13／FR-175-15：型別錯誤視同未設＋警告，不 panic
        let (report, base) = load_policy_isolated(Some(r#"{"availableModels": "sonnet"}"#), None);
        assert!(report.settings.model_policy.available.is_none());
        assert!(report
            .warnings
            .iter()
            .any(|w| w.contains("availableModels") && w.contains("型別")));
        assert!(report.settings.model_allowed("anything-goes"));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn req175_wrong_type_bool_and_array_handled() {
        // FR-175-15：enforce 型別錯 → false＋警告；deniedModels 型別錯 → 視同未設＋警告
        let (report, base) = load_policy_isolated(
            Some(r#"{"enforceAvailableModels": "yes", "deniedModels": "not-an-array"}"#),
            None,
        );
        assert!(!report.settings.model_policy.enforce);
        assert!(report.settings.model_policy.denied.is_empty());
        assert!(report
            .warnings
            .iter()
            .any(|w| w.contains("enforceAvailableModels")));
        assert!(report.warnings.iter().any(|w| w.contains("deniedModels")));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn req175_enforce_reroutes_default_and_warns() {
        // AC-175-07／FR-175-07：enforce=true＋清單＋Default 不在清單 → 改解析為首個可用條目＋一條警告
        // 條目用非別名避免外部 ANTHROPIC_DEFAULT_*_MODEL 環境變數干擾判定
        let (report, base) = load_policy_isolated(
            Some(r#"{"enforceAvailableModels": true, "availableModels": ["claude-haiku-4-5"]}"#),
            None,
        );
        assert_eq!(report.settings.model_name(), "claude-haiku-4-5");
        assert!(report
            .warnings
            .iter()
            .any(|w| w.contains("enforceAvailableModels") && w.contains("moda") && w.contains("claude-haiku-4-5")));
        assert!(report.settings.startup_model_error().is_none());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn req175_enforce_all_denied_blocks_startup() {
        // AC-175-15／FR-175-05(d)／FR-175-07：清單全部被 deny → 啟動失敗訊息（含清單與被 deny 者）
        let (report, base) = load_policy_isolated(
            Some(r#"{"enforceAvailableModels": true, "availableModels": ["haiku"]}"#),
            Some(r#"{"deniedModels": ["haiku"]}"#),
        );
        let err = report
            .settings
            .startup_model_error()
            .expect("應回傳啟動錯誤");
        assert!(err.contains("haiku"), "錯誤訊息應含清單內容：{err}");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn req175_model_name_path_rejected() {
        // FR-175-08(a)：settings model.name 不合規 → startup_model_error 回傳 Some
        // 用非別名 model 值，避免外部 ANTHROPIC_DEFAULT_*_MODEL 干擾解析
        let (report, base) = load_policy_isolated(
            Some(r#"{"availableModels": ["claude-sonnet-4-5"], "model": "claude-opus-5-5"}"#),
            None,
        );
        let err = report
            .settings
            .startup_model_error()
            .expect("model.name 不合規應回傳啟動錯誤");
        assert!(err.contains("claude-sonnet-4-5"), "錯誤訊息應列出允許清單：{err}");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn req175_compliant_model_name_ok() {
        // 用非別名 model 值，避免外部 ANTHROPIC_DEFAULT_*_MODEL 干擾解析
        let (report, base) = load_policy_isolated(
            Some(r#"{"availableModels": ["claude-sonnet-4-5"], "model": "claude-sonnet-4-5"}"#),
            None,
        );
        assert!(report.settings.startup_model_error().is_none());
        assert_eq!(report.settings.model_name(), "claude-sonnet-4-5");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn req175_no_keys_is_fail_open_and_silent() {
        // FR-175-14／AC-175-12（行為面）：未設任何鍵 → 無 policy 警告、全部可用
        let (report, base) = load_policy_isolated(Some(r#"{"model": "some-model"}"#), None);
        assert!(report.settings.model_allowed("anything-at-all"));
        assert!(report.settings.startup_model_error().is_none());
        assert!(!report
            .warnings
            .iter()
            .any(|w| w.contains("availableModels") || w.contains("deniedModels") || w.contains("enforceAvailableModels")));
        assert_eq!(report.settings.model_name(), "some-model");
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn req175_reject_message_contains_lists() {
        // FR-175-08／NFR-175-03：拒絕訊息含允許清單與被 deny 者，單行、無機密
        let (report, base) = load_policy_isolated(
            Some(r#"{"availableModels": ["sonnet"]}"#),
            Some(r#"{"deniedModels": ["claude-opus-5-5"]}"#),
        );
        let msg = report
            .settings
            .model_reject_message("claude-opus-5-5")
            .expect("deny 命中應回訊息");
        assert!(msg.contains("sonnet"));
        assert!(msg.contains("claude-opus-5-5"));
        assert!(!msg.contains('\n'), "警告/錯誤訊息必須單行");
        // 清單內的模型不拒絕；清單外的模型拒絕（FR-175-08 的兩條路徑）
        assert!(report.settings.model_reject_message("sonnet").is_none());
        assert!(report.settings.model_reject_message("claude-opus-5").is_some());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn req175_reserved_entries_in_available_list_filtered() {
        // FR-175-04：availableModels 中保留字一律忽略（含過濾後為空 → 視同未設）
        let (report, base) = load_policy_isolated(
            Some(r#"{"availableModels": ["default", "sonnet"]}"#),
            Some(r#"{"deniedModels": ["opusplan"]}"#),
        );
        assert_eq!(
            report.settings.model_policy.available.as_deref(),
            Some(&["sonnet".to_string()][..])
        );
        assert!(report.settings.model_policy.denied.is_empty());
        assert!(report.settings.model_allowed("sonnet"));
        assert!(!report.settings.model_allowed("default"));
        assert!(report.warnings.iter().any(|w| w.contains("default") && w.contains("保留字")));
        assert!(report.warnings.iter().any(|w| w.contains("opusplan")));
        let _ = std::fs::remove_dir_all(&base);

        let (report2, base2) = load_policy_isolated(Some(r#"{"availableModels": ["default"]}"#), None);
        assert!(report2.settings.model_policy.available.is_none());
        assert!(report2.settings.model_allowed("anything"));
        let _ = std::fs::remove_dir_all(&base2);
    }
    #[test]
    fn fallback_model_non_array_is_unset_with_warning() {
        let (report, base) = load_isolated(r#"{"fallbackModel": "gpt-4"}"#);
        assert!(report.settings.fallback_model.is_none());
        assert!(
            report.warnings.iter().any(|w| w.contains("fallbackModel ignored: expected array of strings")),
            "warnings: {:?}",
            report.warnings
        );
        assert!(report.warning_lines().iter().any(|l| l == "warning: fallbackModel ignored: expected array of strings"));
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn fallback_model_invalid_entries_dropped_with_warnings() {
        let (report, base) = load_isolated(r#"{"fallbackModel": ["a", 1, "", "b"]}"#);
        assert_eq!(
            report.settings.fallback_model.as_deref(),
            Some(&["a".to_string(), "b".to_string()][..])
        );
        assert!(report.warnings.iter().any(|w| w.contains("non-string")), "warnings: {:?}", report.warnings);
        assert!(report.warnings.iter().any(|w| w.contains("empty string")), "warnings: {:?}", report.warnings);
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn fallback_model_dedup_and_cap_at_three() {
        let (report, base) = load_isolated(r#"{"fallbackModel": ["a", "a", "b", "c", "d"]}"#);
        assert_eq!(
            report.settings.fallback_model.as_deref(),
            Some(&["a".to_string(), "b".to_string(), "c".to_string()][..])
        );
        assert!(report.warnings.iter().any(|w| w.contains("1 entries ignored (max 3)")), "warnings: {:?}", report.warnings);
        // 全重複：無條目被截斷，不得出現 cap 警告
        let (report2, base2) = load_isolated(r#"{"fallbackModel": ["x", "x", "x", "x"]}"#);
        assert_eq!(
            report2.settings.fallback_model.as_deref(),
            Some(&["x".to_string()][..])
        );
        assert!(report2.warnings.iter().all(|w| !w.contains("entries ignored")));
        let _ = std::fs::remove_dir_all(&base);
        let _ = std::fs::remove_dir_all(&base2);
    }

    #[test]
    fn fallback_model_all_invalid_is_unset() {
        let (report, base) = load_isolated(r#"{"fallbackModel": [1, "", false]}"#);
        assert!(report.settings.fallback_model.is_none());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn fallback_model_empty_array_is_unset() {
        let (report, base) = load_isolated(r#"{"fallbackModel": []}"#);
        assert!(report.settings.fallback_model.is_none());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn fallback_model_default_expands_to_model_name() {
        let (report, base) = load_isolated(r#"{"model": {"name": "primary-x", "endpoint": "http://localhost:1", "api_key": "test-key"}, "fallbackModel": ["default", "other"]}"#);
        assert_eq!(
            report.settings.fallback_model.as_deref(),
            Some(&["primary-x".to_string(), "other".to_string()][..])
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn fallback_model_managed_wins_wholesale() {
        let (report, base) = load_isolated_with_managed(
            r#"{"fallbackModel": ["file-a", "file-b"]}"#,
            r#"{"fallbackModel": ["managed-a"]}"#,
        );
        assert_eq!(
            report.settings.fallback_model.as_deref(),
            Some(&["managed-a".to_string()][..])
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn fallback_model_file_applies_when_managed_lacks_key() {
        let (report, base) = load_isolated_with_managed(
            r#"{"fallbackModel": ["file-a"]}"#,
            r#"{"model": {"name": "managed-model"}}"#,
        );
        assert_eq!(
            report.settings.fallback_model.as_deref(),
            Some(&["file-a".to_string()][..])
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn fallback_model_managed_invalid_falls_back_to_file() {
        // managed 鍵存在但非陣列＝視為未設（FR-174-01 非陣列視為未設），file 層生效
        let (report, base) = load_isolated_with_managed(
            r#"{"fallbackModel": ["file-a"]}"#,
            r#"{"fallbackModel": 42}"#,
        );
        assert_eq!(
            report.settings.fallback_model.as_deref(),
            Some(&["file-a".to_string()][..])
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn fallback_model_managed_empty_chain_falls_back_to_file() {
        // managed 全無效（＝未設）時 file 層生效
        let (report, base) = load_isolated_with_managed(
            r#"{"fallbackModel": ["file-a"]}"#,
            r#"{"fallbackModel": [1, ""]}"#,
        );
        assert_eq!(
            report.settings.fallback_model.as_deref(),
            Some(&["file-a".to_string()][..])
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn parse_fallback_model_flag_trims_dedups_caps_and_expands() {
        let (chain, warnings) = parse_fallback_model_flag(" a , b ,,c ", "prim", &ModelPolicy::default());
        assert_eq!(
            chain.as_deref(),
            Some(&["a".to_string(), "b".to_string(), "c".to_string()][..])
        );
        assert!(warnings.iter().any(|w| w.contains("empty string")));

        let (chain2, w2) = parse_fallback_model_flag("default", "prim", &ModelPolicy::default());
        assert_eq!(chain2.as_deref(), Some(&["prim".to_string()][..]));
        assert!(w2.is_empty());

        let (chain3, _) = parse_fallback_model_flag(" , ", "prim", &ModelPolicy::default());
        assert!(chain3.is_none());

        let (chain4, w4) = parse_fallback_model_flag("a,a,b,c,d", "prim", &ModelPolicy::default());
        assert_eq!(
            chain4.as_deref(),
            Some(&["a".to_string(), "b".to_string(), "c".to_string()][..])
        );
        assert!(w4.iter().any(|w| w.contains("1 entries ignored (max 3)")));
    }
}
