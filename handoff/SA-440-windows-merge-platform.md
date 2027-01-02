**Task ID:** SA-440-windows
**PR:** #1245 https://github.com/wusung/oh-my-moda/pull/1245
**分支：** SA-440-windows
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-440-windows
**Head：** 2f6091ec97686dae87c180c89f0238da7d3f9b54
**標題：** SA-440-windows: 修正 Windows 編譯失敗
**開立：** task_pr.py 2027-01-02 17:51:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-440-windows
**分支：** SA-440-windows
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/SA-440-windows
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-440-windows-swe-ommd.md

`git log --oneline main..HEAD`：
2f6091ec97 SA-440-windows: 修正 Windows 編譯失敗（pinned.rs MetadataExt cfg(unix)，Windows fail-closed）

改了哪些檔與原因：
- `crates/oh-my-moda-config/src/file_update/pinned.rs`：`use std::os::unix::fs::MetadataExt` 改為 `#[cfg(unix)]`，避免 Windows E0433；`pinned_check` 的 `Some(entry)` 分支中 `meta.dev()`/`meta.ino()`/`meta.nlink()` 包在 `#[cfg(unix)]`，Windows 無法做同等身份比對時採 fail-closed（`Refusal::Replaced`，拒絕寫入）。Unix 行為逐位元不變，安全檢查不放寬。

驗收條件：
- `windows-build` CI 必須是 success，否則繼續修。

不合併、不移除 worktree、不直接執行 gh。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
