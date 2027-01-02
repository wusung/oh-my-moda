//! managed 設定的啟動檢查與快照（D-414，REQ-164 FR-164-10、REQ-165）。
//!
//! 檔案讀不出 JSON 物件時中止啟動；鍵的型別錯誤不中止，改寫成最嚴格的值。改寫後的物件存成快照，
//! 讀取端一律讀快照，執行中改檔要重啟才生效。錯誤與警告只含路徑、鍵名、行列，不含檔案內容。

use serde_json::{Map, Value};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// 有鍵被改寫時的警告開頭（與 Claude Code 相同）。
pub const INVALID_ENTRIES: &str = "Managed settings contain invalid entries (remaining valid policies are still enforced)";

/// 鍵的型別錯誤時怎麼處理；`null` 一律見各分支。
#[derive(Debug, Clone, Copy)]
enum Rule {
    /// 布林的限制類鍵：非布林視為 `true`，`null` 視為未設。
    Lock,
    /// 非字串視為 `"disable"`，`null` 視為未設。
    Disable,
    /// 非布林忽略該鍵。
    Ignore,
    /// `availableModels`：型別錯誤、`null` 都改成 `[]`（只剩預設模型）。
    DefaultOnly,
    /// `deniedModels`：字串視為單一項目；`null` 視為未設；其他型別中止啟動。
    Denied,
}

/// 點號表示巢狀鍵。依字母序，新增鍵加一行。
const KEYS: &[(&str, Rule)] = &[
    ("allowManagedHooksOnly", Rule::Lock),
    ("allowManagedMcpServersOnly", Rule::Lock),
    ("allowManagedPermissionRulesOnly", Rule::Lock),
    ("availableModels", Rule::DefaultOnly),
    ("deniedModels", Rule::Denied),
    ("disableAllHooks", Rule::Ignore),
    ("disableSkillShellExecution", Rule::Lock),
    ("enforceAvailableModels", Rule::Lock),
    ("permissions.blockReadsOutsideWorkingDirectories", Rule::Lock),
    ("permissions.blockWritesOutsideWorkingDirectories", Rule::Lock),
    ("permissions.disableBypassPermissionsMode", Rule::Disable),
];

/// 中止啟動的原因。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Abort {
    pub path: PathBuf,
    /// 鍵名、行列或讀取失敗的種類。
    pub reason: String,
}

impl fmt::Display for Abort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ommd: 未啟動：managed 設定 {}：{}", self.path.display(), self.reason)
    }
}

impl std::error::Error for Abort {}

/// 檢查並改寫後的 managed 設定。
#[derive(Debug, Clone, PartialEq)]
pub struct Snapshot {
    pub path: PathBuf,
    pub settings: Map<String, Value>,
    pub warnings: Vec<String>,
}

/// 已安裝的快照：來源檔的絕對路徑與改寫後的 JSON。
static SNAPSHOT: OnceLock<Option<(PathBuf, String, Snapshot)>> = OnceLock::new();

/// 讀一次實際採用的 managed 檔並存成快照；沒有 managed 檔時沒有快照。只有 CLI 呼叫。
pub fn install() -> Result<Option<&'static Snapshot>, Abort> {
    let loaded = match crate::managed_path::managed_settings_path() {
        Some(path) => load(&path)?,
        None => None,
    };
    let entry = loaded.map(|snapshot| {
        let json = Value::Object(snapshot.settings.clone()).to_string();
        (absolute(&snapshot.path), json, snapshot)
    });
    Ok(SNAPSHOT.get_or_init(|| entry).as_ref().map(|(_, _, snapshot)| snapshot))
}

/// `path` 是已安裝快照的來源檔時回改寫後的內容。[`crate::link_registry`] 的讀取一律先問這裡，
/// 所以各讀取端不必個別處理，執行中改檔或刪檔也不影響。
pub(crate) fn snapshot_text(path: &Path) -> Option<&'static str> {
    let (source, json, _) = SNAPSHOT.get()?.as_ref()?;
    (path == source || absolute(path) == *source).then_some(json.as_str())
}

fn absolute(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}

/// 檢查 `path`；不存在回 `Ok(None)`。
pub fn load(path: &Path) -> Result<Option<Snapshot>, Abort> {
    let abort = |reason: String| Abort { path: path.to_path_buf(), reason };
    let actual = crate::link_registry::locate(path);
    if crate::managed_path::is_absent(&actual) {
        return Ok(None);
    }
    // 先看種類：讀 FIFO 之類會卡住。
    let meta = std::fs::metadata(&actual).map_err(|e| abort(format!("無法讀取（{}）", e.kind())))?;
    if !meta.is_file() {
        return Err(abort("不是一般檔案".to_string()));
    }
    let text = crate::link_registry::read_to_string(path).map_err(|e| abort(format!("無法讀取（{}）", e.kind())))?;
    let mut settings = parse(path, &text).map_err(abort)?;
    let mut invalid = Vec::new();
    for (key, rule) in KEYS {
        if apply(&mut settings, key, *rule).map_err(|()| abort(format!("{key} 型別錯誤")))? {
            invalid.push(*key);
        }
    }
    let warnings = match invalid.is_empty() {
        true => Vec::new(),
        false => vec![format!("{INVALID_ENTRIES}：{}：{}", path.display(), invalid.join("、"))],
    };
    Ok(Some(Snapshot { path: path.to_path_buf(), settings, warnings }))
}

fn parse(path: &Path, text: &str) -> Result<Map<String, Value>, String> {
    let at = |line: usize, column: usize| format!("第 {line} 行第 {column} 欄無法解析");
    let value: Value = if matches!(path.extension().and_then(|s| s.to_str()), Some("yaml" | "yml")) {
        let yaml: serde_yaml::Value = serde_yaml::from_str(text)
            .map_err(|e| e.location().map_or_else(|| "無法解析".to_string(), |l| at(l.line(), l.column())))?;
        serde_json::to_value(yaml).map_err(|_| "無法解析".to_string())?
    } else {
        serde_json::from_str(text).map_err(|e| at(e.line(), e.column()))?
    };
    match value {
        Value::Object(map) => Ok(map),
        _ => Err("頂層必須是 JSON 物件".to_string()),
    }
}

/// 改寫一個鍵；回傳是否要警告。`Err` 表示必須中止啟動。
fn apply(settings: &mut Map<String, Value>, key: &str, rule: Rule) -> Result<bool, ()> {
    let (obj, name) = match key.split_once('.') {
        // 上層不是物件時維持原樣，由既有的權限解析從嚴處理。
        Some((parent, name)) => match settings.get_mut(parent).and_then(Value::as_object_mut) {
            Some(obj) => (obj, name),
            None => return Ok(false),
        },
        None => (settings, key),
    };
    let Some(value) = obj.get(name) else { return Ok(false) };
    let (new, warn) = match (rule, value) {
        (Rule::Lock | Rule::Ignore, Value::Bool(_)) | (Rule::Disable, Value::String(_)) => return Ok(false),
        (Rule::Lock | Rule::Disable | Rule::Denied, Value::Null) => (None, false),
        (Rule::Lock, _) => (Some(Value::Bool(true)), true),
        (Rule::Disable, _) => (Some(Value::from("disable")), true),
        (Rule::Ignore, value) => (None, !value.is_null()),
        (Rule::DefaultOnly | Rule::Denied, Value::Array(items)) => {
            let kept: Vec<Value> = items.iter().filter(|v| v.is_string()).cloned().collect();
            let dropped = kept.len() != items.len();
            (Some(Value::Array(kept)), dropped)
        }
        (Rule::DefaultOnly, value) => (Some(Value::Array(Vec::new())), !value.is_null()),
        (Rule::Denied, Value::String(one)) => (Some(Value::from(vec![one.clone()])), true),
        (Rule::Denied, _) => return Err(()),
    };
    match new {
        Some(new) => obj.insert(name.to_string(), new),
        None => obj.remove(name),
    };
    Ok(warn)
}

#[cfg(test)]
mod tests;
