**Task ID:** D-111
**PR:** #920 https://github.com/wusung/oh-my-moda/pull/920
**分支：** D-111-swe-20262544
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-20262544
**Head：** df42577c02daaa8c463674bc4f0f990dbf876972
**標題：** D-111: stream-json tool_progress 心跳與子代理重試事件（AC-012-14～18）
**開立：** task_pr.py 2026-12-28 18:10:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-111: stream-json `tool_progress` 心跳與子代理重試事件（AC-012-14～18）

**Task ID:** D-111
**分支:** D-111-swe-20262544
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-20262544
**交接單:** handoff/D-111-swe-20262544.md

## 改動摘要

主對話工具執行每 30 秒送 `tool_progress`（`heartbeat: true`）；subagent 重試等待時送 `tool_progress`（含 `subagent_retry`），恢復後送不含 `subagent_retry` 的 `tool_progress`。`text`/`json` 輸出不變。

### 實作
- `crates/oh-my-moda-agent/src/loop_/tool_progress.rs`（新）：`Heartbeat` 結構，執行期間定時送心跳；間隔由 `OMMD_TOOL_HEARTBEAT_MS` 覆寫（僅測試，正式預設 30 秒）。
- `crates/oh-my-moda-agent/src/loop_/tool_call.rs`（改）：`run_tool` 包裝在 `Heartbeat::during` 內。
- `crates/oh-my-moda-agent/src/tool/agent.rs`（改）：`run_subagent` 僅於 `retried` 為 true 時送 `emit_subagent_recovered`；子代理執行以 `subagent_request` 標記。
- `crates/oh-my-moda-agent/src/agent.rs`（改）：forwarder 篩除子代理內部 `tool_progress` 心跳。
- `crates/oh-my-moda-agent/src/retry_event.rs`（改）：`SUBAGENT_RETRY` task-local、`emit_subagent_retry`、`emit_subagent_recovered`；`emit` 對子代理不送 `system/api_retry`；`main_session` 改 `pub(crate)`。
- `crates/oh-my-moda-agent/src/retry_notice.rs`（改）：子代理時額外送 `tool_progress`（`subagent_retry`）。
- `crates/oh-my-moda-agent/src/loop_/interrupted.rs`（改）：subagent 分支不設 `MAIN_SESSION`。

### 測試
- `crates/oh-my-moda-agent/src/retry_event/tests.rs`：新增 `run_subagent_recovery_gated_on_retried`。
- `crates/oh-my-moda-cli/tests/it/d111_heartbeat_e2e.rs`（新）：AC-012-14 慢工具期間產出 `heartbeat: true`。
- `crates/oh-my-moda-cli/tests/it/d111_subagent_retry_e2e.rs`（新）：AC-012-16 529 重試事件；新增無重試不送恢復事件。
- `crates/oh-my-moda-cli/tests/it/d111_parallel_subagent_e2e.rs`（新）：AC-012-17 平行 subagent ID 皆不同。
- `crates/oh-my-moda-cli/tests/it/main.rs`：依字母序註冊三個新模組。

### 驗收
- `cargo test -p oh-my-moda-agent --lib`：retry_event 9 通過，tool_progress 2 通過
- `cargo test -p oh-my-moda-cli --test it d111_`：4 通過，0 失敗
- `cargo check --workspace --tests`：通過
- `python3 -I scripts/py/module_lint.py` → `MODULE-LINT OK 1113`

## Commit
`6721aae14` D-111: stream-json tool_progress 心跳與子代理重試事件（AC-012-14～18）
`a7e93fb5f` D-111: run_subagent 僅於 retried 時送恢復事件，補無重試端對端測試
`a3ae56a7f` D-111: 更新交接單 Reply

TASKPR OPEN

**已合入：** PR #920 dd5144633a4b949877055e10b9f08b6915901841（pr_merge.py）
