**Task ID:** SA-180
**PR:** #250 https://github.com/wusung/oh-my-moda/pull/250
**分支：** SA-180-swe-20261556
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261556
**Head：** 0e9ddc6a1c804330291173c20e20fca62e7d04eb
**標題：** REQ-180 auto mode 權限分類器乾淨重實作（修正 module_lint 違規）
**開立：** task_pr.py 2026-12-17 09:49:12（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-180
分支: SA-180-swe-20261556
Worktree 路徑: /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261556/oh-my-moda

git log --oneline main..HEAD:
0e9ddc6a SA-180: 還原 docs/bootstrap/ommd-watch.md 至 main 最新版本
09a7d3ca SA-180: 還原殘留非本任務 handoff 檔至 main 版本
be7e9fbf SA-180: 修正 PR #250 diff 雜入非本任務異動，僅保留 SA-180 實作檔
3b9e1d58 SA-180: 修正 PR #250 與 main 的衝突（合入 main 後 docs/bootstrap/ommd-watch.md 取主線版本，SA-110 triage log 不進 PR diff），僅保留 SA-180 實作檔；下修 module_lint baseline；補 2026-12-17 swe-20261571 修正筆記
89737fa0 SA-180: 恢復 docs/bootstrap/ommd-watch.md 至 main 版本，使 PR #250 僅含 SA-180 相關檔
695b6fc1 SA-180: 併入最新 main（a7e4b9fb），使 PR #250 head 與 main 對齊，避免 PR 內容夾入 main 僅有的 W 根層文件異動
92abf013 SA-180: 補 2026-12-17 swe-20261566 修正筆記（結果／根因／教訓；CI 先前於壞掉的 main 上跑 lint，已併入最新 main 並重推 PR #250）
fedd9c92 SA-180: 再次併入最新 main（a40ff32c），使 PR #250 head 與 main 對齊，避免 PR 內容夾入 main 僅有的 W 根層文件異動
edbefafd SA-180: 併入 main（修復在壞掉的 main 上跑的 CI lint，使 PR #250 可重新觸發新 CI）
8520523e SA-180: 修正 module_lint 違規（loop_.rs／process_tool_call／run_streaming 再度超標），抽共用小函式並下修基準
a2744952 SA-180: Redo REQ-180 auto mode 權限分類器乾淨重實作

本次修正與原因：
- PR #250 連續被 merge-guard 與 review 擋下，原因皆為 task PR diff 雜入非本任務的 handoff/ 與 docs 異動（如 handoff/PR-258-review.md、handoff/SA-180-merge-platform.md、SA-085 相關文件刪除等）。本輪以 `git checkout main -- <檔>` 還原所有非本任務檔，並 commit 與 2026-12-17 swe-20261573 修正筆記；`git diff main --name-only` 僅剩 7 個 SA-180 檔。
- 實作檔與上一輪相同（classifier.rs、classifier/tests.rs、lib.rs、loop_.rs、loop_/tests.rs、docs/notes/swe/SA-180.md、scripts/module-baseline.json），無新行為異動；未動 cli 行為邏輯與非本任務 docs。
- 補 docs/notes/swe/SA-180.md 2026-12-17 swe-20261573 修正筆記（結果／根因／教訓）。

驗收條件：
- module_lint MODULE-LINT OK（本機驗證，CI 仍為最終判定）。
- cargo check --workspace --tests EXIT=0（僅 oh-my-moda-cli 預先存在警告，無錯誤）。
- cargo test --workspace --no-fail-fast：oh-my-moda-agent 與其餘 crate 全通過；oh-my-moda-cli 的 d018_input_echo、sa201_paste_collapse 為互動式測試，在本機沙盒無終端／moda 端點而超時失敗，屬預先存在環境問題，非 SA-180 缺陷（未動 cli 程式碼）。
- PR 僅含 7 個 SA-180 相關檔，未動 handoff/ 與非本任務 docs。
