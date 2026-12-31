**Task ID:** D-090
**PR:** #1070 https://github.com/wusung/oh-my-moda/pull/1070
**分支：** D-090-swe-20262744
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-090-swe-20262744
**Head：** 6d8a93b73a39cac9b8f208787debd77a25cdd2cf
**標題：** 修正 /statusline 多字描述與 cost 行數累計
**開立：** task_pr.py 2026-12-31 12:18:46（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 變更摘要

D-090 修正 statusLine 兩處與 Claude Code 不一致：

1. `/statusline <多字描述>`：原 `parts.get(1)` 只取第一個字，現取 `parts[1..]` 全文（`delete|clear|remove` 單字時才視為子命令）。新增 `parse_statusline_args()` 與 `StatusLineAction`，並在 `slash_commands/tests.rs` 單元測試四項。
2. `cost.total_lines_added`／`total_lines_removed`：原固定為 0，現由 Edit/Write 工具結果累計 session 內增刪行數。`edit.rs`/`write.rs` 回傳 `lines_added`/`lines_removed`；`payload.rs` `count_history` 依 `tool_call_id` 歸屬 ToolResult 累計，`build_payload` 填入 cost 欄位。補 `edit/tests.rs`、`write/tests.rs`（新檔）、`payload/tests.rs` 單元測試。

## 測試結果

- `module_lint.py` → MODULE-LINT OK 1577（baseline 未調高）
- `cargo check -p oh-my-moda-agent --tests` / `-p oh-my-moda-cli --tests` → 通過
- 單元測試全過：`parse_statusline_args` 四項、`edit_result_returns_line_counts`、`write_result_returns_line_counts`、`write_new_file_returns_zero_removed`、`count_history_counts_edit_write_line_changes`

## 未變更

- `cost.total_cost_usd`/`total_api_duration_ms` 歸 D-081，本單不動。
- `model.display_name = model id` 屬平台例外，不登錄。

TASKPR OPEN
