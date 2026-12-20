**Task ID:** D-057
**PR:** #476 https://github.com/wusung/oh-my-moda/pull/476
**分支：** D-057-swe-20261936
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-057-swe-20261936
**Head：** 3be92524ef22fcc68cbccba9dd25b99adbb886eb
**標題：** D-057: -p 套用 --permission-mode
**開立：** task_pr.py 2026-12-20 10:06:06（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
`ommd -p --permission-mode <mode>` 不生效：旗標只在互動模式（interactive.rs）寫入 `settings.permissions.mode`；`-p` 路徑（commands/default.rs、app.rs）載入 settings 時未套用。Claude Code 的 `claude -p --permission-mode` 會生效。

## 修法
- `setup.rs` 新增 `apply_permission_mode(&mut Settings, Option<PermissionMode>)`：旗標優先於 settings 檔 `permissions.mode`，套用後重跑 REQ-173 `apply_gate`（旗標不能繞過 disableBypassPermissionsMode／disableAutoMode）。
- `load_cli_settings(&Args, prompts)` = `load_settings` + `apply_permission_mode`；呼叫點：default.rs `-p`（傳入 -p 的 deny 預設 prompts）、`--file`、app.rs 三處；interactive.rs 改呼叫 `apply_permission_mode`（796 行，原 799）。
- `--permission-mode` 另接受 Claude Code 值 `default`（=manual）、`acceptEdits`、`dontAsk`（PM 要求的 acceptEdits 測試需要）。
- 不改 `--permission-prompts` 語意。
- 未處理（列為後續缺口）：`bypassPermissions` 值尚未接受；interactive.rs:191 SlashCommandHandler 的 settings 仍未套用旗標（行數上限，非本單範圍）。

## 測試
`crates/oh-my-moda-cli/tests/d057_print_permission_mode.rs`：127.0.0.1 stub 模型回一個 `write` 工具呼叫，沙盒 HOME／cwd（tempdir）。
- 無旗標（對照）：拒絕寫檔、不呼叫 classifier
- `plan`：未寫檔，tool_result 含 plan mode
- `acceptEdits`：檔案寫入、不呼叫 classifier
- `auto`：呼叫 permission classifier（stub 回 deny）→ 未寫檔，tool_result 含 `permission denied by classifier`

## 舊碼 FAIL 證據（`git apply -R` 還原 src 後跑同一測試）
```
test d057_print_accept_edits_allows_write ... FAILED   (invalid value 'acceptEdits' for '--permission-mode')
test d057_print_plan_mode_refuses_write ... FAILED     (tool_result: ... per-call approval required)
test d057_print_without_mode_denies_write ... ok
test d057_print_auto_mode_goes_through_classifier ... FAILED  (auto mode must consult the permission classifier)
```
新碼：4 passed。

## 本機驗證
- `cargo check --workspace --tests`：exit 0
- `cargo test --workspace --no-fail-fast`：exit 0，0 failed
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK；基準下修 interactive_loop 247→244

🤖 Generated with [Claude Code](https://claude.com/claude-code)
