**Task ID:** D-109
**來源：** 任務分支 `D-109-swe-20262541` 的 PR #913 lead 讀碼退回（head 29395ec187758a63d5baffc20347b01a63d64726），PR https://github.com/wusung/oh-my-moda/pull/913
**失敗項目**：AC-168-37、AC-168-38 未達成；AC-168-35、AC-168-36 沒有測試（合入 main 前擋下，PR 未合併）

**分類：** 實作缺陷

**在原 worktree、原分支修正：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-20262541`。已改好的部分（續寫上限、保留條件、原因文字）不要重寫。下文 `C` 代表該 worktree 的 `oh-my-moda/crates`。

## A. 程式要改（3 處）
1. **互動模式沒有顯示通知（AC-168-38）。** `C/oh-my-moda-agent/src/loop_.rs` 的 `run()` 寫成 `(Some(text), _) => return Ok(text)`，通知被丟掉。要在該段回應之後顯示通知，再結束回合。通知不得寫進對話歷史。
2. **有已完成的工具時也沒有通知（AC-168-37）。** `run()` 只在「沒有工具」時處理 `notice`。有工具時照常執行工具，互動模式另外顯示通知。
3. `C/oh-my-moda-agent/src/loop_/streaming.rs` 的 `Some(_notice)` 同樣把通知丟掉。用該函式既有的 callback 送出，做法與其他錯誤訊息一致。

`handle_preserved_text` 回傳的 tuple 第二欄沒有人使用，改完後簡化。

## B. 測試要補（現有的沒有驗到）
`C/oh-my-moda-agent/tests/it/d109_fr168_28_preserve.rs`：
1. `ac37_completed_tool_executed_once` 只斷言回錯誤，沒有檢查執行次數與下一個請求；兩個工具又都用 index 0。改為：兩個工具用不同 index；第一次斷線、第二次正常結束；斷言完成的工具執行 1 次、未完成的 0 次、第二個請求含完成工具的結果。
2. `ac38_interactive_one_request_then_notify` 只斷言 `is_ok()`。要斷言只有 1 個請求、文字在歷史中、有顯示通知。
3. `ac39` 補「下一次成功」：以成功結束、沒有通知，第二個請求含斷線前的文字與續寫訊息。目前的假端點每次都回同一段內容，要改成依序回不同內容。
4. `run_streaming` 遇到 401：只送 1 個請求並回傳錯誤。

CLI（`C/oh-my-moda-cli/tests/it/`，新檔並登記 `main.rs`）：
5. **AC-168-35：** 用 pty 測，部分文字後斷線、第二次成功；短文字與長文字（超過畫面高度）各一。畫面要有 `(connection lost; response restarted)` 或已移除舊文字，兩段文字不得看似連續。
6. **AC-168-36：** `-p` text 的 stdout 與只收到第二次回應時逐位元相同；stream-json 有、沒有 `--include-partial-messages` 各測一次。
7. **紅線：** 重送後，被放棄的文字不在下一個請求與 session 檔中。
8. **AC-168-39（`-p` 實際輸出）：** 持續中斷時結束碼非零；text 印出最後一段文字後接通知；json 的 `result` 含通知。

交接單 Reply 把 AC-168-35 對應到 `ac38…`、AC-168-36 對應到 `partial_text_then_overloaded_error…`，兩者都不是該驗收項目的測試，補測後一併更正。

## C. 完成條件
`cargo check --workspace --tests` 通過；`cargo test` 只跑 model、agent、cli 三個 crate 中相關的檔案並貼真實輸出；module_lint OK。commit 後在該 worktree 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-109` 重推同一張 PR。**以上項目不得留到後續 PR。** 不要刪除 PR 紀錄的「暫緩合併」行。

## 重驗：PR #913 CI FAIL（run 52200225812）（head 29395ec187758a63d5baffc20347b01a63d64726）
**來源：** 任務分支 `D-109-swe-20262541` 的 PR #913 CI FAIL（run 52200225812）（head 29395ec187758a63d5baffc20347b01a63d64726），PR https://github.com/wusung/oh-my-moda/pull/913
**失敗項目**：CI FAIL（run 52200225812）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 4 d214_live_reply::received_text_survives_interrupts_and_errors,d217_interrupted_history::text_from_a_dropped_connection_is_not_kept,d236_live_position::interrupts_keep_the_text_in_place,d244_tls_message_stop::closing_before_message_stop_is_still_an_error run=52200225812 base=52119641053

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-109` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 補充（2026-12-28 10:55）：D-110 已合入，本分支與 main 有 2 個檔衝突
**重推 PR 前要解衝突：** 先 commit 自己的修改，再於 worktree 執行 `git merge main`（不 rebase）。兩邊的行為都要保留：
1. `oh-my-moda/crates/oh-my-moda-agent/src/loop_/interrupted.rs`：採用 main 的寫法，並保留 D-109 的過濾條件：
   ```rust
   let session = self.event_model.is_some().then(|| self.session_id.clone()); // D-110：只有主對話會設 event_model
   let mut on_raw = |raw: Value| {
       observe(&raw);
       // 內部重送事件不得出現在 stream-json（D-109）。
       if include_partial && raw["type"].as_str() != Some("_internal_retrying") {
           sink(json!({"type": "stream_event", "event": raw}));
       }
   };
   let request = model.generate_with_events(formatted_prompt, Some(tools), &mut on_raw);
   crate::retry_event::main_request(session, request).await
   ```
2. `oh-my-moda/crates/oh-my-moda-model/src/retry.rs`：兩個 `use` 都保留；另一處為：
   ```rust
   let sent_at = Instant::now();
   let AttemptError { error, output, preserved } = match attempt.send().await {
   ```
   確認 `attempt.on_retry()` 仍在 `notice::send` 之前，`let waited = sent_at.elapsed();` 也還在。

合併後跑 `d106_default_retry`、`d110_api_retry_event`、`d109_fr168_28_preserve`，三組都要通過。stream-json 重試時現在會多一行 `system/api_retry`，AC-168-36 的測試要把它算進去。
