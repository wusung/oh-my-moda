**Task ID:** QA-ACCEPTANCE-BATCH
**PR:** #146 https://github.com/wusung/oh-my-moda/pull/146
**分支：** QA-ACCEPTANCE-BATCH-swe-20261361
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/QA-ACCEPTANCE-BATCH-swe-20261361
**Head：** c1d2efab31741e57d6f939bb5a6a458675983898
**標題：** 提交積壓驗收文件與需求規格（oh-my-moda/）
**開立：** task_pr.py 2026-12-15 05:25:29（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** QA-ACCEPTANCE-BATCH
**分支:** QA-ACCEPTANCE-BATCH-swe-20261361
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/QA-ACCEPTANCE-BATCH-swe-20261361
**Head:** 52f20507

## 緣由
主 working tree 累積超過 30 分鐘的未追蹤／未提交檔案（oh-my-moda/ 下的驗收文件與需求規格），Git Worktree §7 禁止主 tree 直接 commit oh-my-moda/，故經 worktree＋task_pr.py 統一 commit 並開 task PR。

## 改了哪些檔與原因
- docs/acceptance/*.md：SA-011、CC-ALLTOOLS、D-019、SA-060-swe-ommd-regex-defect、SA-060、SA-173、SA-206-swe-ommd-task-mismatch-defect、SA-248、SEC-ommd-env（驗收實測報告，各已有對應 merge-platform.md，代碼已合入 main，僅補交驗收文件）
- tests/acceptance/*.sh：SA-011、CC-ALLTOOLS、D-019、SA-060-swe-ommd-regex-defect、SA-060、SA-173、SA-206-swe-ommd-task-mismatch-defect、SA-248、SEC-ommd-env（驗收腳本）
- docs/requirements/sa/REQ-250～REQ-259：新增需求規格（SA-256～SA-265，已登入 backlog）
- docs/requirements/sa/README.md：需求索引更新

## 驗收
各驗收檔對應任務的代碼已合入 main（見 handoff/*-merge-platform.md），此處僅補提交驗收文件本身，無新代碼變更，無需 cargo check／cargo test。

本次不合併、不移除 worktree（由推進器開 review tab 審查，pr-merge.sh 合入 main）。
