**Task ID:** D-020
**PR:** #156 https://github.com/wusung/oh-my-moda/pull/156
**分支：** D-020-swe-20261387
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-020-swe-20261387
**Head：** 96e2b1691d6c4e9a8dc45c550cf2fc323259154c
**標題：** 互動模式非法 UTF-8 輸入不終止 session（修正與 main 衝突及 CI lint 失敗）
**開立：** task_pr.py 2026-12-15 10:45:50（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-020
**分支:** D-020-swe-20261387
**worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-020-swe-20261387
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/D-020-swe-20261397.md
**git log --oneline main..HEAD:**
96e2b169 D-020: 合入 main 解決 PR #156 衝突，降回 module baseline 並補筆記
c7818537 Merge branch 'main' into D-020-swe-20261387
18d43fe9 D-020: 合入 main 解決 PR 與 main 衝突
94bd91f1 D-020: 互動模式非法 UTF-8 輸入不終止 session
**改了哪些檔與原因:**
- scripts/module-baseline.json：interactive_loop 基準 311→298，修復 CI lint（module_lint.py --base 判定基準調高 FAIL；基準不得高於 main）
- docs/notes/swe/D-020.md：新增 2026-12-15 swe-20261397 修正筆記（結果／根因／教訓）
- 其餘為 `git merge main` 解決 PR 與 main 衝突所帶入的 main 分支變更（handoff/、backlog 等）
**本次修正與原因:** PR #156 與 main 衝突（head 94bd91f1；D-020-verify-fail.md「退回原因：衝突」）且 CI lint 失敗（run 49444079734 job=lint）；在 worktree 內 `git merge main` 解決衝突，降回 module baseline，再重推同一張 PR。
**驗收條件:**
- cargo check --workspace --tests 通過（本機已驗證，exit 0）
- cargo test --workspace --no-fail-fast 全部通過（本機已驗證，exit 0）
- python3 -I scripts/py/module_lint.py --base main 通過（本機已驗證，MODULE-LINT OK）
- 非法 UTF-8 輸入不導致 session 終止，以錯誤提示繼續（D-020 既有行為，本次未改動 interactive.rs 與 line_input.rs 邏輯）

**已合入：** PR #156 950d264b58d1ce7642a42641227ebada55d07750（pr_merge.py）
