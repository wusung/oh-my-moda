**Task ID:** SA-365
**來源：** lead 逐行審查 PR #1033 的 `261c678dd`（2026-12-30）。前一位 swe 沒有等「可以開 PR」就開了 PR；PR 紀錄已寫「暫緩合併」，由 lead 解除。
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-365-swe-20262685（沿用同一分支與 PR，不另開）
**設計單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-1b-lead.md（第四節的規則 1～14 與測試表 1～18，以下稱「規則 N」「測試 N」）
**原派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-swe-20262685.md

`events.rs` 前幾輪退回的 8 點都已改對，單元測試 48 項通過（run 52681841739）。剩下兩個 commit：A 是小修，B 是還沒做的 `client.rs`。A 測過後直接接著做 B，不必停下。

以下路徑都在 `/home/ubuntu/Workspace/oh-my-moda-wt/SA-365-swe-20262685/oh-my-moda/crates/oh-my-moda-model/` 之下。

## A. 第 1 個 commit：`src/chat_completions/events.rs` 與 `events/tests.rs`

**產品**

1. `chunk.get("error")`：有些供應商每個片段都帶 `"error": null`，現在會被當成錯誤。改為 `chunk.get("error").filter(|e| !e.is_null())`。
2. `"delta": null` 且同時有 `message` 時，現在會取到 `null` 而漏掉內容。改為只有 `delta` 是物件才用它，否則用 `message`：`first.get("delta").filter(|d| d.is_object())`。

**測試**

3. 第 293、304、316、353、364、371 行仍是 `last(chunk(json!({"content": "hi"})), …)`。`last` 內部已經呼叫 `chunk`，包兩層會讓 `hi` 進不了 `delta`。改為 `last(json!({"content": "hi"}), …)`。t3、t4、t5 的成功對照另外檢查 `generation.text == "hi"`。
4. `b_first_delta_role_and_tool_then_continuation_one_tool`：`role` 要和 `tool_calls` 同層放在 `delta` 裡，不是放在工具裡。
5. `t6`：直接檢查 `run(…)` 回傳的 `Err`：訊息含 `boom`；`crate::error::fallback_status_of(&err)` 在 `server_error` 時是 `Some(500)`，在 `invalid_request_error` 時是 `None`。不要用 `from_event` 自己重組錯誤。
6. `t7` 與 `b_error_code_529_and_502_with_invalid_type` 重複，刪除 `t7`。
7. 新增三項：每個片段都帶 `"error": null` 時正常完成；`"delta": null` 加 `message` 時取得文字；前面的片段都帶 `"usage": null`、最後一個帶用量時，用量正確。

## B. 第 2 個 commit：`src/chat_completions/client.rs` 與整合測試

### 只改可見性的既有檔

`client.rs` 要重用下列函式。設計單原本只准改 `mod sse;`，現在放寬為**只改可見性，不改任何行為**：

| 檔 | 改動 |
|---|---|
| `src/anthropic.rs` | `mod json_body;`、`mod sse_end;` 改為 `pub(crate) mod` |
| `src/anthropic/json_body.rs` | `is_json_response` 改為 `pub(crate)` |
| `src/anthropic/sse_end.rs` | `is_interruption` 改為 `pub(crate)` |
| `src/anthropic/sse.rs` | `SseAccumulator::output` 改為 `pub(crate)` |

`src/chat_completions/mod.rs`：加 `pub mod client;`（依字母序）與 `pub use client::ChatCompletionsModel;`；`pub mod events;` 改為 `mod events;`。

### 結構

比照 `src/moda.rs` 的 `ModaModel`：

```rust
#[derive(Clone)]
pub struct ChatCompletionsModel {
    client: Client,                 // timeouts.build_client()，不要自己建（規則 6）
    config: ChatConfig,
    key_resolver: Option<KeyResolver>,
    timeouts: ClientTimeouts,
    retry: Retrier,
}
```

- `new(config, key_resolver)` → `with_timeouts(config, key_resolver, ClientTimeouts::from_env())`；另有 `with_retry_policy`、`with_retry_timer`。不寫 `Debug`。
- 金鑰只在 `generate_with_events` 開頭解析一次：沒有解析器或 `Ok(None)` → 不帶 `Authorization`；`Err` → 直接回錯，不送請求。
- **不得**呼叫 `crate::custom_headers::apply`、`resolve_max_tokens`、`model_limits::limits_for`（後者會多帶 `x-api-key`），不得讀任何金鑰環境變數。
- `generate` 呼叫 `generate_with_events(prompt, tools, &mut |_| {})`。請求內容用既有的 `build_request`。`stream` 比照 `ModaModel` 回「未實作」。

### 一次請求（`retry::Attempt`，比照 `src/anthropic/sse.rs` 的 `StreamAttempt`）

```rust
async fn send(&mut self) -> Result<Generation, AttemptError> {
    self.last_output = Output::None;
    let response = self.request().await.map_err(|e| self.with_provider(e))?;
    let mut chat = ChatStream::default();
    let mut acc = SseAccumulator::default();
    let read = if is_json_response(&response) {
        self.read_json(response, &mut chat, &mut acc).await
    } else {
        self.read_sse(response, &mut chat, &mut acc).await
    };
    // finish_reason 之後才中斷：回應已完整（規則 7）
    let read = match read {
        Err(e) if chat.is_complete() && is_interruption(&e) => Ok(()),
        other => other,
    };
    let read = read.and_then(|()| self.emit(chat.finish(), &mut acc));
    let output = acc.output();
    self.last_output = output;
    let partial = (output == Output::Started).then(|| acc.partial());
    read.and_then(|()| self.finish(acc, &chat)).map_err(|error| {
        let preserved = partial.filter(|_| is_interruption(&error));
        AttemptError { error: self.with_provider(error), output, preserved }
    })
}
```

這是結構示意，借用問題自行調整，但下列行為不可變：

- `emit(events, acc)`：每個事件以 `acc.feed_line(&format!("data: {event}"), sink)` 餵入。`feed_line` 已經會送 sink，不要自己再送一次。
- `read_sse`：讀法照 `AnthropicModel::read_sse`（`timeouts.idle("stream read from", …)`、以換行切行、最後沒有換行的一行也要處理）。每行去掉 `data:` 後，`[DONE]` 就結束並回 `Ok`；不是合法 JSON 的行略過；其餘交給 `chat.feed` 再 `emit`。
- `read_json`：`timeouts.read_json` 讀完後整份交給 `chat.feed` 再 `emit`。`{"error": …}` 會由 `feed` 轉成錯誤事件。讀完而 `chat.is_complete()` 為 `false` 且沒有錯誤時，以一般 `anyhow!` 回「回應沒有 finish_reason」，不重試。
- `finish`：規則 13 分兩種。請求有帶上限（依 `max_tokens_field` 的欄位）→ `acc.finish(上限)`，沿用既有訊息。請求沒帶上限而停止原因是 `length` → 回 `anyhow!("the response stopped at the provider's output token limit (finish_reason=length); set OMMD_MAX_TOKENS or the model's limit.output")`，不可出現 `0 output token maximum`。`ChatStream` 需要時加一個 `pub(crate) fn hit_length_limit(&self) -> bool`。兩種都不重試。
- `on_retry`：與 `StreamAttempt` 相同，`last_output` 是 `Output::PartialText` 時送 `_internal_retrying`。
- HTTP 非 2xx：`HttpStatusError::from_response`。
- `with_provider(error)`：用 `error.context(…)` 加上供應商 id，訊息本身要含原錯誤文字，寫法照 `models.rs`；**不可**改用 `anyhow!("{error}")`，那會丟失型別，重試就失效。401 另列 `key_source`。`models.rs` 已有相同的組字，抽成共用函式，兩邊使用。

### `Model` 其他方法

- `model_name()`：`{provider_id}/{model}`。`with_model()`、`endpoint()` 用預設的 `None`，不必寫。
- `with_fallback_next()`：比照 `ModaModel`。
- `context_window()`：`limit_context`；沒有時呼叫 `list_models` 再用 `crate::model_limits::parse_limits(&list, &config.model).context_window`，失敗回 `None`。結果用 `Arc<tokio::sync::OnceCell<Option<u32>>>` 存在 model 裡，只查一次。

### 整合測試（`tests/it/sa365_chat_completions.rs`，已登記）

做設計單的測試 5～10、12～15、18，已有的 `list_models` 測試保留。重點：

- 既有 stub 的 `Act` 可以指定標頭；SSE 回覆帶 `content-type: text/event-stream`。中斷：`content-length` 寫得比本文大再關閉，參考 `tests/it/d106_support/mod.rs` 的 `SseThenDrop`。
- 重試不可真的等待：用 `with_retry_policy` 或 `d106_support::FakeClock`。
- 測試 5：沒有 `finish_reason` 就中斷 → 錯誤；同樣的內容有 `finish_reason` 後才中斷 → 成功且只送 1 個請求。
- 測試 7：有上限與沒有上限各一，都只送 1 個請求；沒有上限時訊息不含 `0 output token`。
- 測試 8：503 後成功共 2 個請求；401 只有 1 個請求，訊息含供應商 id、`key_source`，不含金鑰。假金鑰用 `fake-key-7f3a9c`，不要用太短的值。
- 測試 9：`OMMD_MAX_TOKENS` 會影響結果，用 `crate::isolated::isolated!();`（寫法見 `tests/it/d060_max_tokens.rs` 第 135 行）。
- 測試 13：`custom_headers::install` 是行程全域，用 `isolated!()`；同一測試中 `ModaModel` 的請求**有**該標頭，作為對照。
- 測試 14：302 到另一個 stub，該 stub 收到 0 個請求；對照：同一設定直接打該 stub 會收到 1 個。
- 測試 15：`Ok(None)` → 沒有 `authorization` 標頭且回覆正常；解析器 `Err` → 0 個請求。
- JSON 本文回覆（`content-type: application/json`）：正常回覆取得文字；`{"error": …}` 回錯且含供應商說明。

檔案超過 800 行時，拆出 `tests/it/sa365_client.rs` 並在 `tests/it/main.rs` 依字母序登記。

### 筆記

`docs/notes/swe/SA-365.md`（worktree 根目錄之下，只能追加）加一段：這兩個 commit 做了什麼、測試 run 編號。段一還沒有呼叫端，`docs/usage.md` 不用改。

## Steps

1. Read 本單、設計單、worktree 的 `docs/notes/swe/SA-365.md`。`git -C <worktree> log --oneline -3` 確認 HEAD 是 `261c678dd`。
2. 做 A → `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py check oh-my-moda-model` 成功 → 在 worktree 根目錄跑 module_lint 為 OK → commit → `quick_test.py test oh-my-moda-model --lib chat_completions`。
3. 做 B → 同樣先 check、module_lint，再 commit → 依序跑 `quick_test.py test oh-my-moda-model --lib` 與 `quick_test.py test oh-my-moda-model`（不帶 `--lib` 只跑整合測試，所以兩個都要跑）。
4. 每個 commit 後跑 `git show --stat HEAD`。commit 訊息用單引號 heredoc，只寫 diff 裡真的有的改動，含 `SA-365`。
5. 在新交接單的 Reply 逐點回報：改在哪一行、run 編號、`test result` 原文。然後**停下等 lead 審查**。

**不要**執行 `task_pr.py open`，等 lead 在交接單寫「可以開 PR」。其他訊息要求重推時，以本單為準。不在本機跑 `cargo test`／`cargo build`。`module_lint` 若報 `tool_render.rs` 違規，表示執行目錄錯了，改在 worktree 根目錄跑。

**分類：** 實作缺陷

## 重驗：PR #1033 review agent FAIL（head 261c678dd20da264af43d9f916cce27865b91a9f）
**來源：** 任務分支 `SA-365-swe-20262685` 的 PR #1033 review agent FAIL（head 261c678dd20da264af43d9f916cce27865b91a9f），PR https://github.com/wusung/oh-my-moda/pull/1033
**失敗項目**：review agent FAIL（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> SA-365｜實作缺陷｜events.rs:190 `chunk.get("error")` 會把 `"error": null` 當錯誤:輸入每片段帶 `"error": null` → 輸出 error 事件並回傳，該片段的內容與工具片段被丟棄；應改為 `chunk.get("error").filter(|e| !e.is_null())`（SA-365-verify-fail.md A-1；oh-my-moda/crates/oh-my-moda-model/src/chat_completions/events.rs:190）。
> SA-365｜實作缺陷｜events.rs:223-224 `delta` 為 null 時仍取 delta 而忽略同層 `message`:輸入 `{"choices":[{"index":0,"delta":null,"message":{"content":"hi"}}]}` → 輸出漏掉 "hi" 文字；應僅在 delta 為物件時使用，否則回退 `message`（SA-365-verify-fail.md A-2；events.rs:223-224）。
> SA-365｜需求待釐清｜segment 一的 `client.rs`（ChatCompletionsModel、規則 6～14）與對應整合測試尚未納入此 PR；design §4 將 client.rs 列為 commit 4，merge-platform 的「暫緩合併」條尚未解除。

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-365` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 需求待釐清

**釐清完成：** 2026-12-30 PM —— dev 要做：PR #1033（head 261c678dd，段一全部）包含 events.rs、client.rs 與整合測試；client.rs 已在本分支開發（2bbb9acda），由 swe-20262694 繼續，不另派；48 項單元測試通過（run 52681841739）。dev 不做：無（段一全部納入本 PR）。暫緩合併未解除，仍寫在 handoff/SA-365-merge-platform.md 第 9 行，審查通過後由 lead 刪除；REQ：REQ-323 維持，無需修訂（需求無待釐清部分）。

### lead 更正（2026-12-30）：上面的「釐清完成」不適用，以本節為準

- PR #1033 的範圍是段一**全部**：`events.rs`、`client.rs` 與整合測試。`client.rs` 已在本分支開發（`2bbb9acda`），由 swe-20262694 繼續，**不另派**。
- 「暫緩合併」**沒有解除**，仍寫在 `/home/ubuntu/Workspace/oh-my-moda/handoff/SA-365-merge-platform.md` 第 9 行，審查通過後由 lead 刪除。
- 理由：使用者 2026-12-30 指示段一要讓第 2 批與 SA-366 能接著做，兩者都需要 `ChatCompletionsModel`。只合入 `events.rs` 沒有呼叫端，達不到目的。
- 需求沒有待釐清的部分，REQ-323 不需修訂。
