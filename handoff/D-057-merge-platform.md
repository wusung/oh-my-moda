**Task ID:** D-057
**PR:** #476 https://github.com/wusung/oh-my-moda/pull/476
**分支：** D-057-swe-20261936
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-057-swe-20261936
**Head：** 385b3b46d5aba0c5018a0c3a43b76656f52b7e72
**標題：** D-057: -p 套用 --permission-mode
**開立：** task_pr.py 2026-12-20 13:49:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
`ommd -p --permission-mode <mode>` 不生效：旗標只在互動模式（interactive.rs）寫入 `settings.permissions.mode`；`-p` 路徑（commands/default.rs、app.rs）載入 settings 時未套用。Claude Code 的 `claude -p --permission-mode` 會生效。

## 修法
- `setup.rs` 新增 `apply_permission_mode(&mut Settings, Option<PermissionMode>)`：旗標優先於 settings 檔 `permissions.mode`，套用後重跑 REQ-173 `apply_gate`（旗標不能繞過 disableBypassPermissionsMode／disableAutoMode）。
- `load_cli_settings(&Args, prompts)` = `load_settings` + `apply_permission_mode`；呼叫點：default.rs `-p`、`--file`、app.rs 三處；interactive.rs 改呼叫 `apply_permission_mode`。外層保留 SA-013 的 `with_tool_rules`。
- `--permission-mode` 值解析：採 main 的 `PermissionMode::from_str_value`（default／acceptEdits／plan／bypassPermissions／dontAsk／auto＋舊值 manual／accept），D-057 原 CLI 層別名已由其涵蓋並移除。
- 不改 `--permission-prompts` 語意。
- 未處理（後續缺口）：interactive.rs SlashCommandHandler 的 settings 仍未套用旗標（行數上限，非本單範圍）。

## 測試
`crates/oh-my-moda-cli/tests/d057_print_permission_mode.rs`：127.0.0.1 stub 模型回 `write` 工具呼叫，沙盒 HOME／cwd。
- 無旗標：拒絕寫檔、不呼叫 classifier
- `plan`：未寫檔，tool_result 含 plan mode
- `acceptEdits`：寫檔、不呼叫 classifier
- `auto`：呼叫 permission classifier（stub 回 deny）→ 未寫檔

## 本次修正（第 4 輪，swe-20261984）
- 退回原因：PR #476 與 main 衝突（head 53ccb0b24，handoff/D-057-verify-fail.md，分類：實作缺陷）。
- 處置：`git merge main`（未 rebase／force）；唯一衝突 `crates/oh-my-moda-cli/src/args.rs`：`--permission-mode` 說明與 `parse_permission_mode`。main 已改為 `PermissionMode::from_str_value`，值集合為本分支別名的超集，採 main 側。其餘檔案自動合併。
- 退回檔無「屬其他任務／阻塞於其他 REQ」條件，無未做項目。

**Task ID:** D-057　**分支：** D-057-swe-20261936　**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-057-swe-20261936

```
$ git log --oneline main..HEAD
385b3b46d D-057: merge main，解 args.rs 衝突（parse_permission_mode 採 main 的 PermissionMode::from_str_value，已涵蓋 D-057 別名）
53ccb0b24 D-057: merge main，解 default.rs／interactive.rs 與 SA-013 衝突（load_cli_settings／apply_permission_mode 外層保留 with_tool_rules）
e7907518e D-057: merge main，解 module-baseline 衝突（interactive_loop 實測 238）
3be92524e D-057: -p 套用 --permission-mode
```

### 本機驗證
- `python3 -I scripts/py/module_lint.py`：MODULE-LINT OK 413
- `cargo check --workspace --tests`：Finished，exit 0
- `cargo test --workspace --no-fail-fast`：d057_print_permission_mode `test result: ok. 4 passed; 0 failed`；全量唯一失敗 `d018_input_echo::d018_echo_restored_after_session_exit`（負載 ~35，PTY 逾時），本分支對該檔零差異，單獨重跑 `test result: ok. 4 passed; 0 failed`。

### 驗收條件
1. `ommd -p --permission-mode plan` 不寫檔，tool_result 含 plan mode。
2. `ommd -p --permission-mode acceptEdits` 寫檔且不呼叫 classifier。
3. `ommd -p --permission-mode auto` 經 permission classifier。
4. 無旗標維持拒絕寫檔。
5. 旗標不得繞過 disableBypassPermissionsMode／disableAutoMode（apply_gate）。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
