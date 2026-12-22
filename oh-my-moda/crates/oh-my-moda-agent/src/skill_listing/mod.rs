//! 送給模型的技能清單（REQ-291 A 節）。
//!
//! 只含名稱與描述，不含 SKILL.md 其餘內文或檔案路徑（NFR-291-03）。[`format`] 把技能目錄
//! 轉成各列，[`budget`] 依總量上限決定哪些列保留描述；兩者都是純函式。

mod budget;
mod format;

use crate::agent::Agent;
use crate::tool::skill::{SkillTool, SKILL_TOOL_NAME};
use crate::tool::Tool;
use format::Row;
use oh_my_moda_config::settings::listing_budget_from_env;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// 上次產生的清單；技能與預算都沒變時重用同一字串（NFR-291-01）。
#[derive(Default)]
pub(crate) struct ListingCache(Mutex<Option<(Vec<Row>, usize, String)>>);

impl ListingCache {
    fn render(&self, rows: Vec<Row>, budget: usize) -> String {
        let mut cached = self.0.lock().unwrap();
        if let Some((_, _, text)) = cached.as_ref().filter(|(r, b, _)| *r == rows && *b == budget) {
            return text.clone();
        }
        let listing = budget::fit(&rows, budget);
        if let Some(full) = listing.over_budget {
            oh_my_moda_config::debug::log(
                "skills",
                format!("warning: Skill listing over budget: {} skills, {full} chars, budget {budget} chars", rows.len()),
            );
        }
        *cached = Some((rows, budget, listing.text.clone()));
        listing.text
    }
}

impl Agent {
    /// 本次請求的技能清單。`tools` 是該次請求實際使用的工具表：其中沒有 `Skill` 就沒有清單，
    /// 因此主 agent、subagent 與任何工具過濾都與 `tools` 欄位一致。
    pub(crate) async fn skill_listing(&self, tools: &HashMap<String, Arc<dyn Tool>>) -> Option<String> {
        let tool = tools.get(SKILL_TOOL_NAME)?.as_any().downcast_ref::<SkillTool>()?;
        let limits = &self.settings.skill_listing;
        let rows = format::rows(tool.catalog().entries(), limits.max_desc_chars());
        if rows.is_empty() {
            return None;
        }
        let budget = match listing_budget_from_env() {
            Some(budget) => budget,
            None => limits.budget_chars(self.model.context_window().await),
        };
        Some(tool.listing.render(rows, budget))
    }
}

#[cfg(test)]
mod tests;
