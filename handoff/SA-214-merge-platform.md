**Task ID:** SA-214
**PR:** #181 https://github.com/wusung/oh-my-moda/pull/181
**分支：** SA-214-qa-acceptance
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-qa-acceptance
**Head：** 87ac908b013a60ae200f91c20b202a1e545cc4d4
**標題：** 驗收實測 SA-214: FAIL（qa）
**開立：** task_pr.py 2026-12-15 16:00:35（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-214
分支: SA-214-qa-acceptance
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-qa-acceptance
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-214-swe-20261434.md
驗收條件: 見 handoff/SA-214-merge-platform.md；deployed bin=ommd @ 0615ce64，tasks="D-019 SA-206 SA-212 SA-248"，未含 SA-214，故 scratchpad 未實作：AC-197-01/02/02b/03/03b/06/07/08/09/11 ❌；AC-197-02c ✅；AC-197-04/05/10 ⏭（需假 model script／假 hook／Windows CI）。QA 實測：FAIL（待 PM 判定）。

git log main..HEAD:
87ac908b SA-214: 還原 handoff/ 至 main 合流點，移除 task PR 對交接單的異動
aa579a9c SA-214: 重建為單一純文件 commit（移除含 SA-214.sh 新增的舊 commit，消除 bash_lint new-file 違規）

改了哪些檔與原因：
- handoff/：逐檔還原 aa579a9c 的 10 檔異動至 51757769（merge-base）。merge-guard 禁止 task PR 異動交接單；交接單只在主 tree 維護，經 PR 帶入會讓本機 main 無法同步（SA-214-verify-fail.md PR #181 段）。
- docs/notes/swe/SA-214.md：補 2026-12-15 swe-20261434 筆記（結果／根因／教訓），與修正同一個 commit。
- oh-my-moda/docs/acceptance/SA-214.md：保留 PR #180 重建內容（SA-214 驗收實測報告；分支歷史無 .sh 新增）。

本機驗證：cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast（--offline）皆通過；python3 -I scripts/py/bash_lint.py main HEAD -> BASH-LINT OK 1；未動 crates/ 任何原始碼。

**純文件：** 是
