**Task ID:** D-040
**PR:** #442 https://github.com/wusung/oh-my-moda/pull/442
**分支：** D-040-swe-20261902
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-040-swe-20261902
**Head：** a79dbb48bca7507f60d5121145ae5cc2e00b8eef
**標題：** D-040: Windows 建置修正（unix 專屬碼加 cfg(unix)）
**開立：** task_pr.py 2026-12-20 05:53:48（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-040：Windows 建置修正

- Task ID：D-040（defect，High）
- 分支：`D-040-swe-20261902`
- worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-040-swe-20261902`
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-040-swe-20261902.md`

### Commits（`git log --oneline main..HEAD`）
```
a79dbb48b D-040: unix 專屬權限碼加 cfg(unix)，修 Windows 建置
```

### 改動檔與原因（不改 unix 行為）
- `oh-my-moda-agent/src/auth/store.rs`：憑證檔／目錄 0600／0700 chmod 與 `PermissionsExt` 加 `#[cfg(unix)]`；非 unix 的 `tighten_dir`／`tighten_file` 為 no-op（Windows 無 POSIX 模式位元，對標 Claude Code）。
- `oh-my-moda-cli/src/commands/setup_token.rs`：token 檔 0600、目錄 0700 同上處理。
- `oh-my-moda-cli/src/paste.rs`：paste cache 目錄 0700／檔 0600 同上處理。
- 測試（讓 Windows `cargo check --tests` 可編譯）：
  - `cli/tests/{d018_input_echo,d023_interactive_tool_rendering,sa154_interactive_rendering,sa201_paste_collapse}.rs`：pty harness 直接用 POSIX libc，整檔 `#![cfg(unix)]`。
  - `cli/tests/instance.rs`、`cli/src/instance/tests.rs`：假 herdr 為 bash 腳本＋chmod，整檔 `#![cfg(unix)]`。
  - `cli/tests/auth_status.rs`：0600 斷言僅 unix；非 unix 驗檔案存在。
  - `cli/src/commands/checkpoint/tests.rs`：symlink 測試僅 unix。
- 交接單起點清單其餘項目（sandbox.rs、exit_plan_mode.rs、scratchpad.rs、checkpoint.rs、ide.rs、main.rs 等）已有 cfg(unix)，未改。

### 證據（x86_64-pc-windows-gnu 交叉編譯）
- 修改前 `cargo check --workspace`：6 error（`auth/store.rs`：E0433×1、E0599×5），修 agent 後 cli 再現 7 error（setup_token.rs、paste.rs）。
- 修改後 `cargo check --workspace`：0 error。
- 修改後 `cargo check --workspace --tests`：0 error（修前 83）。
- linux：`cargo check --workspace --tests` 0 error；`cargo test --workspace --no-fail-fast` 1311 passed／5 failed——`tool::todo` 2 個（既有平行 race，`--test-threads=1` 全過）、`d018_input_echo` 3 個（負載下 pty 逾時，單獨重跑全過），與本 PR 無關。
- `module_lint.py`：MODULE-LINT OK 336。

**最終以 PR CI 的 windows-build job 判定。**

🤖 Generated with [Claude Code](https://claude.com/claude-code)
