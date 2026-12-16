**Task ID:** SA-214
**PR:** #184 https://github.com/wusung/oh-my-moda/pull/184
**分支：** SA-214-qa-acceptance
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-qa-acceptance
**Head：** ff25a5e4847ba37cd5700986b2203bf9ee2d0d62
**標題：** 修正 handoff/ 與 docs/bootstrap/ommd-watch.md 還原至 main 合流點，僅保留 SA-214 swe 筆記並補本輪筆記
**開立：** task_pr.py 2026-12-16 19:07:01（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-214
分支: SA-214-qa-acceptance
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-qa-acceptance
交接單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-214-swe-20261505.md
Head: ff25a5e4
git log main..HEAD:
ff25a5e4 SA-214: 還原 handoff/ 與 docs/bootstrap/ommd-watch.md 至 main 合流點，僅保留 SA-214 swe 筆記並補本輪（swe-20261505）筆記
384a0136 SA-214: 還原合併 main 帶入的非本任務異動（ommd-watch/SA-085 等），保持 PR 僅異動 SA-214 筆記
7be97630 SA-214: 還原 docs/bootstrap/ommd-watch.md 至 main 版本，移除合併 main 帶入的非本任務日誌，保持 PR 僅異動 SA-214 筆記
1b9b300b Merge branch 'main' into SA-214-qa-acceptance
a2c5239d SA-214: 補寫 swe-20261501 筆記，記錄 PR #184 merge-guard 退回根因與合併 main 修正 -- docs/notes/swe/SA-214.md
2528d992 SA-214: 合併 main 至分支 SA-214-qa-acceptance，解消 PR #184 與 main 的衝突；handoff/ 與 docs/acceptance/SA-214.md 還原至 main 合流點，僅保留本任務的 swe 筆記
916ee33c SA-214: 補寫 swe-20261479 筆記，記錄 PR #184 merge-guard 退回原因與重推條件
ea369b16 SA-214: 還原 handoff/ 至 main 合流點，消除 task PR 對交接單的異動
5017c18f SA-214: 補寫 swe-20261477 筆記，確認 handoff/ 與 main 無差異
308fc2d9 SA-214: 刪除 tests/acceptance/SA-214.sh，修正驗收報告不參照已刪除腳本，還原 handoff/ 至 main 合流點
d8aa6587 驗收實測 SA-214: FAIL（qa）
99d47d0a SA-214: 還原 handoff/ 至 main 合流點，消除 task PR 改 handoff/ 的 merge-guard
81df516a SA-214: 移除 SA-214.sh，驗收指令改寫進驗收報告，還原 handoff/ 至 main 合流點
cde07f5e SA-214: 修正 PR #181 merge-guard FAIL，回退含 SA-214.sh 的 a7cd5838，handoff/ 保持 main 合流點，補寫 swe-20261436 筆記
87ac908b SA-214: 還原 handoff/ 至 main 合流點，移除 task PR 對交接單的異動
aa579a9c SA-214: 重建為單一純文件 commit（移除含 SA-214.sh 新增的舊 commit，消除 bash_lint new-file 違規）

改了哪些檔與原因：
- docs/notes/swe/SA-214.md：補寫 `## 2026-12-16 swe-20261505` 節（結果／根因／教訓，引用 handoff/SA-214-verify-fail.md 原文：merge-guard「task PR 不得改 handoff/」）。
- handoff/（15 檔）與 docs/bootstrap/ommd-watch.md：以 `git checkout main -- <檔>` 逐檔還原至 main 合流點，與 main blob 相同；本次 commit 僅剩 docs/notes/swe/SA-214.md 為本任務異動（`git diff main --stat` 單一檔案）。
- crates/：與 main 相同，無 Rust 程式碼異動；tests/acceptance/SA-214.sh 與 main 相同，不新增 .sh。
驗收條件：
部署 bin=ommd @ 0615ce64（~/.local/state/oh-my-moda/deployed.json tasks="D-019 SA-206 SA-212 SA-248"，未含 SA-214），故 scratchpad 未實作：
AC-197-01/02/02b/03/03b/06/07/08/09/11 ❌；AC-197-02c ✅；AC-197-04/05/10 ⏭（需假 model script／假 hook／Windows CI）。
詳見 oh-my-moda/docs/acceptance/SA-214.md。
本機驗證：`cargo check --workspace --tests` 完成，無錯誤（僅既有警告）；`cargo test --workspace --no-fail-fast` 全綠（0 失敗）。
**純文件：** 是
