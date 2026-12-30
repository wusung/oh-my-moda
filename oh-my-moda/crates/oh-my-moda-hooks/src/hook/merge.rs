//! 多個 PreToolUse hook 的合併（D-196；REQ-004 FR-004-10）。輸入依設定順序。
use super::decision::{HookSource, HookVerdict, PreToolUseDecision};
use serde_json::Value;

#[derive(Debug, Default, PartialEq)]
pub(super) struct Merged {
    pub decision: PreToolUseDecision,
    pub updated_input: Option<Value>,
    pub source: HookSource,
    pub by_failure: bool,
    /// 任何一個 hook 的 `{"continue": false}` 都要求結束回合（SA-346 批次 1c）。
    pub end: bool,
    /// 理由取自第一個要求結束並給出 `stopReason` 的 hook（依設定順序）。
    pub stop_reason: Option<String>,
    /// 頂層 `systemMessage` 的內容；每個 hook 各顯示一則，依設定順序（SA-346 批次 1c）。
    pub system_messages: Vec<String>,
}

/// 決策取最嚴格的，同級取第一個。`updatedInput` 先取決策與結果同級的 hook，沒有才取其他 hook；
/// 同類有多個時取最後一個。任何 hook 的 `continue: false` 都要求結束回合。
pub(super) fn merge(mut verdicts: Vec<HookVerdict>) -> Merged {
    let Some(top) = verdicts.iter().map(|v| v.decision.rank()).max() else { return Merged::default() };
    // `end` 與 `stop_reason` 必須在 swap_remove 之前計算，否則勝出的那個 hook 永遠不列入（SA-346 批次 1c）。
    let end = verdicts.iter().any(|v| v.end);
    let stop_reason = verdicts.iter().filter(|v| v.end).find_map(|v| v.stop_reason.clone());
    let winner = verdicts.iter().position(|v| v.decision.rank() == top).unwrap_or_default();
    let rewrite = |same: bool| {
        verdicts.iter().rposition(|v| v.updated_input.is_some() && (v.decision.rank() == top) == same)
    };
    let rewrite = rewrite(true).or_else(|| rewrite(false));
    let updated_input = rewrite.and_then(|i| verdicts[i].updated_input.take());
    let HookVerdict { decision, source, by_failure, .. } = verdicts.swap_remove(winner);
    // 擋下時沒有東西可執行。
    let updated_input = updated_input.filter(|_| !matches!(decision, PreToolUseDecision::Deny(_)));
    // 每個 hook 的 systemMessage 各保留一則，依設定順序。
    let system_messages: Vec<String> = verdicts.iter().filter_map(|v| v.system_message.clone()).collect();
    Merged { decision, updated_input, source, by_failure, end, stop_reason, system_messages }
}

#[cfg(test)]
mod tests;
