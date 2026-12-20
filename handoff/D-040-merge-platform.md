**Task ID:** D-040
**PR:** #442 https://github.com/wusung/oh-my-moda/pull/442
**分支：** D-040-swe-20261902
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-040-swe-20261902
**Head：** 3e561d4516ca4d40ee4a39e3751fc2de414f496b
**標題：** D-040: Windows 建置修正（unix 專屬碼加 cfg(unix)）
**開立：** task_pr.py 2026-12-20 06:23:37（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## D-040：Windows 建置修正

- Task ID：D-040（defect，High）
- 分支：`D-040-swe-20261902`
- worktree：`/home/ubuntu/Workspace/oh-my-moda-wt/D-040-swe-20261902`
- 交接單：`/home/ubuntu/Workspace/oh-my-moda/handoff/D-040-swe-20261902.md`、本輪 `/home/ubuntu/Workspace/oh-my-moda/handoff/D-040-swe-20261907.md`

### 本次修正（退回原因：與 main 衝突，見 /home/ubuntu/Workspace/oh-my-moda/handoff/D-040-verify-fail.md）
- `git merge main`（未 rebase）解 `oh-my-moda-cli/src/commands/setup_token.rs` 衝突：採 main 的 SA-090 新實作（afe3cbd00），在其上重新套 D-040 的 cfg(unix)：
  - `OpenOptionsExt::mode(0o600)`、`set_permissions(0o600)`、`PermissionsExt` 匯入限 unix。
  - SA-090 新增的 termios 不回顯讀取（`libc::tcgetattr`／`as_raw_fd`）限 unix；非 unix 以 crossterm raw mode 讀按鍵、不回顯，Enter 結束、結束一律離開 raw mode（保留 SA-090「輸入不回顯」語意）。
- SA-090 帶進的測試同樣用 unix API，0600／0700 斷言限 unix：`cli/src/commands/setup_token/tests.rs`、`cli/tests/sa090_setup_token.rs`。
- `docs/notes/swe/D-040.md`：本輪筆記。

### Commits（`git log --oneline main..HEAD`）
```
5f9761329 D-040: merge main 解 setup_token.rs 衝突，SA-090 新碼／測試的 unix 專屬 API 加 cfg(unix)
a79dbb48b D-040: unix 專屬權限碼加 cfg(unix)，修 Windows 建置
```

### 原改動檔（a79dbb48b，不改 unix 行為）
- `oh-my-moda-agent/src/auth/store.rs`、`oh-my-moda-cli/src/commands/setup_token.rs`、`oh-my-moda-cli/src/paste.rs`：0600／0700 chmod 加 `#[cfg(unix)]`，非 unix no-op。
- 測試：pty harness 與假 herdr 測試整檔 `#![cfg(unix)]`；`auth_status.rs` 0600 斷言限 unix；checkpoint symlink 測試限 unix。

### 驗收條件與證據
- x86_64-pc-windows-gnu 交叉編譯：`cargo check --workspace` 0 error；`cargo check --workspace --tests` 0 error（merge 後重跑）。
- linux：`cargo check --workspace --tests` 0 error；`cargo test --workspace --no-fail-fast` 1329 passed／2 failed——`tool::todo::tests::{mark_complete_sets_completed,remove_removes_item}`，既有平行 race（本分支未改 todo 相關檔，`--test-threads=1` 6 passed）。
- `module_lint.py`：MODULE-LINT OK 336。

**最終以 PR CI 的 windows-build job 判定。**

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #442 051006f8e917ef26f8d1e7179310ff994b11cb7a（pr_merge.py）
