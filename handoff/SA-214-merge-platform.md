**Task ID:** SA-214
**PR:** #184 https://github.com/wusung/oh-my-moda/pull/184
**分支：** SA-214-qa-acceptance
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-qa-acceptance
**Head：** 384a0136073bc5c6f70e349af0e177860ea63352
**標題：** 驗收實測 SA-214：修正 handoff/ 與 main 差異，待重驗
**開立：** task_pr.py 2026-12-16 18:48:02（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-214
分支: SA-214-qa-acceptance
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-qa-acceptance
交接單路徑: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-214-swe-20261501.md
Head: 384a0136 SA-214: 還原合併 main 帶入的非本任務異動（ommd-watch/SA-085 等），保持 PR 僅異動 SA-214 筆記
git log main..HEAD:
384a0136 SA-214: 還原合併 main 帶入的非本任務異動（ommd-watch/SA-085 等），保持 PR 僅異動 SA-214 筆記
1b9b300b Merge branch 'main' into SA-214-qa-acceptance
a2c5239d SA-214: 補寫 swe-20261501 筆記，記錄 PR #184 merge-guard 退回根因與合併 main 修正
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
- docs/notes/swe/SA-214.md：補寫 `## 2026-12-16 swe-20261501` 節（結果／根因／教訓，引用 handoff/SA-214-verify-fail.md 最新段）。
- 合併 main（2528d992、1b9b300b）：分支先前落後 main 1065 個 commit，PR #184 遠端顯示 CONFLICTING；合併後所有異動過的 handoff/ 檔（PR-150-review.md、PR-163-done-platform.md、PR-198/199/200/201-done-platform.md、SA-214-* 等）已以 `git checkout main -- <檔>` 與 main blob 相同，消除 task_guard「task PR 不得改 handoff/」FAIL；oh-my-moda/docs/acceptance/SA-214.md 亦還原至 main 版本；合併帶入的非本任務異動（ommd-watch/SA-085 等）已再次還原至 main。
- crates/：與 main 相同（無淨改動），不觸發 task_guard 規則 3 大量刪除門檻。
- 本次修正只解決退回檔所列本任務問題；不新增 .sh、不改其他任務 handoff/ 內容；Rust 原始碼未動。
- 驗證：本機 `cargo check --workspace --tests` 完成（無錯誤，僅既有警告）；`cargo test --workspace --no-fail-fast` 全綠（0 失敗）。
**大量刪除：** SA-214 分支既有更動刪除已棄用的 plugin 子命令與相關測試（fork_session.rs、commands/plugin/*.rs 等），不涉及覆蓋主幹其他任務程式碼。

驗收條件：
部署 bin=ommd @ 0615ce64（~/.local/state/oh-my-moda/deployed.json tasks="D-019 SA-206 SA-212 SA-248"，未含 SA-214），故 scratchpad 未實作：
AC-197-01/02/02b/03/03b/06/07/08/09/11 ❌；AC-197-02c ✅；AC-197-04/05/10 ⏭（需假 model script／假 hook／Windows CI）。
詳見 oh-my-moda/docs/acceptance/SA-214.md。

**純文件：** 是
