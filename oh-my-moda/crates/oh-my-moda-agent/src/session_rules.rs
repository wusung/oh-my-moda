//! 本次會話內「不再詢問」產生的 allow 規則（REQ-316 FR-316-16、25；SA-355 c-2a）。
//!
//! 只存在記憶體，不寫檔。判定時每次都讀取目前的內容，所以下一個呼叫就生效；deny 與 ask 仍優先。

use crate::denials::Denials;
use crate::network_asks::NetworkAsks;
use crate::tool::mcp::Approver;
use oh_my_moda_config::local_rules::{self, SaveOutcome};
use oh_my_moda_config::settings::Settings;
use std::path::Path;
use std::sync::{Arc, Mutex};

/// 與 [`crate::plan_mode::PlanModeState`] 相同的共用寫法：複製出去的值共用同一份內容。
#[derive(Clone, Default)]
pub struct SessionRules {
    inner: Arc<Mutex<Vec<String>>>,
    /// 沙箱擋下、等待使用者決定的主機（SA-336）。
    pub asks: NetworkAsks,
    /// 被拒絕的工具呼叫（REQ-171）。預設不收集，由 CLI 的 PrintStats 設為 recording() 時啟用。
    pub denials: Denials,
    /// 父會話借給子代理的核准工具會話（D-440）。
    pub(crate) approver: Approver,
}

impl SessionRules {
    /// 加入一條規則；已有相同的規則時不重複。
    pub fn add(&self, rule: &str) {
        let mut rules = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if !rules.iter().any(|r| r == rule) {
            rules.push(rule.to_string());
        }
    }

    /// 目前的規則。
    pub(crate) fn rules(&self) -> Vec<String> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    /// 移除這些規則。
    pub(crate) fn remove(&self, rules: &[String]) {
        self.inner.lock().unwrap_or_else(|e| e.into_inner()).retain(|rule| !rules.contains(rule));
    }

    /// 目前的會話規則併入 `settings` 的 allow 後的副本；沒有會話規則時為 `None`（直接用原設定）。
    pub fn applied_to(&self, settings: &Settings) -> Option<Settings> {
        let rules = self.rules();
        (!rules.is_empty()).then(|| with_allow(settings, &rules))
    }
}

/// `settings` 的副本，allow 後面加上 `rules`；原件與 deny、ask 不變。
pub fn with_allow(settings: &Settings, rules: &[String]) -> Settings {
    let mut copy = settings.clone();
    copy.permissions.allow.extend(rules.iter().cloned());
    copy
}

/// 一次寫入 `cwd` 所屬專案的 `.claude/settings.local.json`（要嘛全部存入，要嘛都沒存）。
/// `Ok` 為已存檔，附帶忽略檔的警告；`Err` 為未存檔的說明。
pub(crate) fn save_in_project(cwd: &Path, rules: &[String]) -> Result<Option<String>, String> {
    let path = local_rules::settings_path(cwd);
    match local_rules::add_allows(&path, rules) {
        Ok(SaveOutcome::Added { created: true }) => {
            Ok(path.parent().and_then(Path::parent).and_then(|root| local_rules::after_create(root).err()))
        }
        Ok(_) => Ok(None),
        Err(e) => Err(format!("規則只在本次會話有效，未存檔（{}）：{e}", path.display())),
    }
}

#[cfg(test)]
mod tests;
