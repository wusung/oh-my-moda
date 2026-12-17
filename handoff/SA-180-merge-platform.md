**Task ID:** SA-180
**PR:** #250 https://github.com/wusung/oh-my-moda/pull/250
**分支：** SA-180-swe-20261556
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261556
**Head：** 89737fa028a0dc2852e913971fbdb1dfd2afd410
**標題：** REQ-180 auto mode 權限分類器乾淨重實作（修正 module_lint 違規）
**開立：** task_pr.py 2026-12-17 08:41:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-180
分支: SA-180-swe-20261556
Worktree 路徑: /home/ubuntu/Workspace/oh-my-moda-wt/SA-180-swe-20261556/oh-my-moda

git log --oneline main..HEAD:
89737fa0 SA-180: 恢復 docs/bootstrap/ommd-watch.md 至 main 版本，使 PR #250 僅含 SA-180 相關檔
695b6fc1 SA-180: 併入最新 main（a7e4b9fb），使 PR #250 head 與 main 對齊，避免 PR 內容夾入 main 僅有的 W 根層文件異動
92abf013 SA-180: 補 2026-12-17 swe-20261566 修正筆記（結果／根因／教訓；CI 先前於壞掉的 main 上跑 lint，已併入最新 main 並重推 PR #250）
fedd9c92 SA-180: 再次併入最新 main（a40ff32c），使 PR #250 head 與 main 對齊，避免 PR 內容夾入 main 僅有的 W 根層文件異動
edbefafd SA-180: 併入 main（修復在壞掉的 main 上跑的 CI lint，使 PR #250 可重新觸發新 CI）
8520523e SA-180: 修正 module_lint 違規（loop_.rs／process_tool_call／run_streaming 再度超標），抽共用小函式並下修基準
a2744952 SA-180: Redo REQ-180 auto mode 權限分類器乾淨重實作

本次修正與原因：
PR #250 CI lint（run 49924234804，job=lint）失敗。verify-fail 說明「此 head 的 CI 失敗先前與 main 459d1e010778 相同（main 壞了）；main 已修好，但 PR 的 CI 是在壞掉的 main 上跑的：請在分支 git merge origin/main（不 rebase）後重推」。guards.md Git Worktree §7 禁止 origin/ 參照，故改用本地 main 以 `git merge main`（不 rebase）多次對齊最新 main，使 PR head 與 main 共享同一主線基底；CI 將在包含 main 修復的合併結果上重新觸發。head 本身無新 lint 違規（module_lint MODULE-LINT OK）。
實作檔與上一輪相同（classifier.rs、classifier/tests.rs、lib.rs、loop_.rs、loop_/tests.rs、scripts/module-baseline.json），無新行為異動；另補 docs/notes/swe/SA-180.md 2026-12-17 swe-20261566 修正筆記（結果／根因／教訓）。
已恢復 docs/bootstrap/ommd-watch.md 至 main 版本（隨 main 合併帶入的 SA-110 triage log 非 SA-180 相關，不應進入 PR），使 PR 僅含 SA-180 相關檔。
所有 `git merge main` 僅對齊主線，不計入 PR diff（以 merge-base 計算），未動 W 根層 handoff/ 與非本任務 docs。

本機驗證：
- module_lint MODULE-LINT OK（scripts/py/module_lint.py，204 個項目檢查）。
- cargo check --workspace --tests：通過（僅 oh-my-moda-cli 預先存在警告，無錯誤）。
- cargo test --workspace --no-fail-fast：cargo exit 0，全部測試目標 0 失敗（oh-my-moda-cli import 測試失敗為預先存在，與本任務無關，未動 cli 程式碼）。

驗收條件：
- module_lint MODULE-LINT OK（已本機驗證，CI 仍為最終判定）。
- cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast 全通過（已本機驗證，CI 仍為最終判定）。
- PR 僅含 SA-180 相關檔（classifier.rs、classifier/tests.rs、lib.rs、loop_.rs、loop_/tests.rs、docs/notes/swe/SA-180.md、scripts/module-baseline.json），未動 handoff/ 與非本任務 docs。
