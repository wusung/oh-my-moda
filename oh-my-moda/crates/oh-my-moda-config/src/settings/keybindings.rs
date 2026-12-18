//! Keybindings 資料模型、解析與驗證，對應 `~/.claude/keybindings.json` (REQ-078).
//!
//! 檔案格式：`{ "$schema"?, "$docs"?, bindings: [{ context, bindings: { key: action } }] }`
//! 其中 `action` 為 `namespace:action`（如 `chat:externalEditor`）、
//! `command:<name>`（動態綁定 slash 指令），或 `null`（解除綁定）。
//!
//! 驗證（FR-078-05／06）：保留鍵不可綁定；未知 context 略過整個區塊；
//! 未知／格式錯誤的 action 略過該 binding；修飾鍵拼錯（如 `ctl+k`）忽略該 binding
//! 並警告；`ctrl+ k` 被解析為 chord 並警告；重複綁定略過並警告。
//! 無效 binding 不會使整個檔案失效（NFR-078-02）。
//!
//! 解析後建立 O(1) 雜湊索引 `(context, key) -> action` (NFR-078-01).

use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

/// ommd 認識的全部 context (REQ-078 文件)。未知 context 會導致整個區塊被略過。
pub const KNOWN_CONTEXTS: &[&str] = &[
    "Global", "Chat", "Autocomplete", "Settings", "Confirmation", "Tabs",
    "Help", "Transcript", "HistorySearch", "Task", "ThemePicker", "Attachments",
    "Footer", "MessageSelector", "DiffDialog", "DiffPanel", "ModelPicker",
    "EffortSlider", "Select", "Plugin", "AbovePrompt", "AbovePromptInput",
    "AbovePromptSelect", "Pane", "PaneField", "Agents", "Scroll",
];

/// 保留鍵，不得被綁定 (REQ-078 FR-078-05)。皆為小寫正規化後形式。
pub const RESERVED_KEYS: &[&str] = &[
    "ctrl+c", "ctrl+d", "ctrl+m", "ctrl+[", "ctrl+i", "ctrl+h", "caps_lock",
];

/// 合法修飾鍵拼法（不區分大小寫）→ 正規化後名稱。
const MODIFIERS: &[(&str, &str)] = &[
    ("ctrl", "ctrl"), ("control", "ctrl"),
    ("shift", "shift"),
    ("alt", "alt"), ("opt", "alt"), ("option", "alt"), ("meta", "cmd"),
    ("cmd", "cmd"), ("command", "cmd"), ("super", "cmd"), ("win", "cmd"),
];

// ---------------------------------------------------------------------------
// 檔案格式（可反序列化）
// ---------------------------------------------------------------------------

/// `~/.claude/keybindings.json` 頂層結構 (REQ-078 FR-078-01).
#[derive(Debug, Clone, Deserialize, Default)]
pub struct KeybindingsFile {
    #[serde(default, rename = "$schema")]
    pub schema: Option<String>,
    #[serde(default, rename = "$docs")]
    pub docs: Option<String>,
    #[serde(default)]
    pub bindings: Vec<BindingBlock>,
}

/// 一個 context 區塊：`{ context, bindings }`.
#[derive(Debug, Clone, Deserialize)]
pub struct BindingBlock {
    pub context: String,
    #[serde(default)]
    pub bindings: HashMap<String, Option<String>>, // `null` => 解除綁定
}

// ---------------------------------------------------------------------------
// 解析後的動作模型
// ---------------------------------------------------------------------------

/// 已解析、可執行的動作。
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    /// `namespace:action` (如 `chat:externalEditor`).
    Namespaced { namespace: String, action: String },
    /// `command:<name>`，動態綁定 slash 指令 (REQ-078 FR-078-03).
    SlashCommand { name: String },
}

/// 一個已驗證、可放入 O(1) 索引的綁定。
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedBinding {
    pub context: String,
    pub key: String,
    pub action: Action,
}

// ---------------------------------------------------------------------------
// 驗證報告
// ---------------------------------------------------------------------------

/// 驗證單個 `KeybindingsFile` 的結果。
#[derive(Debug, Default, Clone)]
pub struct ValidationReport {
    /// O(1) 查詢索引：`(context, 正規化後 key) -> action` (NFR-078-01).
    pub index: HashMap<(String, String), Action>,
    /// 人類可讀的除錯警告（略過的 binding、保留鍵提示、修飾鍵拼錯、
    /// chord 解析註記、未知 context/action）。
    pub warnings: Vec<String>,
    /// 是否曾遇到錯誤；檔案仍可用，無效 binding 被略過 (FR-078-06).
    pub has_errors: bool,
}

impl ValidationReport {
    pub fn new() -> Self {
        Self::default()
    }
}

/// 邊解析邊累積警告、建構 O(1) 索引。
struct Validator {
    report: ValidationReport,
    seen: HashMap<(String, String), ()>,
}

impl Validator {
    fn new() -> Self {
        Self {
            report: ValidationReport::new(),
            seen: HashMap::new(),
        }
    }

    fn validate_block(&mut self, block: &BindingBlock) {
        // 未知 context => 略過整個區塊 (FR-078-05 / AC-078-05).
        if !KNOWN_CONTEXTS.contains(&block.context.as_str()) {
            self.report.warnings.push(format!(
                "unknown context '{}', skipping block",
                block.context
            ));
            self.report.has_errors = true;
            return;
        }

        for (key_raw, action_opt) in &block.bindings {
            // `null` => 解除該按鍵的綁定 (FR-078-04).
            let Some(action_str) = action_opt else {
                self.report.warnings.push(format!(
                    "context '{}': key '{}' unbound (null)",
                    block.context, key_raw
                ));
                continue;
            };

            let key_norm = match normalize_key(key_raw, &mut self.report, block) {
                Some(k) => k,
                None => continue, // 警告已記錄
            };

            // 保留鍵不得綁定 (FR-078-05).
            if RESERVED_KEYS.iter().any(|r| *r == key_norm) {
                self.report.warnings.push(format!(
                    "context '{}': reserved key '{}' cannot be bound",
                    block.context, key_norm
                ));
                self.report.has_errors = true;
                continue;
            }

            let action = match parse_action(action_str) {
                Ok(a) => a,
                Err(e) => {
                    self.report.warnings.push(format!(
                        "context '{}': key '{}': {e}",
                        block.context, key_raw
                    ));
                    self.report.has_errors = true;
                    continue;
                }
            };

            let map_key = (block.context.clone(), key_norm.clone());
            if self.seen.contains_key(&map_key) {
                self.report.warnings.push(format!(
                    "context '{}': duplicate binding for key '{}'",
                    block.context, key_norm
                ));
                self.report.has_errors = true;
                continue;
            }
            self.seen.insert(map_key.clone(), ());
            self.report.index.insert(map_key, action);
        }
    }

    fn finish(self) -> ValidationReport {
        self.report
    }
}

/// 驗證檔案並回傳 `(bindings, report)`.
pub fn validate(file: &KeybindingsFile) -> ValidationReport {
    let mut v = Validator::new();
    for block in &file.bindings {
        v.validate_block(block);
    }
    v.finish()
}

// ---------------------------------------------------------------------------
// 按鍵解析
// ---------------------------------------------------------------------------

/// 將原始按鍵字串正規化為小寫、修飾鍵前置的鍵序列（如 `ctrl+e`、`ctrl+k ctrl+x`）。
/// 當按鍵必須被跳過（修飾鍵拼錯、空鍵）時回傳 `None`，並已在 `report` 中寫警告。
fn normalize_key(raw: &str, report: &mut ValidationReport, block: &BindingBlock) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        report.warnings.push(format!(
            "context '{}': empty key, skipping binding",
            block.context
        ));
        report.has_errors = true;
        return None;
    }

    // `ctrl+ k`（`+` 與鍵之間有空白）屬 chord 語法 (AC-078-06)：去除空白後當單一鍵解析，並警告。
    if trimmed.contains("+ ") || trimmed.contains(" +") {
        let collapsed = trimmed.replace(' ', "");
        report.warnings.push(format!(
            "context '{}': key '{}' parsed as chord (whitespace around '+')",
            block.context, trimmed
        ));
        return normalize_single(&collapsed, report, block);
    }

    // 多段 chord：`ctrl+k ctrl+x`（以空白分隔）。
    if trimmed.contains(' ') {
        let mut parts = Vec::new();
        for seg in trimmed.split_whitespace() {
            let n = match normalize_single(seg, report, block) {
                Some(s) => s,
                None => return None,
            };
            parts.push(n);
        }
        return Some(parts.join(" "));
    }

    normalize_single(trimmed, report, block)
}

/// 正規化單一段（`modifier+...+key`）。
fn normalize_single(
    seg: &str,
    report: &mut ValidationReport,
    block: &BindingBlock,
) -> Option<String> {
    let tokens: Vec<&str> = seg.split('+').collect();
    let key = tokens.last().unwrap_or(&"").trim();
    let mods = &tokens[..tokens.len().saturating_sub(1)];

    let mut norm_mods = Vec::new();
    for m in mods {
        let mm = m.trim();
        if mm.is_empty() {
            continue;
        }
        let low = mm.to_lowercase();
        let mapped = MODIFIERS
            .iter()
            .find(|(k, _)| *k == low)
            .map(|(_, v)| *v);
        match mapped {
            Some(v) => norm_mods.push(v),
            None => {
                report.warnings.push(format!(
                    "context '{}': unknown modifier '{mm}' in key '{}', binding ignored",
                    block.context, seg
                ));
                report.has_errors = true;
                return None;
            }
        }
    }

    if key.is_empty() {
        report.warnings.push(format!(
            "context '{}': empty key in segment '{seg}', binding ignored",
            block.context
        ));
        report.has_errors = true;
        return None;
    }

    let mut out = String::new();
    for m in &norm_mods {
        out.push_str(m);
        out.push('+');
    }
    out.push_str(&key.to_lowercase());
    Some(out)
}

/// 將動作字串解析為 `Action`。
fn parse_action(raw: &str) -> Result<Action, String> {
    let trimmed = raw.trim();
    if let Some(name) = trimmed.strip_prefix("command:") {
        let name = name.trim();
        if name.is_empty() {
            return Err("empty command name".to_string());
        }
        return Ok(Action::SlashCommand { name: name.to_string() });
    }
    if let Some((ns, act)) = trimmed.split_once(':') {
        let ns = ns.trim();
        let act = act.trim();
        if ns.is_empty() || act.is_empty() {
            return Err(format!("invalid namespaced action '{trimmed}'"));
        }
        return Ok(Action::Namespaced {
            namespace: ns.to_string(),
            action: act.to_string(),
        });
    }
    Err(format!(
        "invalid action '{trimmed}': expected `namespace:action` or `command:<name>`"
    ))
}

// ---------------------------------------------------------------------------
// 載入入口
// ---------------------------------------------------------------------------

/// 讀取並驗證 `~/.claude/keybindings.json`。JSON 語義錯誤會回傳錯誤。
pub fn load_keybindings(path: &Path) -> Result<(KeybindingsFile, ValidationReport), String> {
    let content = fs::read_to_string(path).map_err(|e| format!("read keybindings file: {e}"))?;
    let file: KeybindingsFile =
        serde_json::from_str(&content).map_err(|e| format!("parse keybindings file: {e}"))?;
    let mut v = Validator::new();
    for block in &file.bindings {
        v.validate_block(block);
    }
    Ok((file, v.finish()))
}

/// 寬鬆載入：讀取失敗不會阻止程式啟動，退回預設並記錄警告 (NFR-078-02).
pub fn load_keybindings_lenient(path: &Path) -> (KeybindingsFile, ValidationReport) {
    match load_keybindings(path) {
        Ok(r) => r,
        Err(e) => {
            let mut report = ValidationReport::new();
            report.warnings.push(format!(
                "keybindings file '{path:?}' failed to load ({e}); using defaults"
            ));
            report.has_errors = true;
            (KeybindingsFile::default(), report)
        }
    }
}

/// 預設 keybindings 檔路徑 `~/.claude/keybindings.json`.
pub fn default_keybindings_path() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join(".claude").join("keybindings.json"))
}

/// 預設綁定（僅供參考；實際以使用者檔案為準）。
pub fn default_keybindings() -> KeybindingsFile {
    serde_json::from_str(DEFAULT_KEYBINDINGS_JSON).unwrap_or_default()
}

const DEFAULT_KEYBINDINGS_JSON: &str = r#"{
  "bindings": [
    { "context": "Global", "bindings": { "ctrl+e": "chat:externalEditor" } }
  ]
}"#;

#[cfg(test)]
mod tests;
