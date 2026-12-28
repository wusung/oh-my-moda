**Task ID:** D-111
**PR:** #934 https://github.com/wusung/oh-my-moda/pull/934
**分支：** D-111-swe-20262555
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-20262555
**Head：** f1a8ec9df34e0c500ac4fb9be7f77ec829db07bc
**標題：** D-111: 修正 subagent tool_progress 事件（session_id、heartbeat 欄位、tool_use_id 共用、恢復事件時機、elapsed_time）
**開立：** task_pr.py 2026-12-29 02:30:53（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-111 Task PR（重推：修正 PR #934 與 main 衝結，重新合併 main）

**Task ID:** D-111
**分支:** D-111-swe-20262555
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-20262555
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-111-swe-20262562.md

### git log main..HEAD
```
$(git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-20262555 log --oneline main..HEAD)
```

### 本次修正與原因
依 handoff/D-111-verify-fail.md 修正 PR #934 的兩項退回（皆為實作缺陷，只修本任務的問題）：

1. CI FAIL 52315748308 job=lint（module_lint：run_streaming 188 > 基準 186）：已於 f4c2da0c9 將 `streaming.rs` 內兩處 5 行的 `Generation` 結構各壓為單行（行為不變），188→180 行，回復至基準以下；`scripts/module-baseline.json` 以 `--write-baseline` 下修 186→180，未調高基準。此次重推不再動該檔。
2. PR #934 與 main 衝突（head f4c2da0c9）：在 worktree 內 `git merge main`（11c06bc21，不 rebase），解決 `crates/oh-my-moda-agent/src/tool/agent.rs` `run_subagent` 與 SA-191 PR #933 的並行衝突——依 lead 2026-12-28 補充，整段保留 main 那一側（`_guard`、`let child = Box::pin(exec_agent.run(...))`、`tasks::with_subagent_starter(...)` 與 5 行註解），刪除 D-111 側 2 行；D-111 在同函式上方的 `session_id` 變更（`main_session()` 優先，子代理重試事件帶主對話 session id）照常保留。最內層先 `Box::pin`，否則 `d293_agent_depth_limit` 會堆疊溢位。
3. `scripts/module-baseline.json`：`loop_.rs::run` SHRink（115→已符合），以 `--write-baseline` 下修並一併 commit，未調高基準。

### 驗證結果（全部 QUICK PASS）
- `quick_test.py check oh-my-moda-agent`：QUICK PASS local ab4f922d6（cargo check --tests）
- `quick_test.py test oh-my-moda-agent d293_`：QUICK PASS run 52356115854（1 passed；d293_agent_depth_limit）
- `quick_test.py test oh-my-moda-agent sa191_`：QUICK PASS run 52356529580（6 passed）
- `quick_test.py test oh-my-moda-agent --lib retry_event`：QUICK PASS run 52357332911 前身 run 52356909581（9 passed；subagent_retry_event / recovered 斷言）
- `quick_test.py test oh-my-moda-cli d111_`：QUICK PASS run 52357332911（5 passed；d111_heartbeat_e2e、d111_subagent_retry_e2e、d111_parallel_subagent_e2e）
- `module_lint.py --base 11c06bc21`：MODULE-LINT OK 1121（baseline 未調高）

### 驗收條件（REQ-012 FR-012-11，AC-012-14～18）
- AC-012-14：心跳次數、順序、`parent_tool_use_id`、`tool_use_id` 結尾、間隔覆寫 → d111_heartbeat_e2e
- AC-012-15：短工具無心跳、subagent 內工具無心跳 → retry_event 單元測試
- AC-012-16：subagent 重試 `attempt`、`error_status`、`error_category`、恢復事件 → d111_subagent_retry_e2e
- AC-012-17：平行 subagent `parent_tool_use_id` 與 `agent_id` 不同 → d111_parallel_subagent_e2e
- AC-012-18：text/json 不含 `tool_progress` → d111_subagent_retry_event（單元測試）

### 備註
- 不合併 PR、不移除 worktree、不直接執行 gh，不 prompt platform；推進器之後會關本 tab。
- `git log main..HEAD` 僅含本任務 commits 與本次合併；未 `git commit --amend`、不 rebase、不 force push。
- SA-191 PR #933 已合入 main（lead 2026-12-28 補充），此處衝突已依其說明解決；等 lead 讀碼核對後併入 main、CI 重跑。

**暫緩合併：** lead 2026-12-28：等 SA-191 第 1 段（PR #933）合入 main，兩者都改 `tool/agent.rs`。解除條件：#933 合入後本分支併入 main、CI 重跑通過，lead 讀碼核對後由 lead 刪除本行。
