**Task ID:** D-030
**PR:** #404 https://github.com/wusung/oh-my-moda/pull/404
**分支：** D-030-swe-20261856
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-030-swe-20261856
**Head：** 8af42522659a139ffe18666765bf4f21f3a61173
**標題：** D-030: swe-ommd task mismatch fix
**開立：** task_pr.py 2026-12-19 23:43:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-030
分支: D-030-swe-20261856
worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-030-swe-20261856/oh-my-moda
派工單: handoff/D-030-swe-20261861.md

## 變更摘要
CI lint 攔下 PR #404（run 50503647254，job=lint），合入 main 前被擋。module_lint 棘輪違規：app.rs::async_main 從基準 571 行增至 579 行（D-030 併入的 --task 綁定區塊），觸及「基準內項目變大即 FAIL」。

本次修正：把 --task 覆寫、fail-closed 驗證與 session 存檔邏輯從 async_main 抽出為三個輔助函式（session_id_precedence_notes、bind_session_task、persist_session_record），async_main 579→542 行（基準 571 內），--task 綁定與 fail-closed 驗證行為不變。只修本任務的問題，未碰其他檔或功能。

## 修改內容
- oh-my-moda/crates/oh-my-moda-cli/src/app.rs：async_main 邏輯抽為輔助函式，579→542 行；消除 module_lint 行數退行。
- docs/notes/swe/D-030.md：新增 2026-12-19 swe-20261861 輪度筆記（結果／根因／教訓）。

## 驗收條件
- cargo check --workspace --tests：通過（0 error）。
- cargo test --workspace --no-fail-fast：全部通過（session_task 3 passed；cli session 測試皆 ok；未見 d018_input_echo PTY 失敗）。
- module_lint：MODULE-LINT OK 322。
- swe-ommd 機制（start/reload/ensure）皆已傳入 --task，與本次修正同一根因，行為不變。

git log --oneline main..HEAD:
8af425226 D-030: 將 app.rs async_main 邏輯抽為輔助函式，使 module_lint 行數回歸基準
28097c3f7 D-030: swe-ommd 綁定指派 Task ID 與 worktree，防止 task/cwd 不匹配

**已合入：** PR #404 067642224db767fd6709f2096b84f3eee89444de（pr_merge.py）
