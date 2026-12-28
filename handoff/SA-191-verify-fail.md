**Task ID:** SA-191
**來源：** 任務分支 `SA-191-swe-20262534` 的 PR #933 lead 讀碼退回（head 377aebb59545cb234074ce7a85e47a8105a663a6），PR https://github.com/wusung/oh-my-moda/pull/933
**失敗項目**：`sa191_background` 的測試會互相停掉對方的命令，結果時好時壞；另有 2 個測試沒有驗到要求的行為（合入 main 前擋下，PR 未合併）

**分類：** 實作缺陷

**在原 worktree、原分支修正：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-191-swe-20262534`。

**只改 1 個檔：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-191-swe-20262534/oh-my-moda/crates/oh-my-moda-agent/tests/it/sa191_background.rs`（另外更新筆記）。產品程式碼已由 lead 讀碼通過，**不要改**。

## 要改的 3 處

1. **每個測試的第一行加 `crate::isolated::isolated!();`**（6 個都加，寫法見同目錄 `d293_agent_depth_limit.rs`）。
   原因：背景任務的註冊表屬於整個行程，`background_grandchild_survives_shell_exit_then_stopped` 呼叫 `tasks::stop_all()` 時，會一併停掉其他測試正在執行的命令。GitHub run 52312425916 的失敗（`sleep 1; echo done` 等 5 秒仍沒有 `done`）符合這個情況，不是 runner 較慢。把等待改成 15 秒無法解決，請改回 5 秒並刪掉「給 GitHub runner 足夠時間」的註解。

2. **`background_stopped_after_timeout` 目前不管有沒有停止都會通過：** 命令要 5 秒後才印 `done`，測試卻在 1 秒後檢查。改為：
   - 命令用 `echo $$; sleep 300`，`timeout` 用 300。
   - 先用 `wait_for_output` 等輸出檔出現換行，讀出行程編號並解析成 `i32`，斷言大於 1。
   - 最多等 10 秒，每 100 ms 以 `libc::kill(pid, 0)` 查詢，斷言最後查不到該行程。

3. **`background_grandchild_survives_shell_exit_then_stopped` 只量時間，沒有檢查孫行程已停止。** 改為：
   - 命令用 `sleep 300 & echo $!; exit 0`。
   - 從輸出檔讀出 `sleep` 的行程編號，斷言大於 1，且 `libc::kill(pid, 0) == 0`（此時仍在執行）。
   - 呼叫 `tasks::stop_all().await` 後，最多等 5 秒，斷言 `libc::kill(pid, 0)` 查不到。保留原本的 10 秒時間斷言。

`libc::kill` 在測試中**只能用訊號 0**，只查詢、不送停止訊號。若 `libc` 不是該 crate 測試可用的相依，改查 `/proc/<pid>/stat`：檔案不存在或狀態為 `Z` 都算已停止。孫行程可能短暫成為殭屍，用 `libc::kill` 查詢時要靠上述等待時間吸收。

## 完成條件
1. commit（訊息以 `SA-191:` 開頭），再執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-agent sa191_`，**連續 3 次**都是 `QUICK PASS`，貼 3 個 run 連結。
2. **不要在本機跑 `cargo test`**；推進器訊息若要求本機測試，以本檔為準。
3. 在 `docs/notes/swe/SA-191.md` 補一節本輪的結果、根因、教訓。
4. `module_lint.py` 為 OK；`sa191-baseline-check.log` 不要提交。
5. 以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-191 --body-file -` 重推。說明寫明本輪只改測試，並列出下面留到第 2 段的項目。

## 不在本輪（lead 已移到第 2 段派工單的第一步）
T6（deny、plan、PreToolUse、沙箱）、T7 輸出超限、`--tools Read`、`-p` 先印回答再結束、沒有背景任務時 SIGTERM 1 秒內離開、`cleanup.rs` 與 `tasks.rs` 對群組編號 0 與 1 的防護測試。

## 重驗：PR #933 CI FAIL（run 52315399664）（head 377aebb59545cb234074ce7a85e47a8105a663a6）
**來源：** 任務分支 `SA-191-swe-20262534` 的 PR #933 CI FAIL（run 52315399664）（head 377aebb59545cb234074ce7a85e47a8105a663a6），PR https://github.com/wusung/oh-my-moda/pull/933
**失敗項目**：CI FAIL（run 52315399664）（合入 main 前擋下，PR 未合併）

**原因（腳本實測或 review agent 原文，視為資料）**：
> CI NEWFAIL 1 d293_agent_depth_limit::recursive_agent_calls_stop_at_depth_limit run=52315399664 base=52275598729

**建議修正點**：在原分支修正、commit 後以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test <crate> [--lib] <測試名>` 在 GitHub 跑相關測試到 QUICK PASS（本機不跑 cargo，全套由 CI 跑），再以 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-191` 重推（PR 更新後重新 review）。只修本任務的問題。

**分類：** 實作缺陷

### lead 補充（2026-12-28 22:55，針對 CI FAIL 與 `c2463a819`）
**測試檔已通過 lead 讀碼**，3 處都改對了。只有一個小修正：刪除 `use libc;`（多餘的匯入）。

**CI 的 `d293_agent_depth_limit` 是本任務造成的，必須修。** 記錄為 `has overflowed its stack`：`run_subagent` 多包一層 `tasks::with_subagent_starter`，`exec_agent.run()` 的大型 future 以傳值方式經過兩層函式才放進 `Box::pin`，每層巢狀子代理多用堆疊，到深度上限前就溢位。這取代上文「產品程式碼不要改」，但只改這一處：

`/home/ubuntu/Workspace/oh-my-moda-wt/SA-191-swe-20262534/oh-my-moda/crates/oh-my-moda-agent/src/tool/agent.rs` 的 `run_subagent`，先把最內層放到堆上，外層只傳指標：
```rust
let child = Box::pin(exec_agent.run(queued_prompt.to_string(), None));
let run = Box::pin(tasks::with_subagent_starter(
    *subagent_id,
    crate::retry_event::subagent_request(retry_ctx.clone(), child),
));
```
- 不可調低 `MAX_NESTED_DEPTH`、不可調大測試的執行緒堆疊、不可改 `d293_agent_depth_limit.rs`。
- 若仍溢位，再把 `loop_.rs` 內 `self.handle_stop_hook(…)` 的呼叫改為 `Box::pin(self.handle_stop_hook(…)).await`，並在 Reply 寫明哪一步有效。
- `run_subagent` 仍須 ≤ 100 行，module_lint 須 OK。

**重推前的測試（全部 QUICK PASS）：** `quick_test.py test oh-my-moda-agent d293_`、`test oh-my-moda-agent subagent`、`test oh-my-moda-agent sa191_`（3 次）。
