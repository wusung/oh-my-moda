**Task ID:** D-111
**PR:** #934 https://github.com/wusung/oh-my-moda/pull/934
**分支：** D-111-swe-20262555
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-20262555
**Head：** df4480820a9ad4b4db634cb8c91082e1f5b496c1
**標題：** D-111: 修正 subagent tool_progress 事件（session_id、heartbeat 欄位、tool_use_id 共用、恢復事件時機、elapsed_time）
**開立：** task_pr.py 2026-12-28 22:30:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-111 Task PR

**Task ID:** D-111
**分支:** D-111-swe-20262555
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-20262555
**派工單:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-111-swe-20262555.md

### git log main..HEAD
```
df4480820 D-111: 修正 subagent tool_progress session_id 為父代理 session id
c016e230f Merge branch 'main' into D-111-swe-20262555
c79be3634 D-111: 修正 subagent 重試事件（session_id、heartbeat 欄位、tool_use_id 共用、恢復事件時機、elapsed_time）
```

### 改了哪些檔與原因

**程式碼（crates/oh-my-moda-agent/）：**
- `src/tool/agent.rs`：新增 `parent_session_id` 欄位、`set_parent_session_id()`；`run_subagent` 以 `parent_session_id` 作為 `tool_progress` 事件 `session_id` 欄位來源（修正子代理重試事件 `session_id` 為空字串的缺陷）；補回 D-284、`Box::pin`、D-293 註解
- `src/loop_forward.rs`：`tag_agent_tool_call` 從 `AgenticLoop.session_id` 設定 `parent_session_id`
- `src/loop_.rs`：新增 `session_id()` getter（pub(crate)）
- `src/retry_event.rs`：`session_id` 取自 `main_session()`（非空字串）；移除 `heartbeat` 欄位；`elapsed_time_seconds` 取自 `started_at.elapsed()`
- `src/retry_notice.rs`：`recover()` 僅在 `retried` 為 true 時送恢復事件，送後重設旗標
- `src/retry_event/tests.rs`：斷言不含 `heartbeat` 欄位、`session_id` 等於 `system/init`、`elapsed_time_seconds` 為 u64

**模型重試層（crates/oh-my-moda-model/）：**
- `src/retry.rs`：`Retrier::run` 在重試成功後呼叫 `send_recovery()`；失敗前儲存 `last_notice`
- `src/retry/notice.rs`：新增 `set_recovery_notifier()`、`send_recovery()`、`RECOVERY_NOTIFIER`

**端對端測試（crates/oh-my-moda-cli/tests/it/）：**
- `d111_heartbeat_e2e.rs`：AC-012-14 斷言恰有兩則心跳，`tool_use_id` 結尾 `-heartbeat-0`／`-heartbeat-1`，皆在 `tool_result` 之前
- `d111_parallel_subagent_e2e.rs`：AC-012-17 兩個子代理各先回 529，斷言兩則 `subagent_retry` 的 `parent_tool_use_id` 與 `agent_id` 皆不同、`tool_use_id` 相同（`agent_` 開頭）、`session_id` 等於 `system/init`，兩則恢復事件，無 `system/api_retry`、無 `heartbeat` 欄位
- `d111_subagent_retry_e2e.rs`：AC-012-16 連續兩次 529，`attempt` 依序 1、2，恢復事件在重試成功後送出，無 `system/api_retry`，無 `heartbeat` 欄位，`session_id` 等於 `system/init`

**文件：**
- `docs/notes/swe/D-111.md`：更新做法、變更檔案、測試、驗收對照（反映當前 worktree 實作）
- `docs/usage.md`：記錄 `tool_progress` 心跳與子代理重試事件（v0.12.0 起）

### 驗收條件（REQ-012 FR-012-11，AC-012-14～18）

- AC-012-14：心跳次數、順序、`parent_tool_use_id`、`tool_use_id` 結尾、間隔覆寫 → d111_heartbeat_e2e（已通過）
- AC-012-15：短工具無心跳、subagent 內工具無心跳 → retry_event 單元測試（已通過）
- AC-012-16：subagent 重試 `attempt`、`error_status`、`error_category`、恢復事件 → d111_subagent_retry_e2e（已通過）
- AC-012-17：平行 subagent `parent_tool_use_id` 與 `agent_id` 不同 → d111_parallel_subagent_e2e（已通過）
- AC-012-18：text/json 不含 `tool_progress` → d111_subagent_retry_event（已通過）

### 測試結果

- `cargo check --workspace --tests`：通過
- `python3 -I scripts/py/module_lint.py` → `MODULE-LINT OK 1115`（baseline 未調高）
- `quick_test.py check oh-my-moda-agent`：QUICK PASS local
- `quick_test.py check oh-my-moda-cli`：QUICK PASS local
- `quick_test.py test oh-my-moda-agent --lib retry_event`：QUICK PASS（9 passed）
- `quick_test.py test oh-my-moda-cli d111_`：QUICK PASS（5 passed，52314655745）

### 備註

- PR #920（舊 worktree D-111-swe-20262544）已合入但被 lead 標 Redo（未達 FR-012-11）。本 PR 為重做，修正所有 lead 核對列出的缺陷。
- PR 可先開，但要等 SA-191 第 1 段合入後才合併。lead 會在 PR 紀錄加「暫緩合併」，請不要刪除。
- PR 內不含 handoff/；不改 backlog／changelog；不合併 PR；不用 git commit --amend、不 rebase、不 force push。

TASKPR OPEN

**暫緩合併：** lead 2026-12-28：等 SA-191 第 1 段（PR #933）合入 main，兩者都改 `tool/agent.rs`。解除條件：#933 合入後本分支併入 main、CI 重跑通過，lead 讀碼核對後由 lead 刪除本行。
