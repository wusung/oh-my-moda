**Task ID:** SA-048
**PR:** #158 https://github.com/wusung/oh-my-moda/pull/158
**分支：** SA-048-backlog-status-correction
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/done-audit-backlog-swe-20261390
**Head：** 64b7bf0b7cbe512e6d551337ab9392e14ee0773c
**標題：** backlog: SA-048、SA-216 改回 In Progress（每日 Done 稽核裁決）
**開立：** task_pr.py 2026-12-15 09:37:56（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-048（同次亦更正 SA-216）
分支：SA-048-backlog-status-correction
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/done-audit-backlog-swe-20261390
派工單路徑：coordinator 每日 Done 稽核後續（無專屬 swe 派工單；backlog 狀態更正）
git log --oneline main..HEAD：
64b7bf0b backlog: SA-048、SA-216 改回 In Progress（每日 Done 稽核裁決）
改了哪些檔與原因：
- oh-my-moda/docs/requirements/backlog.md：SA-048（Remote control prefix）與 SA-216（Include partial messages）之 Status 欄從 Done 改為 In Progress。依 done-audit 每日稽核，兩項尚未完成 PM 重新驗收，故改回 In Progress，等 PM 依各自 REQ 重新驗收通過後再標 Done。
驗收條件：純文件狀態更正，無程式碼變更，無需 cargo build／test；以 docs/ 內容一致性為準。
**純文件：** 是

**已合入：** PR #158 68451507967090a421bc0abf55d0750ad50482fc（pr_merge.py）

## 封存（lead，2026-12-15）
MERGE-UNKNOWN 裁決：分支 SA-048-backlog-status-correction 已合入 main（PR #158，sha 68451507），本機 main 含該分支程式碼 commit（68451507、64b7bf0b、c229854e、49a7f5e1、c93e7c39），無對應本地 worktree（僅 remotes/origin/SA-048-backlog-status-correction），改動為純文件變更（docs/requirements/backlog.md 狀態更正）。SA-048 在 backlog.md 中（狀態 In Progress）。判定為作廢，移 handoff/archive/，無須續做。
