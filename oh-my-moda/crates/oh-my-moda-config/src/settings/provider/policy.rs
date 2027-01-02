//! REQ-323 FR-323-24/26/27：模型允許性與 fallback 鏈過濾（自訂供應商感知）。
//!
//! `model_allowed` 擴展既有 `model_policy.is_allowed`：將 `provider/model`
//! 送往自訂供應商時改用 `is_allowed_custom`；`filter_fallbacks` 以 `model_allowed`
//! 過濾 fallback 鏈。

use super::Settings;
use crate::credentials::DEFAULT_PROVIDER;
use crate::model_policy::resolve_alias_str;
use crate::settings::provider::{ProviderRef, resolve_provider};

impl Settings {
    /// 模型是否可被選用／執行。先展開別名，再以 `resolve_provider` 判斷所屬供應商。
    /// 解析錯誤或屬於 `moda` 時，維持 `self.model_policy.is_allowed(model)`（傳原本的 `model`）；
    /// 屬於自訂供應商時呼叫 `self.model_policy.is_allowed_custom(完整名稱, 供應商後的名稱)`。
    pub fn model_allowed(&self, model: &str) -> bool {
        let expanded = resolve_alias_str(model);
        // D-414：允許清單為空時只剩管理者提供的預設模型；deny 仍優先。
        if self.model_policy.available.as_ref().is_some_and(Vec::is_empty)
            && !self.model_policy.is_denied(&expanded)
            && self.admin_default_models.contains(&expanded)
        {
            return true;
        }
        match resolve_provider(self, &expanded) {
            Ok(ProviderRef { provider, model: name, .. }) if provider != DEFAULT_PROVIDER => {
                self.model_policy.is_allowed_custom(&expanded, &name)
            }
            _ => self.model_policy.is_allowed(model),
        }
    }

    /// 以 `model_allowed` 過濾 fallback 鏈，回傳（留下的項目, 被移除的數量）。
    pub fn filter_fallbacks(&self, chain: &[String]) -> (Vec<String>, usize) {
        let mut removed = 0usize;
        let kept = chain
            .iter()
            .filter(|m| {
                let ok = self.model_allowed(m);
                if !ok {
                    removed += 1;
                }
                ok
            })
            .cloned()
            .collect();
        (kept, removed)
    }
}

#[cfg(test)]
mod tests;
