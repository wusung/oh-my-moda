**Task ID:** D-112
**PR:** #604 https://github.com/wusung/oh-my-moda/pull/604
**分支：** D-112-swe-20262215
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-112-swe-20262215
**Head：** bbc3eca4b957de7112b5430630c5b11663ac761b
**標題：** D-112: hook 逾時預設值對齊 Claude Code 並支援 timeout 欄位
**開立：** task_pr.py 2026-12-22 21:08:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID：** D-112
**分支：** D-112-swe-20262215
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-112-swe-20262215
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-112-swe-20262215.md
**Commit：** bbc3eca4b D-112: hook 逾時預設值對齊 Claude Code 並支援 timeout 欄位
**規格：** REQ-004 FR-004-06、AC-004-05

所有 hook 原本共用固定 120 秒逾時，也不能個別設定。本 PR 改用 Claude Code 的預設值，並支援每個 hook 的 `timeout` 欄位。

## 行為變更

- 預設逾時由一律 120 秒改為：`PreToolUse`、`Stop` 600 秒，`Interrupt` 30 秒。
- hook 可設 `timeout`（秒，大於 0，可含小數），優先於預設值。不合法值會被忽略並印一行警告，其餘設定照常載入。
- 逾時或 turn 中斷時，hook 啟動的子程序一併終止（原本只終止 `sh`）。
- hook 改在獨立 session 執行，不能再開啟 `/dev/tty`，與 Claude Code 官方文件一致。
- 逾時後的處理不變：`PreToolUse` 不阻擋工具，`Stop` 允許結束，`Interrupt` 維持中斷。

## 改動

- `hooks/src/hook/timeout.rs`：預設值查表與有效逾時。
- `hooks/src/hook/process_tree.rs`：獨立 session、終止整個群組。
- `config/src/settings/hook_command.rs`：`HookCommand` 由 `settings.rs` 移出並加上 `timeout`；lint 基準 1348 → 1328。
- `cli/src/turn_interrupt.rs`、`signals.rs`：hook 離開終端機群組後，Interrupt hook 執行中再按 Ctrl+C 會留下 hook。這段期間改為先終止 hook，再重送訊號結束行程。
- `docs/usage.md`、`docs/notes/swe/D-112.md`。

## 驗收

- (a) 預設 600／600／30 秒：`defaults_match_claude_code`
- (b) PreToolUse `timeout: 1`：`pre_tool_use_timeout_field_kills_hook_tree_without_blocking`、`timed_out_hook_does_not_block_tool`
- (c) Interrupt `timeout: 1`：`interrupt_timeout_field_kills_hook_tree`
- (d) 既有設定可載入：`existing_hook_without_timeout_still_loads`
- Ctrl+C：`sigint_during_pre_tool_hook_kills_hook_tree`、`second_sigint_ends_process_and_kills_interrupt_hook`

本機 `cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 為 2048 passed、0 failed、1 ignored；module_lint OK。clippy 由 CI 判定。

## 限制

非 Unix 平台只終止 `sh` 本身，不處理子程序。

**已合入：** PR #604 c9ac987e48d990e3b012823838295edd79c9054a（pr_merge.py）
