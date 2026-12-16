**Task ID:** SA-214
**PR:** #184 https://github.com/wusung/oh-my-moda/pull/184
**分支：** SA-214-qa-acceptance
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-qa-acceptance
**Head：** 916ee33c8707fa2aa6ca7a14aa1c7c6a45433b35
**標題：** 驗收實測 SA-214: FAIL（qa）
**開立：** task_pr.py 2026-12-16 15:47:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-214
分支: SA-214-qa-acceptance
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-qa-acceptance
交接單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-214-swe-20261479.md
Head: 916ee33c SA-214: 補寫 swe-20261479 筆記，記錄 PR #184 merge-guard 退回原因與重推條件
git log main..HEAD:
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
- docs/notes/swe/SA-214.md：補寫 `## 2026-12-16 swe-20261479` 節，記錄 PR #184 最後一次退回原因（merge-guard FAIL：crates/ 沒有任何改動，純文件任務需在 PR 說明寫「**純文件：** 是」）、根因與教訓（引用 handoff/SA-214-verify-fail.md 最新段）。
- Rust 原始碼未動（本輪無 crates/ 變更）；本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 皆全過（62 套，0 失敗）。

驗收條件：
部署 bin=ommd @ 0615ce64（~/.local/state/oh-my-moda/deployed.json tasks="D-019 SA-206 SA-212 SA-248"，未含 SA-214），故 scratchpad 未實作：
AC-197-01/02/02b/03/03b/06/07/08/09/11 ❌；AC-197-02c ✅；AC-197-04/05/10 ⏭（需假 model script／假 hook／Windows CI）。
詳見 oh-my-moda/docs/acceptance/SA-214.md。

**純文件：** 是
