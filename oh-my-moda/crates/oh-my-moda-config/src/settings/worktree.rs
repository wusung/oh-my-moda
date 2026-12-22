use serde::Deserialize;
use serde_json::{Map, Value};

const KEY: &str = "baseRef";
const LEGACY_KEY: &str = "base_ref";

/// Worktree configuration (REQ-189 FR-189-07).
#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct WorktreeSettings {
    /// `fresh`（預設，以預設分支為基礎）、`head`（以當前 HEAD 為基礎）或 git 修訂版本。
    #[serde(default = "default_base_ref", rename = "baseRef", alias = "base_ref")]
    pub base_ref: String,
}

impl Default for WorktreeSettings {
    fn default() -> Self {
        Self { base_ref: default_base_ref() }
    }
}

fn default_base_ref() -> String {
    "fresh".to_string()
}

/// 逐層正規化 `worktree` 區段（D-152），須在各層合併前執行：
/// 空白值視為未設（不覆蓋低層）；舊鍵名 `base_ref` 改為 `baseRef`，同層兩者皆有時以 `baseRef` 為準。
/// 不先統一鍵名的話，不同層混用新舊鍵名會合併出重複欄位而解析失敗。
pub(super) fn normalize_keys(mut obj: Map<String, Value>) -> Map<String, Value> {
    if let Some(Value::Object(section)) = obj.get_mut("worktree") {
        section.retain(|k, v| {
            !([KEY, LEGACY_KEY].contains(&k.as_str()) && v.as_str().is_some_and(|s| s.trim().is_empty()))
        });
        if let Some(legacy) = section.remove(LEGACY_KEY) {
            section.entry(KEY).or_insert(legacy);
        }
    }
    obj
}

#[cfg(test)]
mod tests;
