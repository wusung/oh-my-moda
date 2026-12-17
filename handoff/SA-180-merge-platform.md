**Task ID:** SA-180
**PR:** #250 https://github.com/wusung/oh-my-moda/pull/250
**分支：** SA-180-swe-20261556
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261556
**Head：** 3b9e1d589679c03f430dc0375f3a4a09c9d4eedd
**標題：** REQ-180 auto mode 權限分類器乾淨重實作（修正 module_lint 違規）
**開立：** task_pr.py 2026-12-17 09:15:59（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-180
分支: SA-180-swe-20261556
Worktree 路徑: /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261556/oh-my-moda

git log --oneline main..HEAD:
3b9e1d58 SA-180: 修正 PR #250 與 main 的衝突（合入 main 後 docs/bootstrap/ommd-watch.md 取主線版本，SA-110 triage log 不進 PR diff），僅保留 SA-180 實作檔；下修 module_lint baseline；補 2026-12-17 swe-20261571 修正筆記

本次修正與原因：
- PR #250 與 main 衝突（head 89737fa0）：在本 worktree 執行 `git merge main`（不 rebase、不碰 origin/，符合 guards.md Git Worktree §7），主線 385a7647 已修復 main CI。docs/bootstrap/ommd-watch.md 衝突取 main 版本，使隨主線帶入的 SA-110 triage log 不進入 PR diff。
- 移除先前輪次夾入的非本任務 handoff/ 與 SA-078 文件異動（docs/qa/SA-078.md、docs/test-reports/SA-078.md、handoff/PR-253-done-platform.md、handoff/PR-258-review.md、handoff/SA-078-merge-platform.md、handoff/SA-083-swe-20261572.md、handoff/SA-085-merge-platform.md 已還原為 main 版本），使 PR diff 僅含 SA-180 實作檔。
- 下修 scripts/module-baseline.json（loop_.rs 1370→1369、settings.rs 1531→1529、process_tool_call 128→127、interactive_loop 277→266，移除已符合 forward_subagent），無新違規、無基準上調，module_lint MODULE-LINT OK。
- 補 docs/notes/swe/SA-180.md 2026-12-17 swe-20261571 修正筆記（結果／根因／教訓）。

實作檔（與上一輪相同，無新行為異動）：classifier.rs、classifier/tests.rs、lib.rs、loop_.rs、loop_/tests.rs、docs/notes/swe/SA-180.md、scripts/module-baseline.json。未動 handoff/ 非本任務內容、cli 程式碼與非本任務 docs。

驗收條件：
- module_lint MODULE-LINT OK（本機驗證，CI 仍為最終判定）。
- cargo check --workspace --tests EXIT=0（僅 oh-my-moda-cli 預先存在警告，無錯誤）。
- cargo test --workspace --no-fail-fast：oh-my-moda-agent 與其餘 crate 全通過；--bin ommd 出現 commands::import::tests::build_plan_codex_extracts_model_from_toml 單一 flaky 失敗（單獨跑 76 passed, 0 failed；cli 預先存在 flaky，未動 cli 程式碼，非 SA-180 缺陷）。
- PR 僅含 SA-180 相關檔（classifier.rs、classifier/tests.rs、lib.rs、loop_.rs、loop_/tests.rs、docs/notes/swe/SA-180.md、scripts/module-baseline.json），未動 handoff/ 與非本任務 docs。
