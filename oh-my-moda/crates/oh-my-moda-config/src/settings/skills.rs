//! 技能設定：`skills` 區段（搜尋路徑）與 `skillOverrides`（REQ-291 FR-291-06）。
mod listing;

pub use listing::{listing_budget_from_env, SkillListingSettings};

use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

/// Skills configuration
#[derive(Debug, Deserialize, Clone, PartialEq)]
pub struct SkillsSettings {
    /// List of directories to search for skills. Empty means use built-in skills only.
    #[serde(default)]
    pub paths: Vec<String>,
    /// Whether to automatically load skills from the configured paths on startup.
    #[serde(default = "SkillsSettings::default_auto_load")]
    pub auto_load: bool,
}
impl SkillsSettings {
    fn default_auto_load() -> bool {
        true
    }
}

impl Default for SkillsSettings {
    fn default() -> Self {
        Self {
            paths: Vec::new(),
            auto_load: Self::default_auto_load(),
        }
    }
}

/// `skillOverrides.<技能名稱>` 的值；未列出的技能視為 [`SkillOverride::On`]。
#[derive(Debug, Deserialize, Clone, Copy, Default, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum SkillOverride {
    /// 清單列名稱與描述，模型可呼叫。
    #[default]
    On,
    /// 清單只列名稱，模型可呼叫。
    NameOnly,
    /// 不列入清單，只有使用者可呼叫。
    UserInvocableOnly,
    /// 停用。
    Off,
}

impl SkillOverride {
    /// 模型可否以 `Skill` 工具呼叫。
    pub fn model_invocable(self) -> bool {
        matches!(self, Self::On | Self::NameOnly)
    }
}

/// `skillOverrides`：技能名稱 → 覆寫值。
pub type SkillOverrides = BTreeMap<String, SkillOverride>;

/// 逐項解析 `skillOverrides`：壞值只丟該項並記入 `failures`，不影響其他項目。
pub(super) fn parse_overrides(value: Option<&Value>, failures: &mut Vec<String>) -> SkillOverrides {
    let Some(value) = value else { return SkillOverrides::new() };
    let Some(map) = value.as_object() else {
        failures.push("skillOverrides：必須是物件".to_string());
        return SkillOverrides::new();
    };
    let mut out = SkillOverrides::new();
    for (name, v) in map {
        match serde_json::from_value(v.clone()) {
            Ok(o) => {
                out.insert(name.clone(), o);
            }
            Err(_) => failures.push(format!(
                "skillOverrides.{name}：必須是 on、name-only、user-invocable-only 或 off"
            )),
        }
    }
    out
}

#[cfg(test)]
mod tests;
