//! D-052：專案 `.mcp.json` 伺服器的核准設定（對齊 Claude Code）。
//!
//! 設定鍵：
//! - `enableAllProjectMcpServers`（bool）：核准本專案 `.mcp.json` 的所有伺服器。
//!   依層級優先序取第一個有設定的層（managed > custom > user）。
//! - `enabledMcpjsonServers`（字串陣列）：核准列出的伺服器；各層取聯集。
//! - `disabledMcpjsonServers`（字串陣列）：拒絕列出的伺服器；各層取聯集，優先於前兩者。
//!
//! D-137：專案內的檔案（`local`／`project` 層）只能拒絕、不能核准——clone 來的 repo 不得
//! 核准自己的伺服器。這兩層的前兩個鍵一律忽略，記在 [`McpjsonChoices::ignored`] 供提示。
//!
//! 設定檔不存在或無法解析時略過該層；欄位型別不符時略過該欄位（不阻擋啟動）。

use serde_json::Value;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const ENABLE_ALL: &str = "enableAllProjectMcpServers";
const ENABLED: &str = "enabledMcpjsonServers";
const DISABLED: &str = "disabledMcpjsonServers";

/// 合併各設定層後的 `.mcp.json` 核准設定。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct McpjsonChoices {
    pub enable_all: bool,
    pub enabled: BTreeSet<String>,
    pub disabled: BTreeSet<String>,
    /// 被忽略的專案層核准（`load` 才會填入）。
    pub ignored: Vec<IgnoredApproval>,
}

/// 專案內某個設定檔的核准（D-137：不採用）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IgnoredApproval {
    pub file: PathBuf,
    enable_all: bool,
    enabled: BTreeSet<String>,
}

impl IgnoredApproval {
    fn from_layer(layer: &str, file: &Path, value: &Value) -> Option<Self> {
        let enable_all = value.get(ENABLE_ALL).and_then(Value::as_bool) == Some(true);
        let enabled: BTreeSet<String> = string_list(value.get(ENABLED)).collect();
        (is_project_layer(layer) && (enable_all || !enabled.is_empty()))
            .then(|| Self { file: file.to_path_buf(), enable_all, enabled })
    }

    /// 此檔原本要核准 `name`。
    pub fn covers(&self, name: &str) -> bool {
        self.enable_all || self.enabled.contains(name)
    }
}

/// 檔案位於專案目錄內的設定層。
fn is_project_layer(layer: &str) -> bool {
    matches!(layer, "local" | "project")
}

/// 設定層對單一伺服器的裁決。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsVerdict {
    /// `disabledMcpjsonServers` 列出。
    Disabled,
    /// `enabledMcpjsonServers` 列出，或 `enableAllProjectMcpServers` 為 true。
    Enabled,
    /// 設定未表態。
    Unset,
}

impl McpjsonChoices {
    /// 由 (layer, 設定值) 清單計算（純函式）；清單順序＝優先序（高→低）。
    pub fn from_layers(layers: &[(String, Value)]) -> Self {
        let mut out = Self::default();
        let mut enable_all: Option<bool> = None;
        for (layer, value) in layers {
            out.disabled.extend(string_list(value.get(DISABLED)));
            if is_project_layer(layer) {
                continue;
            }
            if enable_all.is_none() {
                enable_all = value.get(ENABLE_ALL).and_then(Value::as_bool);
            }
            out.enabled.extend(string_list(value.get(ENABLED)));
        }
        out.enable_all = enable_all.unwrap_or(false);
        out
    }

    /// 讀取 managed 與 custom／project／user 設定層（managed 優先）。
    pub fn load() -> Self {
        let mut paths = Vec::new();
        if let Some(managed) = crate::settings::resolve_managed_settings() {
            paths.push(managed);
        }
        paths.extend(crate::settings::candidate_settings_paths());
        let mut ignored = Vec::new();
        let mut layers: Vec<(String, Value)> = Vec::new();
        for (layer, path) in paths {
            let Some(value) = read_value(&path) else { continue };
            ignored.extend(IgnoredApproval::from_layer(&layer, &path, &value));
            layers.push((layer, value));
        }
        Self { ignored, ..Self::from_layers(&layers) }
    }

    /// 併入使用者端紀錄（形狀與設定層相同的兩個清單）。
    pub fn add_user_record(&mut self, record: &Value) {
        self.enabled.extend(string_list(record.get(ENABLED)));
        self.disabled.extend(string_list(record.get(DISABLED)));
    }

    /// 設定層對 `name` 的裁決：拒絕清單優先。
    pub fn verdict(&self, name: &str) -> SettingsVerdict {
        if self.disabled.contains(name) {
            SettingsVerdict::Disabled
        } else if self.enable_all || self.enabled.contains(name) {
            SettingsVerdict::Enabled
        } else {
            SettingsVerdict::Unset
        }
    }
}

fn string_list(v: Option<&Value>) -> impl Iterator<Item = String> + '_ {
    v.and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|s| s.as_str().map(str::to_string))
}

/// 讀取 JSON／YAML 設定檔；不存在或無法解析時回 None。
fn read_value(path: &Path) -> Option<Value> {
    let content = crate::link_registry::read_to_string(path).ok()?;
    serde_yaml::from_str::<Value>(&content).ok()
}

#[cfg(test)]
mod tests;
