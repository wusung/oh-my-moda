**Task ID:** SA-440-windows
**PR:** #1245 https://github.com/wusung/oh-my-moda/pull/1245
**分支：** SA-440-windows
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-440-windows
**Head：** 419dc3e4f903d61337d09464ad0fb78559e048b5
**標題：** SA-440-windows: 修正 Windows 編譯失敗
**開立：** task_pr.py 2027-01-02 18:27:05（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-440-windows
**分支：** SA-440-windows
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-440-windows
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-440-windows-swe-ommd.md

`git log --oneline main..HEAD`：
419dc3e4f9 SA-440-windows: 修正 Windows pinned.rs md.dev()/ino() 未包含 cfg(unix)（fail-closed）
2f6091ec97 SA-440-windows: 修正 Windows 編譯失敗（pinned.rs MetadataExt cfg(unix)，Windows fail-closed）

改了哪些檔與原因：
- `crates/oh-my-moda-config/src/file_update/pinned.rs`：
  1. `use std::os::unix::fs::MetadataExt` 改為 `#[cfg(unix)]`，避免 Windows E0433。
  2. `pinned_check` 的 `Some(entry)` 分支中 `meta.dev()`/`meta.ino()`/`meta.nlink()` 包在 `#[cfg(unix)]`；Windows 無法做同等身份比對時採 fail-closed（`Refusal::Replaced`，拒絕寫入）。
  3. symlink+pin 的 `md.dev()`/`md.ino()` match guard 改為 `#[cfg(unix)]`；Windows 無法做同等身份比對時採 fail-closed（`Refusal::LinkSubstituted`，拒絕寫入）。
- Unix 行為逐位元不變，安全檢查不放寬。

驗收條件：
- `windows-build` CI 必須是 success，否則繼續修。

不合併、不移除 worktree、不直接執行 gh。

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**暫緩合併：** windows-build 仍失敗（pinned.rs:198 E0599）；轉為 success 後由 lead 移除本行。
