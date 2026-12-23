//! Hooks 停用閘（REQ-004／REQ-091 FR-091-13）。
//!
//! - `disableAllHooks: true`（任一設定層）→ hooks 與 session 綁定的 hook 型功能
//!   （`/goal`）不可用。
//! - `allowManagedHooksOnly: true` 僅在 managed settings 生效；生效時 session 自訂
//!   hook（含 `/goal` 評估）不可用。
//!
//! 直接讀磁碟上的設定層（與 `Settings::load` 同一組候選路徑），不改動 `Settings`。

use std::path::Path;

/// 由各設定層解析出的 hooks 閘狀態。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HooksGate {
    pub disable_all_hooks: bool,
    pub allow_managed_hooks_only: bool,
}

impl HooksGate {
    /// 由 (layer, 設定值) 清單計算閘狀態（純函式）。
    pub fn from_layers(layers: &[(String, serde_json::Value)]) -> Self {
        let flag = |v: &serde_json::Value, key: &str| v.get(key).and_then(|b| b.as_bool()).unwrap_or(false);
        let mut gate = HooksGate::default();
        for (layer, value) in layers {
            gate.disable_all_hooks |= flag(value, "disableAllHooks");
            if layer == "managed" {
                gate.allow_managed_hooks_only |= flag(value, "allowManagedHooksOnly");
            }
        }
        gate
    }

    /// 讀取 managed 與使用者／專案設定層。
    pub fn load() -> Self {
        let mut paths = crate::settings::candidate_settings_paths();
        if let Some(managed) = crate::settings::resolve_managed_settings() {
            paths.push(managed);
        }
        let layers: Vec<(String, serde_json::Value)> = paths
            .into_iter()
            .filter_map(|(layer, path)| read_value(&path).map(|v| (layer, v)))
            .collect();
        Self::from_layers(&layers)
    }

    /// session 綁定的 hook 型功能（如 `/goal`）不可用時回傳原因。
    pub fn session_hooks_blocked(&self) -> Option<&'static str> {
        if self.disable_all_hooks {
            Some("disableAllHooks is set")
        } else if self.allow_managed_hooks_only {
            Some("managed settings set allowManagedHooksOnly")
        } else {
            None
        }
    }
}

/// 讀取 JSON／YAML 設定檔；不存在或無法解析時回 None。
fn read_value(path: &Path) -> Option<serde_json::Value> {
    let content = crate::link_registry::read_to_string(path).ok()?;
    serde_yaml::from_str::<serde_json::Value>(&content).ok()
}

#[cfg(test)]
mod tests;
