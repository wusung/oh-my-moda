use serde::Deserialize;
use std::collections::HashMap;

/// `pluginRedirects` 受管理設定（REQ-267，對齊 Claude Code 2.1.352）。
///
/// 組織可將使用者從某個外掛導向市集中經審核的副本：外掛 ID → 導向目標
/// （例如 `legacy-plugin@corp-marketplace`）。由受管理設定層頒布；使用者個人
/// 設定不得覆寫，且未列入清單的外掛不受影響（NFR-267-01）。
#[derive(Debug, Deserialize, Clone, Default)]
#[serde(transparent)]
pub struct PluginRedirectsSettings {
    /// 外掛 ID 到受管理市集副本的導向對應。
    pub redirects: HashMap<String, String>,
}

impl PluginRedirectsSettings {
    /// 回傳指定外掛的導向目標；未列入則回傳 `None`（該外掛不受管理導向影響）。
    pub fn redirect_for(&self, plugin: &str) -> Option<&String> {
        self.redirects.get(plugin)
    }
}

#[cfg(test)]
mod tests;
