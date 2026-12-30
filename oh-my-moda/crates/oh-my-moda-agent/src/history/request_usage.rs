//! 每次請求的模型與用量，寫成會話紀錄檔的一行（SA-034，REQ-034 FR-034-07）。
//!
//! `assistant` 行只有主對話的用量，也沒有模型名稱；子代理、自動壓縮與權限分類器的請求不在對話中。
//! 接回會話時，`-p` 的 `total_cost_usd` 以這些行計算先前的花費。
//! 這種行不是對話內容，不會送給模型。

use super::HistoryRecorder;
use oh_my_moda_config::price_table::ModelUsage;
use oh_my_moda_model::traits::Usage;
use serde_json::{json, Value};
use std::collections::BTreeMap;

const LINE_TYPE: &str = "request_usage";

/// 一段會話中各模型的用量。
pub type SessionUsage = BTreeMap<String, ModelUsage>;

impl HistoryRecorder {
    pub(crate) fn record_request_usage(&self, model: &str, usage: &Usage) {
        self.append_line(&super::timestamp::stamp(&json!({"type": LINE_TYPE, "model": model, "usage": usage}).to_string()));
    }
}

/// 不是這種行，或內容無法解析時回傳 `None`。
pub(super) fn parse(line: &Value) -> Option<(String, Usage)> {
    if line["type"] != LINE_TYPE {
        return None;
    }
    let usage = serde_json::from_value(line["usage"].clone()).ok()?;
    Some((line["model"].as_str()?.to_string(), usage))
}

#[cfg(test)]
mod tests;
