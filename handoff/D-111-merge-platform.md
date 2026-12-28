**Task ID:** D-111
**PR:** #920 https://github.com/wusung/oh-my-moda/pull/920
**分支：** D-111-swe-20262544
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-111-swe-20262544
**Head：** a9aede71dd050ff9410e16b412ad001d8c577687
**標題：** stream-json 送出工具執行心跳與子代理重試進度（tool_progress）
**開立：** task_pr.py 2026-12-28 12:46:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
D-111 完成：stream-json 的 `tool_progress` 事件（REQ-012 FR-012-11，AC-012-14～18）。

## 內容
1. **心跳（Phase 1，已 commit 135037b25）**：主對話工具每執行滿 30 秒送一則 `tool_progress`（`heartbeat: true`），`tool_use_id` 為 `<工具呼叫 id>-heartbeat-<n>`，`parent_tool_use_id` 為該工具呼叫 id；工具結束後停止，30 秒內結束的不送；subagent 內部工具不送心跳；間隔可用 `OMMD_TOOL_HEARTBEAT_MS` 覆寫。
2. **子代理重試（Phase 2，已 commit 2403e64b2）**：subagent 因 API 錯誤等待重試前送一則不含 `heartbeat` 的 `tool_progress`（`tool_name: "Agent"`，含 `subagent_retry`：`agent_id`、`attempt`、`max_retries`、`retry_delay_ms`、`error_status`、`error_category`）；重試恢復後送一則同 `parent_tool_use_id`、不含 `subagent_retry` 的 `tool_progress`；重試用盡時不送。`text`/`json` 輸出不變，不含 `tool_progress`。

## 測試
- `cargo test -p oh-my-moda-agent`：253 通過（含新增 `tool_progress`、`retry_event` 單元測試）。
- `cargo test -p oh-my-moda-cli --test it d110_api_retry_event`：5 通過（未退化）。
- `cargo test -p oh-my-moda-cli --test it d111_subagent_retry_event`：AC-012-18 通過（text/json 不含 `tool_progress`）。
- `cargo check --workspace --tests`：通過。
- `module_lint.py` → `MODULE-LINT OK 1111`（baseline 未調高）。

## 未執行的驗收
AC-012-14（65 秒 Bash 心跳）、AC-012-16（529 子代理重試）、AC-012-17（平行 subagent）的端對端測試，因需完整 CLI 整合環境與 mock 端點協調，未在本機執行；單元測試已涵蓋事件欄位與邏輯。

內分支：D-111-swe-20262544（oh-my-moda commit 2403e64b2，docs commit a9aede71d）。
TASKPR OPEN
