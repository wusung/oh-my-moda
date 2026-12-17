**Task ID:** SA-180
**PR:** #250 https://github.com/wusung/oh-my-moda/pull/250
**分支：** SA-180-swe-20261556
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261556
**Head：** 48bedeb56199045eef267d02d41301561541f472
**標題：** REQ-180 auto mode 權限分類器乾淨重實作（修正與 main 衝突，PR diff 僅含本任務 7 個實作檔）
**開立：** task_pr.py 2026-12-17 12:07:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-180
分支: SA-180-swe-20261556
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261556
派工單：本輪派工以 worktree 內 AGENTS.md（swe-fix-start.sh，SA-180-swe-20261580）下達；handoff/SA-180-swe-20261580.md 不存在於 main，故未納入 PR diff，僅以 commit 筆記隨 PR 一併提交。

本次修正與原因：
- PR #250 head 93b042e9 與 main 衝突（main 已推進，merge-base 385a7647），GitHub 無法合併；verify-fail 退回原因：衝突。此前亦以「task PR 不得改 handoff/」等由 merge-guard 連續擋下（head 93b042e9 原文：涉及 handoff/SA-083-merge-platform.md、SA-088-merge-platform.md、SA-092-merge-platform.md、SA-093-merge-platform.md，請 git checkout <merge-base> -- handoff/ 還原後重推）。
- 本輪以 `git checkout <merge-base> -- <非任務檔>` 將分支上非本任務異動還原至 merge-base 版本（移除 handoff/SA-180-swe-20261573/1578/1580 等派工單、SA-180-merge-platform.md 舊版等平台紀錄，以及非本任務 cli/docs 檔），再以本地 main（3d3b6d39，已修復 main CI）`git merge main` 對齊主線（不 rebase、不碰 origin/），並把 `git merge main` 帶入的非本任務檔（docs/bootstrap/ommd-watch.md、handoff/PR-267-review.md、docs/notes/swe/SA-250.md、cli agent_prompt.rs 等）逐一還原為 main 版本，使 `git diff main --stat` 僅剩本任務 7 個實作檔與本任務的 PR 紀錄 handoff/SA-180-merge-platform.md。補 2026-12-17 swe-20261588 修正筆記（見 docs/notes/swe/SA-180.md）。
- 範圍：只修本任務的問題；未動非本任務 docs 與 handoff/（與 main 對齊所帶入的版本除外）。

git log --oneline main..HEAD：
48bedeb5 SA-180: 還原 git merge main 帶入的非本任務檔至 main 版本
1b0bfaa6 SA-180: 還原非本任務檔至 main 版本，使 PR diff 僅含本任務 7 個實作檔與 PR 紀錄
428659ae Merge branch 'main' into SA-180-swe-20261556
8e1ca9cc SA-180: 還原非本任務異動，僅保留本任務 7 個實作檔（classifier.rs、classifier/tests.rs、lib.rs、loop_.rs、loop_/tests.rs、docs/notes/swe/SA-180.md、scripts/module-baseline.json）；補 2026-12-17 swe-20261588 修正筆記
93b042e9 SA-180: 對齊 main 並修正 PR #250 與 main 衝突；PR diff 僅含本任務 7 個實作檔；補 2026-12-17 swe-20261580 修正筆記
2b06ecbd SA-180: swe-20261578 修正 PR #250 merge-guard，僅保留本任務 7 個實作檔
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

改了哪些檔與原因：
- oh-my-moda/crates/oh-my-moda-agent/src/classifier.rs / classifier/tests.rs：REQ-180 auto mode 權限分類器乾淨重實作（與上一輪相同，無新異動）
- oh-my-moda/crates/oh-my-moda-agent/src/lib.rs：註冊 pub mod classifier
- oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs / loop_/tests.rs：以 classifier_gate 取代舊分類器邏輯（與上一輪相同，無新異動）
- oh-my-moda/docs/notes/swe/SA-180.md：補 2026-12-17 swe-20261588 修正筆記
- scripts/module-baseline.json：module_lint 基準（與上一輪相同，已下修，無新違規）

驗收條件：
- module_lint MODULE-LINT OK（本機驗證；CI 仍為最終判定）。
- cargo check --workspace --tests EXIT=0（僅 oh-my-moda-cli 預先存在警告，無錯誤）。
- cargo test --workspace --no-fail-fast：oh-my-moda-agent 與其餘 crate 全通過；oh-my-moda-cli d018_input_echo / sa201_paste_collapse 為 PTY 互動測試，本機沙盒無終端而失敗，屬預先存在環境問題，非 SA-180 缺陷（未動 cli 程式碼）；commands::import::tests::build_plan_codex_extracts_model_from_toml 單獨跑 76 passed, 0 failed，屬預先存在 flaky。
- PR 僅含 7 個 SA-180 相關檔（classifier.rs、classifier/tests.rs、lib.rs、loop_.rs、loop_/tests.rs、docs/notes/swe/SA-180.md、scripts/module-baseline.json）與本任務的 PR 紀錄 handoff/SA-180-merge-platform.md，未動非本任務 handoff/ 與 docs。
