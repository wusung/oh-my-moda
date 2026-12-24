# D-109（部分）→ swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-24
**Task:** D-109（defect，Medium）第一步：模型已送出 `stop_reason` 後才中斷的回應視為完整（REQ-168 FR-168-28 最後一點、AC-168-40）。
**性質：試跑。** 成果不進系統：不寫合併單、不開 PR、不改 backlog／changelog、不 push、不通知 lead／platform。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-ommd`（分支 `D-109-swe-ommd`，已建好）。

## 需求
- 串流已收到帶 `stop_reason` 的 `message_delta` 後，才發生連線中斷、讀取逾時或伺服器錯誤：保留完整回應，回合正常結束，不重送、不顯示錯誤。
- `stop_reason` 是 `max_tokens` 時仍回報錯誤。
- 沒有收到 `stop_reason` 就中斷、以及不屬於中斷的錯誤（例如 `invalid_request_error`），行為不變。
- 不做：部分文字後重送（FR-168-27）、中斷後保留內容並繼續（FR-168-28 其餘部分）。

## 規則
- 所有指令用 Bash tool 實際執行；改檔用 Edit，新檔用 Write，路徑用下文的完整路徑。
- 看檔案內容用 `sed -n` 或 `grep -nF`。**不要用 Read tool 開 usage.md**（一次回傳整份，會用盡 context）。
- 程式碼照下文逐字抄，全形標點也照抄。本單的程式碼與 usage 指令都沒有反斜線，抄寫結果也不應該有。
- 不要先搜尋或閱讀原始碼，本單內容已核對過；看完本單就從步驟 1 動手。
- 不跑 cargo、不執行 ommd、不 git stash／fetch／push、不改檔名。只改下列 6 個檔案。

## 步驟 1：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/anthropic/sse_end.rs`
```
//! D-109：判斷串流讀取失敗是否屬於「中斷」（REQ-168 FR-168-28）。
//!
//! 模型已送出 `stop_reason` 之後才中斷時，回應已經完整，回合照常結束。

use super::sse_error::StreamApiError;
use crate::error::{TransportError, TransportKind};

/// 連線中斷、讀取逾時、串流中的伺服器錯誤回 `true`；其他錯誤（例如憑證、請求無效）回 `false`。
pub(super) fn is_interruption(err: &anyhow::Error) -> bool {
    if let Some(e) = err.downcast_ref::<StreamApiError>() {
        return e.http_status().is_some();
    }
    let kind = err.downcast_ref::<TransportError>().map(|e| e.kind);
    matches!(kind, Some(TransportKind::Connection | TransportKind::ReadTimeout))
}

#[cfg(test)]
mod tests;
```

## 步驟 2：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/anthropic/sse_end/tests.rs`
```
use super::*;

fn transport(kind: TransportKind) -> anyhow::Error {
    anyhow::Error::new(TransportError { kind, message: "x".to_string() })
}

fn api(error_type: &str) -> anyhow::Error {
    anyhow::Error::new(StreamApiError {
        error_type: error_type.to_string(),
        message: "x".to_string(),
        output_started: true,
    })
}

#[test]
fn lost_connections_timeouts_and_server_errors_are_interruptions() {
    assert!(is_interruption(&transport(TransportKind::Connection)));
    assert!(is_interruption(&transport(TransportKind::ReadTimeout)));
    assert!(is_interruption(&api("overloaded_error")));
    assert!(is_interruption(&api("api_error")));
}

#[test]
fn other_errors_are_not_interruptions() {
    assert!(!is_interruption(&transport(TransportKind::Certificate)));
    assert!(!is_interruption(&transport(TransportKind::Other)));
    assert!(!is_interruption(&api("invalid_request_error")));
    assert!(!is_interruption(&anyhow::anyhow!("x")));
}
```

## 步驟 3：用 Write 建立新檔 `/home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-ommd/oh-my-moda/crates/oh-my-moda-model/tests/d109_completed_response.rs`
```
//! D-109：收到 `stop_reason` 之後才中斷的回應視為完整（REQ-168 AC-168-40）。

#[allow(dead_code)]
mod d106_support;

use d106_support::*;
use oh_my_moda_model::traits::{Generation, Model};
use oh_my_moda_model::{AnthropicModel, ClientTimeouts, RetryPolicy};
use serde_json::{Value, json};
use std::time::Duration;

/// 送出 `script`，回傳結果與請求次數。
async fn run(script: Vec<Act>) -> (anyhow::Result<Generation>, usize) {
    let stub = stub(Path::Anthropic, script).await;
    let timeouts = ClientTimeouts { connect: Duration::from_secs(5), read: Duration::from_secs(5) };
    let model = AnthropicModel::with_timeouts(stub.url(), Some("test-key".into()), "m".into(), timeouts)
        .with_default_max_tokens(1000)
        .with_retry_policy(RetryPolicy::default())
        .with_retry_timer(FakeClock::fixed(0.0));
    let mut sink = |_: Value| {};
    let result = model.generate_with_events("hi", None, &mut sink).await;
    (result, stub.requests())
}

fn text_block() -> Vec<Value> {
    vec![
        json!({"type": "message_start", "message": {"usage": {"input_tokens": 7, "output_tokens": 1}}}),
        json!({"type": "content_block_start", "index": 0, "content_block": {"type": "text", "text": ""}}),
        json!({"type": "content_block_delta", "index": 0, "delta": {"type": "text_delta", "text": "full"}}),
        json!({"type": "content_block_stop", "index": 0}),
    ]
}

fn stop(reason: &str) -> Value {
    json!({"type": "message_delta", "delta": {"stop_reason": reason}, "usage": {"output_tokens": 9}})
}

fn error(kind: &str) -> Value {
    json!({"type": "error", "error": {"type": kind, "message": "boom"}})
}

fn assert_full(result: anyhow::Result<Generation>, requests: usize) {
    let generation = result.expect("回應已完整，應成功");
    assert_eq!(generation.text, "full");
    assert_eq!(generation.usage.expect("usage").output_tokens, 9);
    assert_eq!(requests, 1, "不得重送");
}

#[tokio::test]
async fn a_connection_lost_after_the_stop_reason_keeps_the_response() {
    let mut events = text_block();
    events.push(stop("end_turn"));
    let (result, requests) = run(vec![Act::SseThenDrop(events.clone())]).await;
    assert_full(result, requests);
    let (result, requests) = run(vec![Act::Sse(events)]).await;
    assert_full(result, requests);
}

#[tokio::test]
async fn a_server_error_after_the_stop_reason_keeps_the_response() {
    let mut events = text_block();
    events.extend([stop("end_turn"), error("overloaded_error")]);
    let (result, requests) = run(vec![Act::Sse(events)]).await;
    assert_full(result, requests);
}

#[tokio::test]
async fn a_finished_tool_call_is_returned_once() {
    let mut events = text_block();
    events.extend([
        json!({"type": "content_block_start", "index": 1,
               "content_block": {"type": "tool_use", "id": "toolu_1", "name": "read", "input": {}}}),
        json!({"type": "content_block_stop", "index": 1}),
        stop("tool_use"),
    ]);
    let (result, requests) = run(vec![Act::SseThenDrop(events)]).await;
    let generation = result.expect("回應已完整，應成功");
    assert_eq!(generation.tool_calls.len(), 1);
    assert_eq!(generation.tool_calls[0].name, "read");
    assert_eq!(requests, 1);
}

#[tokio::test]
async fn other_endings_still_fail() {
    let (result, requests) = run(vec![Act::SseThenDrop(text_block())]).await;
    assert!(result.is_err(), "沒有 stop_reason 仍是錯誤");
    assert_eq!(requests, 1);

    let mut events = text_block();
    events.extend([stop("end_turn"), error("invalid_request_error")]);
    let (result, _) = run(vec![Act::Sse(events)]).await;
    assert!(result.is_err(), "不是中斷的錯誤照常回報");

    let mut events = text_block();
    events.push(stop("max_tokens"));
    let (result, _) = run(vec![Act::SseThenDrop(events)]).await;
    assert!(result.unwrap_err().to_string().contains("output token maximum"));
}
```

## 步驟 4：`/home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/anthropic.rs`（1 處，用 Edit）

1. 舊：
```
mod sse;
```
新：
```
mod sse;
mod sse_end;
```

## 步驟 5：`/home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-ommd/oh-my-moda/crates/oh-my-moda-model/src/anthropic/sse.rs`（4 處，用 Edit）

1. 舊：
```
use super::AnthropicModel;
```
新：
```
use super::AnthropicModel;
use super::sse_end::is_interruption;
```

2. 舊：
```
    /// 串流結束：沒收到 `message_stop` 或
```
新：
```
    /// 串流結束：`stop_reason` 與 `message_stop` 都沒收到，或
```

3. 舊：
```
        if !self.saw_stop {
```
新：
```
        if !self.saw_stop && self.stop_reason.is_none() {
```

4. 舊：
```
        let output = acc.output();
        read.and_then(
```
新：
```
        let output = acc.output();
        // D-109：已收到 `stop_reason` 才中斷，回應已完整，不算失敗。
        let read = match read {
            Err(e) if acc.stop_reason.is_some() && is_interruption(&e) => Ok(()),
            other => other,
        };
        read.and_then(
```

## 步驟 6：usage
用 Bash 依序執行下列 1 個指令（逐字照抄，不要自行搜尋其他 usage.md）：
```
perl -pi -e 's/^(- 串流沒有收到 .message_stop. 就中斷（截斷）→ 回報錯誤。)$/$1模型已送出結束原因（`stop_reason`）後才中斷時，回應已經完整，照常結束，不重送也不顯示錯誤（D-109）。/' /home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-ommd/docs/usage.md
```

再執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-ommd diff --stat docs/usage.md`，應為 1 行修改。沒有輸出就是沒有改到：核對路徑是 worktree 根目錄下的 `docs/usage.md`（不是 `oh-my-moda/docs/usage.md`）後重做，修好之前不要提交。

## 步驟 7：自查與提交
1. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-ommd status --short`（應為 3 個修改，另有新檔）。
2. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-ommd add oh-my-moda/crates docs/usage.md`
3. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-ommd commit -m 'D-109: 收到 stop_reason 後中斷的回應視為完整（試跑）'`
4. Bash，貼原始輸出：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-ommd status --short`（必須沒有輸出）與 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-ommd show --stat HEAD`（應為 6 個檔）。
5. **呼叫 Edit tool** 把本檔最後一行 `REPLY-PENDING` 換成 commit hash、第 4 項的原始輸出與「未跑測試」。
6. Bash，貼原始輸出：`tail -8 /home/ubuntu/Workspace/oh-my-moda/handoff/D-109-swe-ommd.md`。仍看到 `REPLY-PENDING` 就是第 5 項沒有執行，回去做。

## Reply
commit 9d5d03a6b（短 hash）；第 4 項原始輸出：`git status --short` 無輸出，`git show --stat HEAD` 顯示 6 個檔（docs/usage.md 2、anthropic.rs 1、sse.rs 10、sse_end.rs 18、sse_end/tests.rs 29、d109_completed_response.rs 98，共 155 insertions(+)，3 deletions(-)）。未跑測試。
