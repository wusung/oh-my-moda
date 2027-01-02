//! D-293／D-331：`Agent` 工具巢狀深度上限。
//!
//! 子代理以 `scope_child` 包住自己的執行單元，深度存放於 task-local。Future 正常結束、回傳錯誤或被 drop（取消）時，task-local 範圍自動還原，因此不需手動遞減（RAII 語意）。子代理在同一個 task 內 inline await，不經 `tokio::spawn`，故巢狀呼叫可見同一個計數。
//!
//! 堆疊：上限預設 3，可由使用者透過 `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH` 調高。
//! 到達上限時子代理的 `Agent` 工具被移除（`child_at_limit`），而非回工具錯誤；
//! ommd 沒有 fork 型子代理，因此不適用 fork 例外（見 D-331 筆記）。
//! 到達上限後的保險 `invoke` 拒絕訊息仍以 `depth::limit()` 顯示上限數字，「巢狀深度」字樣不變。

use std::future::Future;

/// 預設允許的最大巢狀子代理層數（主 agent 不計入）。
///
/// 可由 `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH` 覆寫；見 [`limit`]。
pub const DEFAULT_LIMIT: usize = 3;

tokio::task_local! {
    static NESTED_DEPTH: usize;
}

/// 目前的巢狀層數；不在任何子代理範圍內時為 0。
pub fn current() -> usize {
    NESTED_DEPTH.try_with(|d| *d).unwrap_or(0)
}

/// 進入下一層子代理的執行範圍；深度 +1。
pub async fn scope_child<F: Future>(fut: F) -> F::Output {
    let next = current() + 1;
    NESTED_DEPTH.scope(next, fut).await
}

/// 以指定深度進入子代理執行範圍（供背景工作在 spawn 前擷取並還原執行範圍）。
pub async fn scope_depth<F: Future>(depth: usize, fut: F) -> F::Output {
    NESTED_DEPTH.scope(depth, fut).await
}

/// 解析 `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH`。去空白後是 1 以上、只含數字的整數才採用；
/// 沒設、空字串、`0`、帶正負號、非數字都用預設 `DEFAULT_LIMIT`。
pub fn parse_limit(value: Option<&str>) -> usize {
    let Some(v) = value else {
        return DEFAULT_LIMIT;
    };
    let trimmed = v.trim();
    // `parse` 接受開頭的 `+`，條文只接受數字（FR-332-26）。
    if trimmed.is_empty() || !trimmed.bytes().all(|b| b.is_ascii_digit()) {
        return DEFAULT_LIMIT;
    }
    match trimmed.parse::<usize>() {
        Ok(n) if n >= 1 => n,
        _ => DEFAULT_LIMIT,
    }
}

/// 目前生效的巢狀上限：讀 `CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH`，無效則預設。
pub fn limit() -> usize {
    parse_limit(std::env::var("CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH").ok().as_deref())
}

/// 是否已達上限（再呼叫 `Agent` 會超過上限）。
pub fn at_limit() -> bool {
    current() >= limit()
}

/// 子代理是否已達上限（再進入下一層會超過上限）；成立時移除其 `Agent` 工具。
pub fn child_at_limit() -> bool {
    current() + 1 >= limit()
}

#[cfg(test)]
mod tests;
