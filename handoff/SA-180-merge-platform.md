**Task ID:** SA-180
**PR:** #250 https://github.com/wusung/oh-my-moda/pull/250
**分支：** SA-180-swe-20261556
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261556
**Head：** 2b06ecbd6e23d58b69ea877e9f4f9508ea648634
**標題：** REQ-180 auto mode 權限分類器乾淨重實作（修正 module_lint 違規，PR diff 僅含本任務 7 檔）
**開立：** task_pr.py 2026-12-17 10:08:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-180
分支: SA-180-swe-20261556
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261556
交接單: handoff/SA-180-swe-20261578.md

本次修正與原因：
- PR #250 於 head 0e9ddc6a 被 merge-guard 連續擋下，verify-fail 原文：「task PR 不得改 handoff/（交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步）：handoff/PR-255-review.md……請 git checkout <merge-base> -- handoff/ 還原後重推」，分類實作缺陷。
- 本輪以 `git checkout main -- <檔>` 將非本任務異動全部還原為 main 版本（28 檔：handoff/、docs/bootstrap/ommd-watch.md、docs/usage.md、docs/qa/SA-083.md、docs/test-reports/SA-083.md、oh-my-moda/docs/requirements/backlog.md、oh-my-moda/docs/notes/swe/SA-083.md、oh-my-moda/tests/acceptance/SA-083.sh、oh-my-moda/cli app.rs、args.rs、commands/mod.rs、commands/plugin/*、commands/update.rs/*），使 `git diff main --name-only` 僅剩 7 個 SA-180 實作檔；補 docs/notes/swe/SA-180.md 2026-12-17 swe-20261578 修正筆記（結果／根因／教訓）。
- 實作檔與上一輪相同（classifier.rs、classifier/tests.rs、lib.rs、loop_.rs、loop_/tests.rs），無新行為異動；未動 cli 行為邏輯與非本任務 docs。

git log --oneline main..HEAD:
2b06ecbd SA-180: swe-20261578 修正 PR #250 merge-guard，僅保留本任務 7 個實作檔

驗收條件：
- module_lint MODULE-LINT OK（本機驗證，CI 仍為最終判定）。
- cargo check --workspace --tests EXIT=0（僅 oh-my-moda-cli 預先存在警告，無錯誤）。
- cargo test --workspace --no-fail-fast：oh-my-moda-agent 與其餘 crate 全通過；oh-my-moda-cli sa201_paste_collapse 為互動式測試，在本機沙盒無終端／moda 端點而失敗，屬預先存在環境問題，非 SA-180 缺陷（未動 cli 程式碼）。
- PR 僅含 7 個 SA-180 相關檔，未動 handoff/ 與非本任務 docs。
