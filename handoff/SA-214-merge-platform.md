**Task ID:** SA-214
**PR:** #184 https://github.com/wusung/oh-my-moda/pull/184
**分支：** SA-214-qa-acceptance
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-qa-acceptance
**Head：** 308fc2d97e786dd36f972ca176da1cb1e25bc40e
**標題：** 刪除 SA-214.sh、修正驗收報告、還原 handoff/ 至 main 合流點
**開立：** task_pr.py 2026-12-15 17:02:04（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-214
分支: SA-214-qa-acceptance
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-qa-acceptance
Head: 308fc2d97e786dd36f972ca176da1cb1e25bc40e

git log main..HEAD:
308fc2d9 SA-214: 刪除 tests/acceptance/SA-214.sh，修正驗收報告、還原 handoff/ 至 main 合流點
d8aa6587 驗收實測 SA-214: FAIL（qa）
99d47d0a SA-214: 還原 handoff/ 至 main 合流點，消除 task PR 改 handoff/ 的 merge-guard
81df516a SA-214: 移除 SA-214.sh，驗收指令改寫進驗收報告，還原 handoff/ 至 main 合流點
cde07f5e SA-214: 修正 PR #181 merge-guard FAIL，回退含 SA-214.sh 的 a7cd5838，handoff/ 保持 main 合流點，補寫 swe-20261436 筆記
87ac908b SA-214: 還原 handoff/ 至 main 合流點，移除 task PR 對交接單的異動
aa579a9c SA-214: 重建為單一純文件 commit（移除含 SA-214.sh 新增的舊 commit，消除 bash_lint new-file 違規）

改了哪些檔與原因：
- oh-my-moda/tests/acceptance/SA-214.sh：刪除。新腳本須以 Python 放 scripts/py/；tests/acceptance/ 不新增 .sh（消除 bash_lint new-file 違規）。
- oh-my-moda/docs/acceptance/SA-214.md：驗證指令改寫進驗收報告表格，不參照已刪除的腳本；結尾 QA 實測：FAIL（待 PM 判定）。
- docs/notes/swe/SA-214.md：補 2026-12-15 swe-20261440 筆記（結果／根因／教訓）。
- handoff/、docs/coordination/incidents.md：還原至 main 合流點（task PR 不得改 handoff/；不動他人任務紀錄）。

驗收條件：
部署 bin=ommd @ 0615ce64（~/.local/state/oh-my-moda/deployed.json tasks="D-019 SA-206 SA-212 SA-248"，未含 SA-214），故 scratchpad 未實作：AC-197-01/02/02b/03/03b/06/07/08/09/11 ❌；AC-197-02c ✅；AC-197-04/05/10 ⏭（需假 model script／假 hook／Windows CI）。

**純文件：** 是
