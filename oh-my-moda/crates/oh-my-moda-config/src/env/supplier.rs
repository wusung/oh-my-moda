//! 供應商 `env` 列出的變數（FR-323-18）：與 [`super::SENSITIVE_ENV_VARS`] 同樣不得交給子程序。
//!
//! 每次載入設定都會登記，只增加不移除：重新載入後才新增的供應商立即生效；已刪除的供應商，
//! 它的金鑰仍在行程環境中，繼續視為金鑰。

use crate::settings::Settings;
use std::collections::BTreeSet;
use std::sync::{PoisonError, RwLock};

static NAMES: RwLock<BTreeSet<String>> = RwLock::new(BTreeSet::new());

/// 登記 `settings` 中可用的供應商列出的變數。停用的供應商不使用任何變數，不登記。
pub(crate) fn register(settings: &Settings) {
    let names: Vec<&String> = settings.providers.values().flat_map(|p| &p.env).collect();
    if !names.is_empty() {
        NAMES.write().unwrap_or_else(PoisonError::into_inner).extend(names.into_iter().cloned());
    }
}

pub(super) fn names() -> BTreeSet<String> {
    NAMES.read().unwrap_or_else(PoisonError::into_inner).clone()
}

/// `name` 是否為某個供應商的金鑰變數。Windows 的變數名稱不分大小寫，換個寫法仍會讀到同一個值。
pub fn is_supplier_key(name: &str) -> bool {
    NAMES.read().unwrap_or_else(PoisonError::into_inner).iter().any(|n| n.eq_ignore_ascii_case(name))
}

#[cfg(test)]
mod tests;
