**Task ID:** D-035
**PR:** #430 https://github.com/wusung/oh-my-moda/pull/430
**分支：** D-035-swe-20261892
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-035-swe-20261892
**Head：** 89bc396868745717313f79d45125ef8317999bb1
**標題：** 權限與 hook 拒絕的 tool_result 標記 is_error
**開立：** task_pr.py 2026-12-20 04:21:26（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-035：權限與 hook 拒絕的 tool_result 標記 is_error

- **Task ID：** D-035
- **分支：** D-035-swe-20261892
- **Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-035-swe-20261892
- **交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-035-swe-20261892.md

**git log --oneline main..HEAD：**
```
89bc39686 D-035: 權限與 hook 拒絕的 tool_result 標記 is_error
```

**改了哪些檔與原因：**
- `oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs`（+13/−13，行數維持 1368）：`process_tool_call` 原本只回傳字串，呼叫端以字串比對推測 is_error，`denied by settings`／`Hook denied`／`Permission denied (deny)` 在 `run()` 未命中，送回模型與 stream-json 的 tool_result 為 `is_error: false`。改回傳 `(String, bool)`：settings deny、classifier、safety gate、denyInsteadOfPrompting、MCP 規則、使用者／非互動 ask 拒絕、classifier 失敗後拒絕、worktree 存取拒絕、PreToolUse hook deny、找不到工具、執行失敗一律 true；`run()`／`run_streaming()` 以 `flagged_error || 既有字串判斷` 決定 is_error。拒絕訊息文字不變。
- `oh-my-moda/crates/oh-my-moda-agent/tests/tool_result_is_error_test.rs`（新增，5 項）：settings deny（內建 Bash、MCP）、hook deny、非互動 ask 預設拒絕 → `is_error: true` 且工具未執行；成功執行 → `false`。修正前 4 FAIL／1 ok，修正後 5 passed。

**驗收條件：**
- AC-1：MCP 工具被 deny 規則拒絕時 stream-json tool_result 為 `"is_error":true`（單元層已測；已部署執行檔重測待 rc 由 qa 執行 SA-272 情境 1、3）。
- AC-2：settings deny 內建工具、hook deny、非互動 ask 預設拒絕皆 `"is_error":true`（新測試涵蓋）。
- AC-3：拒絕訊息文字不變（測試以前綴比對）；成功工具 `is_error` 維持 false。
- AC-4：本機 `cargo check --workspace --tests` Finished；`cargo test --workspace --no-fail-fast` 1298 passed、1 failed（`install_command_exit_zero_no_stderr_both_false`，平行執行 stderr 擷取 flaky，與本改動無關；ommd bin 重跑 233 passed / 0 failed）。MODULE-LINT OK 331。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #430 6bb96294eb0717c63597b3af149011daf96b3110（pr_merge.py）
