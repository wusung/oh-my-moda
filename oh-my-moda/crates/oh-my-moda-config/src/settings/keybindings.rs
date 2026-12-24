//! Keybindings 資料模型、解析與驗證，對應 `~/.claude/keybindings.json` (REQ-078).
//!
//! 檔案格式：`{ "$schema"?, "$docs"?, bindings: [{ context, bindings: { key: action } }] }`
//! 其中 `action` 為 `namespace:action`（如 `chat:externalEditor`）、
//! `command:<name>`（動態綁定 slash 指令），或 `null`（解除預設綁定）。
//!
//! 驗證（FR-078-05／06，與 Claude Code 相同）：未知 context 略過整個區塊；修飾鍵拼錯、
//! `+` 旁空白（讀成永不觸發的 chord）、保留鍵、未知／格式錯誤的 action、同 context 重複綁定
//! 皆只略過該 binding 並逐條警告；無效 binding 不會使整個檔案失效（NFR-078-02）。
//!
//! 子模組（一個功能一個檔）：
//! - `actions`：已知 context 與 action 目錄
//! - `defaults`：預設綁定與有效綁定合併（O(1) 索引）
//! - `file`：`/keybindings` 建檔與報告
//! - `keys`：按鍵字串正規化、保留鍵、終端機衝突
//! - `reload`：熱載入
//! - `resolver`：按鍵路徑解析（chord、逾時、文字欄位）

use serde::Deserialize;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt;
use std::path::{Path, PathBuf};

mod actions;
mod defaults;
mod file;
mod keys;
mod reload;
mod resolver;

pub use actions::{is_known_action, is_known_context, KNOWN_ACTIONS, KNOWN_CONTEXTS};
pub use defaults::{default_keybindings, EffectiveBindings, DEFAULT_BINDINGS};
pub use file::{ensure_keybindings_file, keybindings_command_output, keybindings_report, TEMPLATE};
pub use keys::{normalize_key, RESERVED_KEYS, TERMINAL_CONFLICTS};
pub use reload::{load_effective, KeybindingsWatcher};
pub use resolver::{KeyResolver, Resolution, CHORD_TIMEOUT};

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

/// 一個 context 區塊：`{ context, bindings }`。以 BTreeMap 保存，警告順序穩定。
#[derive(Debug, Clone, Deserialize)]
pub struct BindingBlock {
    pub context: String,
    #[serde(default)]
    pub bindings: BTreeMap<String, Option<String>>, // `null` => 解除綁定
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

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Action::Namespaced { namespace, action } => write!(f, "{namespace}:{action}"),
            Action::SlashCommand { name } => write!(f, "command:{name}"),
        }
    }
}

// ---------------------------------------------------------------------------
// 驗證報告
// ---------------------------------------------------------------------------

/// 驗證單個 `KeybindingsFile` 的結果。
#[derive(Debug, Default, Clone)]
pub struct ValidationReport {
    /// 使用者綁定：`(context, 正規化 key) -> action` (NFR-078-01).
    pub index: HashMap<(String, String), Action>,
    /// 使用者以 `null` 解除的 `(context, 正規化 key)` (FR-078-04).
    pub unbound: HashSet<(String, String)>,
    /// 逐條警告（略過的 binding、保留鍵、修飾鍵拼錯、chord 空白、未知 context/action、
    /// 重複綁定、終端機衝突提示、解除綁定註記）。
    pub warnings: Vec<String>,
    /// 是否曾遇到錯誤；檔案仍可用，無效 binding 被略過 (FR-078-06).
    pub has_errors: bool,
}

impl ValidationReport {
    pub fn new() -> Self {
        Self::default()
    }

    fn error(&mut self, msg: String) {
        self.warnings.push(msg);
        self.has_errors = true;
    }
}

/// 邊解析邊累積警告、建構索引。
#[derive(Default)]
struct Validator {
    report: ValidationReport,
    seen: HashSet<(String, String)>,
}

impl Validator {
    fn validate_block(&mut self, block: &BindingBlock) {
        // 未知 context => 略過整個區塊 (AC-078-05).
        if !is_known_context(&block.context) {
            self.report
                .error(format!("unknown context '{}', skipping block", block.context));
            return;
        }
        for (key_raw, action) in &block.bindings {
            self.validate_binding(&block.context, key_raw, action.as_deref());
        }
    }

    fn validate_binding(&mut self, ctx: &str, key_raw: &str, action: Option<&str>) {
        let key = match normalize_key(key_raw) {
            Ok(k) => k,
            Err(e) => return self.report.error(format!("context '{ctx}': {e}, binding ignored")),
        };
        // 保留鍵不得綁定，也不得解除 (FR-078-05).
        if let Some(r) = keys::reserved_in(&key) {
            return self.report.error(format!(
                "context '{ctx}': reserved key '{r}' cannot be bound (reserved shortcut), binding ignored"
            ));
        }
        let map_key = (ctx.to_string(), key.clone());
        if !self.seen.insert(map_key.clone()) {
            return self
                .report
                .error(format!("context '{ctx}': duplicate binding for key '{key}', binding ignored"));
        }
        if let Some(why) = keys::terminal_conflict(&key) {
            self.report
                .warnings
                .push(format!("context '{ctx}': key '{key}' may conflict with {why}"));
        }
        // `null` => 解除該按鍵的預設綁定 (FR-078-04).
        let Some(action_str) = action else {
            self.report
                .warnings
                .push(format!("context '{ctx}': key '{key}' unbound (null)"));
            self.report.unbound.insert(map_key);
            return;
        };
        let action = match parse_action(action_str) {
            Ok(a) => a,
            Err(e) => return self.report.error(format!("context '{ctx}': key '{key}': {e}")),
        };
        if !is_known_action(&action) {
            return self.report.error(format!(
                "context '{ctx}': key '{key}': unknown action '{action}', binding skipped (default kept)"
            ));
        }
        self.report.index.insert(map_key, action);
    }
}

/// 驗證檔案並回傳報告。
pub fn validate(file: &KeybindingsFile) -> ValidationReport {
    let mut v = Validator::default();
    for block in &file.bindings {
        v.validate_block(block);
    }
    v.report
}

/// 將動作字串解析為 `Action`。
pub(crate) fn parse_action(raw: &str) -> Result<Action, String> {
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

/// 讀取並驗證 keybindings 檔。讀取或 JSON 錯誤回傳 `Err`。
pub fn load_keybindings(path: &Path) -> Result<(KeybindingsFile, ValidationReport), String> {
    let content = crate::link_registry::read_to_string(path).map_err(|e| format!("read keybindings file: {e}"))?;
    let file: KeybindingsFile =
        serde_json::from_str(&content).map_err(|e| format!("invalid JSON in keybindings file: {e}"))?;
    let report = validate(&file);
    Ok((file, report))
}

/// 寬鬆載入：讀取失敗不會阻止程式啟動，退回預設並記錄警告 (NFR-078-02).
pub fn load_keybindings_lenient(path: &Path) -> (KeybindingsFile, ValidationReport) {
    match load_keybindings(path) {
        Ok(r) => r,
        Err(e) => {
            let mut report = ValidationReport::new();
            report.error(format!(
                "keybindings file '{}' failed to load ({e}); using defaults",
                path.display()
            ));
            (KeybindingsFile::default(), report)
        }
    }
}

/// 預設 keybindings 檔路徑 `~/.claude/keybindings.json`.
pub fn default_keybindings_path() -> Option<PathBuf> {
    dirs::home_dir().map(|h| h.join(".claude").join("keybindings.json"))
}

#[cfg(test)]
mod tests;
