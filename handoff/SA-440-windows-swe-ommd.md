**Task ID:** SA-440-windows
**From:** lead　**To:** swe-ommd
**優先度：** Highest（main 的 Windows 版編不過）
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/SA-440-windows-swe-ommd`（`<wt>`，分支 `SA-440-windows-swe-ommd`，從 main 開）

## 任務

修正 main 的 `windows-build` 失敗。

- 錯誤：`oh-my-moda/crates/oh-my-moda-config/src/file_update/pinned.rs:13` 無條件 `use std::os::unix::fs::MetadataExt`（CI run 53274868398，`E0433`）；引入於 `b5a14973bc`（SA-440 PR 1）。同檔另有 `md.dev()`／`ino()`、`libc::O_NOFOLLOW` 等 Unix 專屬用法。
- 要求：Unix 行為**逐位元不變**（這是安全檢查，不得放寬）；Windows 用 `cfg` 分開。Windows 無法做同等身份比對時採 fail-closed（拒絕寫入）或標準庫可用的等價檢查，選哪個寫在 Reply。
- 同一 CI log 另有 `oh-my-moda-ui/src/stdin_gate/prompt.rs` 的訊息，確認是否只是警告。

## Steps

1. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b SA-440-windows-swe-ommd /home/ubuntu/Workspace/oh-my-moda-wt/SA-440-windows-swe-ommd main`。
2. Read `pinned.rs` 全檔；Edit 修改（路徑一律在 `<wt>` 內）。
3. Bash：`python3 -I <wt>/scripts/py/module_lint.py`；`git commit`（訊息以 `SA-440-windows:` 開頭）。
4. Bash：在 `<wt>` 跑 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/quick_test.py test oh-my-moda-cli sa440_`；QUICK PASS 且項數大於 0。本機不跑 cargo。
5. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-440-windows --title "SA-440-windows: 修正 Windows 編譯失敗" --body-file -`。
6. PR 的 `windows-build` 必須是 success，否則繼續修。結果寫在 `## Reply` 之後（`###` 標題）。

不合併、不移除 worktree、不直接執行 gh。不要載入 skill（例外：oh-my-moda-workflow、rust-build-hygiene）。

## Reply
