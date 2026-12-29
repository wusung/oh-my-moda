//! 本次會話內「不再詢問」產生的 allow 規則（REQ-316 FR-316-16、25；SA-355 c-2a）。
//!
//! 只存在記憶體，不寫檔。判定時每次都讀取目前的內容，所以下一個呼叫就生效；deny 與 ask 仍優先。

use oh_my_moda_config::settings::Settings;
use std::sync::{Arc, Mutex};

/// 與 [`crate::plan_mode::PlanModeState`] 相同的共用寫法：複製出去的值共用同一份內容。
#[derive(Clone, Default)]
pub struct SessionRules {
    inner: Arc<Mutex<Vec<String>>>,
}

impl SessionRules {
    /// 加入一條規則；已有相同的規則時不重複。
    pub fn add(&self, rule: &str) {
        let mut rules = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if !rules.iter().any(|r| r == rule) {
            rules.push(rule.to_string());
        }
    }

    /// 目前的會話規則併入 `settings` 的 allow 後的副本；沒有會話規則時為 `None`（直接用原設定）。
    pub fn applied_to(&self, settings: &Settings) -> Option<Settings> {
        let rules = self.inner.lock().unwrap_or_else(|e| e.into_inner()).clone();
        (!rules.is_empty()).then(|| with_allow(settings, &rules))
    }
}

/// `settings` 的副本，allow 後面加上 `rules`；原件與 deny、ask 不變。
pub fn with_allow(settings: &Settings, rules: &[String]) -> Settings {
    let mut copy = settings.clone();
    copy.permissions.allow.extend(rules.iter().cloned());
    copy
}

#[cfg(test)]
mod tests;
