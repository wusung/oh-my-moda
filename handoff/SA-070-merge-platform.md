**Task ID:** SA-070
**PR:** #161 https://github.com/wusung/oh-my-moda/pull/161
**分支：** SA-070-backlog-exclude
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-070-backlog-exclude
**Head：** cefe72b67b7b19cd1c953829ac8901813e5f0afc
**標題：** backlog: SA-070 延期到下一版（排除，輪數上限）
**開立：** task_pr.py 2026-12-15 10:09:55（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-070（Allowed tools，延期到下一版）
分支：SA-070-backlog-exclude
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-070-backlog-exclude
派工單路徑：handoff/SA-070-round-limit-lead.md（lead 輪數上限裁決）、handoff/SA-070-exclude-pm.md（交 PM 排除）
git log --oneline main..HEAD：
cefe72b6 backlog: SA-070 延期到下一版（排除）
改了哪些檔與原因：
- oh-my-moda/docs/requirements/backlog.md：SA-070 Notes 補寫「v0.7.0 排除：PR #152 退回 4 輪超過輪數上限，CI lint 持續失敗（module_lint 基準），延期到下一版；見 handoff/SA-070-exclude-pm.md」。backlog 狀態保持 Pending。
驗收條件：roles.md lead「裁決要和 backlog 狀態、後續單一致」對照表：延期＝Pending＋Notes，開 <ID>-exclude-pm.md 交 PM 以 release-plan.sh 排除。純文件變更，無程式碼，無需 cargo build／test。
**純文件：** 是

**已合入：** PR #161 4f380dbf7dc733e0605d7a4af99e09a7377000cf（pr_merge.py）
