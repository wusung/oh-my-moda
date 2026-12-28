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

## 重驗：PR #913 lead 讀碼與實測退回（head 73adad4b50782cc172a03301f862cb3b23aadf0a）
**失敗項目**：AC-168-39 續寫請求錯誤；AC-168-37、38 的通知在遠端控制遺失；module_lint FAIL；AC-168-35～37 測試不足（合入 main 前擋下，PR 未合併）

**分類：** 實作缺陷

**已通過，不要重寫：** 重送後 text 與 stream-json 都不含被放棄的文字；持續中斷共 4 個請求、結束碼 1、json 的 `result` 含通知；伺服器錯誤中斷時也會保留內容；互動模式會顯示通知。
**重現腳本：** `/home/ubuntu/Workspace/oh-my-moda/handoff/backup/D-109/lead-probe.py <ommd 執行檔> <空沙盒>`（本機假端點）。

### 程式要改
1. **續寫時，助理的文字被當成使用者說的話送出（嚴重）。** 實測第二個請求為：
   `[{"role":"user","content":["hi","DONEBLOCK","continue"]}]`，其中 `DONEBLOCK` 是斷線前模型的輸出。正確應為 `user: hi` → `assistant: DONEBLOCK` → `user: continue`。
   原因：`loop_.rs` 的 `handle_preserved_text` 以 `record_assistant_tool_calls` 把沒有工具的回應放進 `messages`，而 `loop_/generate.rs` 對這種訊息以 `plain_role` 判斷角色，沒有標記就是 `user`。放進 `messages` 的文字要先用 `history/assistant_text.rs` 的 `mark()` 標記；寫入歷史檔的文字維持不加標記。
2. **遠端控制看不到通知。** `loop_/streaming.rs` 送出 `\x00NOTICE:…`，但唯一的接收端 `cli/src/remote_control.rs` 的 `stream_reply` 會丟棄所有 `\0` 開頭的內容。改為送出一般文字（回應之後換行接通知），刪除 `\x00NOTICE:`。
3. **`-p` text 持續中斷時，最後一段文字只出現在 stderr，stdout 是空的。** lead 裁決：最後一段文字印到 stdout，通知沿用現有錯誤輸出印到 stderr，結束碼維持非零。json、stream-json 不變。
4. **module_lint：** `loop_.rs::run` 128 行（基準 115）、`loop_/streaming.rs::run_streaming` 189 行（基準 186）。把斷線保留的處理移到新的子模組（例：`loop_/preserved.rs`），`run()` 只留呼叫；基準不得調高。

### 測試要補（前一輪 B 節要求過，仍未做到）
5. `ac39_p_disconnect_then_success` 只檢查請求「包含」文字，所以沒抓到第 1 點。改為解析第二個請求的 JSON，逐則斷言角色與內容。
6. `ac37_completed_tool_executed_once`：兩個工具仍共用 index 0。改用不同 index，並以參數區分執行的是哪一個；斷言未完成的執行 0 次、第二個請求含完成工具的結果。
7. `ac36_print_stream_json_partial_messages` 只檢查結束碼與請求數。補：沒加旗標時 stdout 不含 `partial text`；加上時，第二個 `message_start` 之前沒有 `message_stop`。假端點也要送 `message_start`，目前沒有。text 測試改為比對整個 stdout，不要 `trim()`。
8. AC-168-35：補長文字（超過畫面高度）的 pty 測試；現有測試在找不到 `partial text` 時會直接略過順序檢查，改為明確分成「已移除」與「提示在兩段之間」兩種情況斷言。並斷言新回應只出現一次。
9. AC-168-38：補 pty 測試：完成一個文字區塊後斷線 → 文字與通知各出現一次、回到輸入列；再送出 `continue`，該請求的歷史中助理文字的角色為 `assistant`。
10. 紅線：重送後，被放棄的文字不在下一個請求與 session 檔中。
11. 遠端控制：斷線保留時，用戶端收到文字與通知。

### 完成條件
`cargo check --workspace --tests`、`cargo test --workspace --no-fail-fast` 通過（main 既有 4 項失敗除外）；在 worktree 執行 `python3 -I scripts/py/module_lint.py` 為 OK；第 5～11 點逐項在 Reply 列出測試名稱與輸出。commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-109` 重推同一張 PR。不要刪除 PR 紀錄的「暫緩合併」行。

## 重驗：PR #913 CI FAIL（run 52227194042）（head 73adad4b50782cc172a03301f862cb3b23aadf0a）
**來源：** 任務分支 `D-109-swe-20262541` 的 PR #913 CI FAIL（run 52227194042）（head 73adad4b50782cc172a03301f862cb3b23aadf0a），PR https://github.com/wusung/oh-my-moda/pull/913
**失敗項目**：CI FAIL（run 52227194042）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI FAIL 52227194042 job=lint

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-109` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #913 lead 讀碼與實測退回（head 6253dae53c917d0166d2729a437f562632230c3b）
**失敗項目**：`--include-partial-messages` 失效；`-p` 的 json／stream-json 輸出混入非 JSON 行；保留的回應與工具呼叫沒有 `assistant` 事件（合入 main 前擋下，PR 未合併）

**分類：** 實作缺陷

**已通過，不要再改：** 續寫請求的角色正確（user → assistant → user）；`-p` text 持續中斷時文字在 stdout、通知在 stderr、結束碼 1、共 4 個請求；遠端控制改送一般文字；module_lint OK；`loop_/preserved.rs` 的拆分。

**重現：** `python3 -I /home/ubuntu/Workspace/oh-my-moda/handoff/backup/D-109/lead-probe-events.py <ommd 執行檔> <空沙盒> /home/ubuntu/Workspace/oh-my-moda/handoff/backup/D-109/lead-probe.py`（本機假端點，約 20 秒，列出 stream-json 每行的事件種類）。以下三項在 main 的部署版都沒有，是 `6253dae53` 造成的。

### 程式要改（3 項）
1. **`loop_/interrupted.rs` 的 `on_raw` 改成只送 `message_start`，而且不看 `include_partial`（嚴重）。** 實測**正常回應**也壞了：
   - 加 `--include-partial-messages`：只剩 `message_start`，`content_block_delta`、`message_stop` 等全部消失，讀端收不到逐字輸出。
   - 沒加旗標：反而多出 `stream_event`，main 沒有這一行。

   還原成前一版的條件，並恢復 `let include_partial = self.include_partial_messages;`：
   ```rust
   if include_partial && raw["type"].as_str() != Some("_internal_retrying") {
       sink(json!({"type": "stream_event", "event": raw}));
   }
   ```
   加旗標時，被放棄的文字片段**可以**出現在 stdout。AC-168-36 只要求：沒加旗標時不含被放棄的文字；加旗標時第二個 `message_start` 之前沒有 `message_stop`。
2. **`loop_/preserved.rs` 用 `println!` 印最後一段文字。** json 與 stream-json 的 stdout 因此多一行 `DONEBLOCK`，不是合法 JSON；子代理也走這段，會直接印到主程式的 stdout。agent crate 不要印 stdout：改回傳帶有最後一段文字的錯誤型別（例：`InterruptedOutput { text, notice }`，`Display` 只顯示通知），由 CLI 的 `-p` text 輸出路徑取出文字印到 stdout。json、stream-json、子代理只用通知。
3. **`loop_.rs` 的 `emit_event = gen_result.is_ok()`。** 保留的內容不是「被放棄的文字」。實測工具斷線後，stream-json 有工具結果（`user`），卻沒有對應的 `assistant` tool_use。刪除 `emit_event` 參數，一律送出 `assistant` 事件（與前一版相同）。

### 測試要改
4. `ac36_print_stream_json_partial_messages` 把第 1 項的錯誤行為寫成預期，而且用的是 `start(true)`（文字區塊已完成），測到的是續寫，不是重送。改為 `start(false)`，逐行解析 JSON：
   - 沒加旗標：沒有任何 `stream_event`，不含 `partial text`，只有一則 `assistant`。
   - 加旗標：兩個 `message_start`，第二個之前沒有 `message_stop`，且有第二次回應的 `content_block_delta`。
5. 新增正常回應的測試：加旗標時有 `content_block_delta` 與 `message_stop`；沒加時沒有 `stream_event`。
6. `ac39_print_p_sustained_interrupt_nonzero_exit_with_notice`：不要把 stdout 與 stderr 合併比對。text 分別斷言（文字在 stdout、通知在 stderr）；json 的 stdout 整段可解析為一個 JSON，`result` 含通知；加測 stream-json 每行都是 JSON。
7. 新增 CLI 測試：一個完成、一個未完成的 tool_use 後斷線，stream-json 依序有 `assistant`（只含完成的 tool_use）與對應的 `user` 工具結果。

### 執行方式（取代全套測試要求，使用者 2026-12-28）
第 1～3 項都很小，一次改完再編譯。只跑 `d109_`、`sa012_output_format`、`d110_api_retry_event` 與 `python3 -I scripts/py/module_lint.py`，全套交給 CI。再跑上面的重現腳本，把輸出貼在 Reply：不得有 `NOT-JSON`，`normal_partial` 要有 `content_block_delta`。commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-109` 重推；不要刪除 PR 紀錄的「暫緩合併」行。

## 重驗：PR #913 CI FAIL（run 52279983337）（head 6253dae53c917d0166d2729a437f562632230c3b）
**來源：** 任務分支 `D-109-swe-20262541` 的 PR #913 CI FAIL（run 52279983337）（head 6253dae53c917d0166d2729a437f562632230c3b），PR https://github.com/wusung/oh-my-moda/pull/913
**失敗項目**：CI FAIL（run 52279983337）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 11 d109_fr168_28_preserve::ac34_partial_text_abandoned_not_in_retry,d109_fr168_28_preserve::ac35_interactive_restarted_then_restarted,d109_fr168_28_preserve::ac37_completed_tool_executed_once,d109_fr168_28_preserve::ac38_interactive_continue_assistant_role,d109_fr168_28_preserve::ac39_p_d

**建議修正點**：在原分支修正、本機先跑 cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 都通過後 commit（CI 仍為最終判定），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-109` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

## 重驗：PR #913 與 main 衝突（head 6253dae53c917d0166d2729a437f562632230c3b）
**來源：** 推進器（pr_pump.py scan）：分支 `D-109-swe-20262541` 的 PR #913 與 main 衝突（head 6253dae53c917d0166d2729a437f562632230c3b），GitHub 無法合併；沒有開著的 swe tab 負責此分支
**退回原因：** 衝突

**建議修正點**：在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-20262541 執行 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-20262541 merge main`（不要 rebase／force），解衝突（Edit 工具改檔；commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑）），`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-20262541 commit`，再在該 worktree 內 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-109` 重推（同一張 PR 更新，review 重審新 head）。腳本與 platform 不代解衝突；不要自行 gh。

**分類：** 實作缺陷

## lead：恢復派修（2026-12-29），以本節為準

**起點：** worktree `/home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-20262541`，head `1a2b32dd1`（比 PR #913 的 `6253dae53` 多 2 個本機 commit，尚未推送，不可丟棄）。opencode 已停止，不會再改這個 worktree。前置 D-111 已合入 main。

**依序做：**
1. `git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-109-swe-20262541 merge main`。lead 試合併有 3 個檔衝突：
   - `crates/oh-my-moda-agent/src/loop_.rs`、`crates/oh-my-moda-model/src/retry.rs`：D-111 的重試事件與本單的斷線保留都要留下。不可整檔選一邊。
   - `scripts/module-baseline.json`：先取 main 的版本，解完其他檔後以 worktree 內的 `module_lint.py --write-baseline` 下修；不可調高。
2. 對照本檔「程式要改（3 項）」與「測試要改」共 7 點，逐點核對 `6c0b5c839`、`1a2b32dd1` 是否真的改好。**opencode 沒有留下逐點回覆，不可假設已完成。** 沒做的補上。
3. 核對 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-109-swe-20262549.md` 的「lead 補充（19:30）」修法 1～3：四個假端點依 `content-length` 讀完本文、`shutdown()` 有 `.await`。不可放寬斷言。
4. `quick_test.py check` 通過後 commit。測試在 GitHub 跑，都要 QUICK PASS：`test oh-my-moda-agent d109_`、`test oh-my-moda-cli d109_`、`test oh-my-moda-cli d111_`（確認合併沒有弄壞 D-111）、`test oh-my-moda-cli sa012_output_format`、`test oh-my-moda-cli d110_api_retry_event`、`test oh-my-moda-model --lib retry`。
5. `task_pr.py open D-109` 重推。不要刪除 PR 紀錄的「暫緩合併」行，由 lead 跑重現腳本後刪除。
6. 在派工單 Reply 逐點寫：7 點與修法 1～3 各在哪個 commit、哪個測試驗證，附 run 連結。

**本機不跑 `cargo test`**；其他文件寫的本機測試與「opencode 接手、勿再派 swe」都已作廢。

## 重驗：PR #913 CI FAIL（run 52378719286）（head b3453cd17bf1b6f412c4c5ff74b9386294c68553）
**來源：** 任務分支 `D-109-swe-20262541` 的 PR #913 CI FAIL（run 52378719286）（head b3453cd17bf1b6f412c4c5ff74b9386294c68553），PR https://github.com/wusung/oh-my-moda/pull/913
**失敗項目**：CI FAIL（run 52378719286）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 3 d214_live_reply::received_text_survives_interrupts_and_errors,d217_interrupted_history::text_from_a_dropped_connection_is_not_kept,d244_tls_message_stop::closing_before_message_stop_is_still_an_error run=52378719286 base=52275598729

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open D-109` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷
