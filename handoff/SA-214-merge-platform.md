**Task ID:** SA-214
**PR:** #181 https://github.com/wusung/oh-my-moda/pull/181
**分支：** SA-214-qa-acceptance
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-qa-acceptance
**Head：** aa579a9cf4616fc958b35b5103d1ef159998febd
**標題：** 驗收實測 SA-214: FAIL（qa）
**開立：** task_pr.py 2026-12-15 15:49:21（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-214
分支: SA-214-qa-acceptance
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-qa-acceptance
派工單: /home/ubuntu/Workspace/oh-my-moda/handoff/SA-214-swe-20261433.md
驗收條件: 見 handoff/SA-214-merge-platform.md；deployed bin=ommd @ 0615ce64，tasks="D-019 SA-206 SA-212 SA-248"，未含 SA-214，故 scratchpad 未實作：AC-197-01/02/02b/03/03b/06/07/08/09/11 ❌；AC-197-02c ✅；AC-197-04/05/10 ⏭（需假 model script／假 hook／Windows CI）。QA 實測：FAIL（待 PM 判定）。
git log main..HEAD:
aa579a9c SA-214: 重建為單一純文件 commit（移除含 SA-214.sh 新增的舊 commit，消除 bash_lint new-file 違規）

改了哪些檔與原因：
- 移除 oh-my-moda/tests/acceptance/SA-214.sh 於分支歷史：merge-guard BASH-LINT FAIL new-file，scripts.md 規定新腳本須為 Python 放 scripts/py/；本任務為純文件，不新增腳本（重建後 main..HEAD 僅一個 commit，無任何 .sh 新增）。
- oh-my-moda/docs/acceptance/SA-214.md：新增 SA-214 驗收實測報告（移除對已刪除 .sh 腳本的參照），結尾 QA 實測：FAIL（待 PM 判定）。
- docs/notes/swe/SA-214.md：補 2026-12-15 swe-20261433 筆記（結果／根因／教訓）。
- handoff/：承 PR #180 原有平台記錄變動（SA-214-merge-platform.md、SA-214-verify-fail.md 等），內容其餘不動。

本機驗證：cargo check --workspace --tests 與 cargo test --workspace --no-fail-fast（--offline）皆通過；python3 -I scripts/py/bash_lint.py main HEAD -> BASH-LINT OK 1；未動 crates/ 任何原始碼。

**純文件：** 是
