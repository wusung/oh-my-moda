**Task ID:** D-286
**PR:** #830 https://github.com/wusung/oh-my-moda/pull/830
**分支：** D-286-swe-20262448
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-286-swe-20262448
**Head：** cb5f614434240bfbfdadf7a38d98de1088ec9b3e
**標題：** D-286: 測試不受呼叫端的訊號處置與 pager 環境影響
**開立：** task_pr.py 2026-12-26 02:34:53（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-286

測試繼承了執行環境，所以本機固定失敗 12 項，CI 全部通過。只改測試，產品程式不變。

## 原因

- `LESS` 已設（例如 `-R`）時，git 不再替 `less` 加上 `F`，分頁程式停在 `(END)`。
- 在非互動 shell 的背景執行時，SIGINT、SIGQUIT 是忽略狀態，會跨 `exec` 傳到受測的 `ommd`，Ctrl+C 因此沒有作用。

## 改動

- 新增 `tests/common/signals.rs`：`restore_defaults()` 在子行程 `exec` 前還原訊號，`common/pty.rs`、`d155`、`sa314_support` 使用。
- `d114_git_matrix.rs` 固定 `PAGER=cat`。

**已合入：** PR #830 cf294370aad0f67d7516b458fefcfc5f30e1959c（pr_merge.py）
