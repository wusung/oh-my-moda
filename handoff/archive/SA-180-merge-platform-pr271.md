**Task ID:** SA-180
**PR:** #271 https://github.com/wusung/oh-my-moda/pull/271
**分支：** SA-180-swe-20261441
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261441
**Head：** 599d52802eeebc318af0c7bdab95ea283fa6d5bc
**標題：** SA-180: 任務分支僅保留本任務實作檔與筆記，非本任務 handoff/ 與 docs 已還原 main 版本；修正 summarize_args 多位元組截斷可能 panic
**開立：** task_pr.py 2026-12-17 17:17:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-180
分支: SA-180-swe-20261441
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261441
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-swe-20261601.md
失敗檔: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-180-verify-fail.md

本次修正與原因：
- PR #271 反复被 merge-guard 與 review agent FAIL，原因皆為任務分支夾雜非本任務異動：handoff/（SA-180-merge-platform.md、SA-180-round-limit-lead.md、SA-180-verify-fail.md、SA-180-swe-20261601.md、PR-271-review.md 刪除）與 docs/bootstrap/ommd-watch.md、docs/qa/SA-180.md（刪除），違反「task PR 不得改 handoff/」與驗收條件「PR 僅含本任務實作檔＋筆記、未動非本任務 handoff/ 與 docs」。本輪以 `git merge main` 對齊主線，非本任務 handoff/ 與 docs 取 main 版本，使 `git diff main --stat` 僅剩 10 個本任務允許檔（8 個 crates/ 實作檔＋scripts/module-baseline.json＋docs/notes/swe/SA-180.md）。
- 修正 classifier.rs `summarize_args` 多位元組輸入以位元組切片截斷可能在字元邊界 panic（FR-180-06，實作檔內缺陷）。--debug-file、CLAUDE_CODE_AUTO_MODE_MODEL、/status 分類器顯示、--help／docs 記載、互動模式 denyInsteadOfPrompting 等跨 cli/settings 欠缺，已於 docs/notes/swe/SA-180.md 歸檔為待 lead／PM 裁決，不在此 PR 擴大實作範圍。

git log --oneline main..HEAD：

599d5280 SA-180: docs/bootstrap/ommd-watch.md 取 main 版本，主線追加的 SA-123 運行日誌不進 PR diff
9c6da9ee SA-180: 任務分支僅保留本任務實作檔與筆記，非本任務 handoff/ 與 docs 已以 main 版本還原；修正 classifier summarize_args 多位元組輸入以位元組切片截斷可能在字元邊界 panic（FR-180-06）
b603ce75 SA-180: 合併 main 對齊主線，非本任務 handoff/ 與 docs 取 main 版本
656b81fb SA-180: 還原非本任務 handoff/docs 差異，使 PR #271 diff 僅含本任務實作檔與筆記
053487f8 SA-180: 同步最新 main（非本任務 docs 取 main 版本，不進 PR diff）
44065405 SA-180: 修正 PR #271 與 main 衝突，僅保留本任務實作檔與筆記
cf7a08e6 SA-180: 合併 main 解決 PR #271 分支衝突
30ac1678 SA-180: 重推 PR #271 僅含本任務允許檔，移除非本任務 handoff/docs 差異
c7e618f3 SA-180: 還原非本任務 handoff/ 與 docs 異動，使 PR #271 diff 僅含本任務允許檔；補 swe-20261596 筆記
2583f8db SA-180: 移除 PR 紀錄檔與非本任務 handoff/docs 異動，使分支 vs main 僅含 9 個 crates/ 允許檔
5605ee5b SA-180: 重置分支至 main 僅保留本任務允許檔（classifier_gate、settings_classifier_model 等）並補編譯缺失的 mod 註冊

驗收條件：
- git diff main 僅含本任務允許檔＋本任務筆記，未動非本任務 handoff/ 與 docs
- module_lint MODULE-LINT OK（exit 0，無新違規、無基準上調；baseline 僅下修 main 合併帶入的檔案/函式縮小）
- cargo check --workspace --tests EXIT=0（僅 oh-my-moda-cli 預先存在警告）
- cargo test --workspace --no-fail-fast 全通過（預先存在環境問題的 cli 互動測試除外）
