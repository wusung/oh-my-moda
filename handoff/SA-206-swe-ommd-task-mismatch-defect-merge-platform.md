**Task ID:** SA-206-swe-ommd-task-mismatch-defect
**PR:** #165 https://github.com/wusung/oh-my-moda/pull/165
**分支：** SA-206-swe-ommd-task-mismatch-defect-swe-20261405
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261405
**Head：** 9ba69d13c82538b0fc10cd9a6842e0cf5746d2c5
**標題：** SA-206 qa 驗收腳本 qa_acceptance_SA206_task_mismatch.py
**開立：** task_pr.py 2026-12-15 12:02:28（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-206-swe-ommd-task-mismatch-defect
**分支：** SA-206-swe-ommd-task-mismatch-defect-swe-20261405
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261405
**派工單：** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-ommd-task-mismatch-defect-swe-20261408.md（swe-20261408，接手 PR #165 修正；PR 保持開著，重推後同一張 PR 更新）

**純文件：** 是

## 改了哪些檔與原因
- `docs/notes/swe/SA-206-swe-ommd-task-mismatch-defect.md`（新檔）：swe-20261408 修正筆記，記錄退回項目、根因與教訓。
- `scripts/py/qa_acceptance_SA206_task_mismatch.py`（cfc227f3，本輪未動）：SA-206 qa 驗收腳本，標準庫，python3 -I，位於 scripts/py/。

`git log --oneline main..HEAD`：
9ba69d13 SA-206-swe-ommd-task-mismatch-defect: swe-20261408 寫入修正筆記，PR 說明將標註純文件任務
5391ef00 merge main into SA-206-swe-ommd-task-mismatch-defect-swe-20261405
cfc227f3 SA-206-swe-ommd-task-mismatch-defect: 加入 qa 驗收腳本 qa_acceptance_SA206_task_mismatch.py

## 驗收條件
腳本執行結果（主 tree）：`QA-ACCEPTANCE FAIL session task='SA-076-swe-ommd` 不符（預期 SA-206-swe-ommd）` —— 已以 python3 -I 實測確認，session 檔案 task 欄為 SA-076-swe-ommd，與 SA-206 預期不符，確認 task mismatch defect 仍存在；worktree 內無 SA-204b mismatch 檔案，worktree 狀態乾淨。
本輪本地驗證：`cargo check --workspace --tests` 通過；`cargo test --workspace --no-fail-fast` 全部通過（0 failed）。

## 備註
純文件任務：crates/ 與 Cargo.* 無異動，故依 task_guard 在 PR 說明標註 `**純文件：** 是`。不含金鑰或憑證。

**已合入：** PR #165 73f463cc76af0101863e5fd115835fc8de303209（pr_merge.py）
