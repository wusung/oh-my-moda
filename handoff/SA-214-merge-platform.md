**Task ID:** SA-214
**PR:** #180 https://github.com/wusung/oh-my-moda/pull/180
**分支：** SA-214-qa-acceptance
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-qa-acceptance
**Head：** 4135477ec0867e7b4990a6fccdfe83cf8c389a92
**標題：** 驗收實測 SA-214: FAIL（qa）
**開立：** task_pr.py 2026-12-15 15:35:22（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-214
分支: SA-214-qa-acceptance
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-214-qa-acceptance
Head: 4135477e 驗收實測 SA-214: FAIL（qa）
git log main..HEAD:
4135477e 驗收實測 SA-214: FAIL（qa）

改了哪些檔與原因：
- oh-my-moda/tests/acceptance/SA-214.sh：新增 SA-214（scratchpad directory，REQ-197）驗收腳本，在沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261215-123255 以 moda_env.py 真實執行。
- oh-my-moda/docs/acceptance/SA-214.md：新增 SA-214 驗收實測報告，結尾 QA 實測：FAIL（待 PM 判定）。

驗收條件：
部署 bin=ommd @ 0615ce64（~/.local/state/oh-my-moda/deployed.json tasks="D-019 SA-206 SA-212 SA-248"，未含 SA-214），故 scratchpad 未實作：
AC-197-01/02/02b/03/03b/06/07/08/09/11 ❌；AC-197-02c ✅；AC-197-04/05/10 ⏭（需假 model script／假 hook／Windows CI）。

**純文件：** 是
