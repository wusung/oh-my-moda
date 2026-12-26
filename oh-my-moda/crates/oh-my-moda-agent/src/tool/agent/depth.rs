//! D-293：`Agent` 工具巢狀深度上限。
//!
//! 子代理以 `scope_child` 包住自己的執行單元，深度存放於 task-local。
//! Future 正常結束、回傳錯誤或被 drop（取消）時，task-local 範圍自動還原，
//! 因此不需手動遞減（RAII 語意）。子代理在同一個 task 內 inline await，
//! 不經 `tokio::spawn`，故巢狀呼叫可見同一個計數。

use std::future::Future;

/// 允許的最大巢狀子代理層數（主 agent 不計入）。
///
/// 實測（debug build、預設 2 MB 執行緒堆疊、stub 遞迴 `Agent`）：
/// - 上限 3：2 MB 通過；1.5 MB overflow（餘量不足）。
/// - 上限 2：2 MB、1.5 MB 通過；1 MB overflow（採用，留有餘量）。
/// - 上限 4：2 MB overflow。
pub const MAX_NESTED_DEPTH: usize = 2;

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

/// 是否已達上限（再呼叫 `Agent` 會超過 `MAX_NESTED_DEPTH`）。
pub fn at_limit() -> bool {
    current() >= MAX_NESTED_DEPTH
}

#[cfg(test)]
mod tests;
