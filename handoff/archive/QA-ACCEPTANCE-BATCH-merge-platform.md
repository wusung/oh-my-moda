**Task ID:** QA-ACCEPTANCE-BATCH
**PR:** #148 https://github.com/wusung/oh-my-moda/pull/148
**分支：** QA-ACCEPTANCE-BATCH-swe-20261361
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/QA-ACCEPTANCE-BATCH-swe-20261361
**Head：** 3049ecc6d2f712fd22b6e4c61228f8c06ec5c127
**標題：** 提交積壓驗收文件與需求規格（oh-my-moda/）
**開立：** task_pr.py 2026-12-15 06:17:13（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 緣由
PR #146 merge-guard FAIL（head 13c12ae5）：BASH-LINT FAIL，commit 52f20507 新增 8 個 .sh 驗收腳本（oh-my-moda/tests/acceptance/CC-ALLTOOLS.sh、D-019.sh、SA-060-swe-ommd-regex-defect.sh、SA-060.sh、SA-173.sh 等）；bash_lint.py 逐 commit 檢查 merge-base(main, 分支)..分支，後續 commit 刪檔不消除舊 commit 的 new-file 違規，故三輪重驗皆 FAIL。

## 本次修正
在原分支重建歷史：reset 至基準 393f6cce 後重新 commit（3a7b6fa0），不含任何 .sh 變更；oh-my-moda/tests/acceptance/SA-011.sh 為既往 tracked 檔，保持不動；僅提交驗收文件與需求規格，並補交本次修正筆記。

`git -C /home/ubuntu/Workspace/oh-my-moda-wt/QA-ACCEPTANCE-BATCH-swe-20261361 log --oneline main..HEAD`：
3a7b6fa0 QA-ACCEPTANCE-BATCH: 移除新增的 .sh 驗收腳本，僅提交驗收文件與需求規格（純文件）

## 改了哪些檔與原因
- docs/notes/swe/QA-ACCEPTANCE-BATCH.md：本次修正筆記（退回項目、根因、教訓；與修正同一個 commit）
- handoff/QA-ACCEPTANCE-BATCH-merge-platform.md：PR 紀錄（本次重推覆寫）
- oh-my-moda/docs/acceptance/CC-ALLTOOLS.md、D-019.md、SA-011.md、SA-060.md、SA-060-swe-ommd-regex-defect.md、SA-173.md、SA-206-swe-ommd-task-mismatch-defect.md、SA-248.md、SEC-ommd-env.md：驗收實測報告，對應代碼已合入 main，僅補交驗收文件
- oh-my-moda/docs/requirements/sa/README.md、REQ-250～REQ-259：新增需求規格（SA-256～SA-265），已登入 backlog
- oh-my-moda/docs/requirements/backlog.md：需求狀態索引更新（SA-011 Redo→Deployed）

**純文件：** 是

## 驗收條件
本機 `cargo check --workspace --tests` 與 `cargo test --workspace --no-fail-fast` 全通過；merge-guard 條件：crates/ 與 Cargo.* 無變動（純文件任務，故在 PR 說明註記 `**純文件：** 是`）。

本次不合併、不移除 worktree、不直接執行 gh、不 prompt platform；由推進器開 review tab 審查，merge-guard／CI／review 通過後由 pr-merge.sh 合入 main。

**已合入：** PR #148 419a206b1468ab696aae32e7bef51a19086ff02c（pr_merge.py）

## 封存（lead，2026-12-15）
MERGE-UNKNOWN 裁決：分支 QA-ACCEPTANCE-BATCH-swe-20261361 已合入 main（PR #148，sha 419a206b），本機 main 含該分支程式碼 commit（3a7b6fa0、3049ecc6、419a206b、d702ef9f），無對應本地 worktree，且 QA-ACCEPTANCE-BATCH 不在 backlog.md 中。判定為作廢，移 handoff/archive/，無須續做。
