**Task ID:** SA-206-swe-ommd-task-mismatch-defect
**PR:** #165 https://github.com/wusung/oh-my-moda/pull/165
**分支：** SA-206-swe-ommd-task-mismatch-defect-swe-20261405
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261405
**Head：** cfc227f37645cf27a1cb031b30c76992c01bb8b5
**標題：** SA-206 qa 驗收腳本 qa_acceptance_SA206_task_mismatch.py
**開立：** task_pr.py 2026-12-15 11:43:40（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** SA-206-swe-ommd-task-mismatch-defect
**分支：** SA-206-swe-ommd-task-mismatch-defect-swe-20261405
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261405
**派工單：** 推進器巡檢（scripts/py/qa_acceptance_SA206_task_mismatch.py 未追蹤檔案裁決）

## 改了哪些檔與原因
- `scripts/py/qa_acceptance_SA206_task_mismatch.py`（新檔）：SA-206 qa 補測驗收腳本（標準庫，python3 -I）。檢查 session 檔案 task 欄、worktree 內無 SA-204b mismatch 檔案、worktree 狀態乾淨。最後一行輸出 `QA-ACCEPTANCE OK|FAIL <說明>`。

`git log --oneline main..HEAD`：
cfc227f3 SA-206-swe-ommd-task-mismatch-defect: 加入 qa 驗收腳本 qa_acceptance_SA206_task_mismatch.py

## 驗收條件
腳本執行結果（主 tree）：`QA-ACCEPTANCE FAIL session task='SA-076-swe-ommd' 不符（預期 SA-206-swe-ommd）` —— session 檔案 task 欄已更新為 SA-076-swe-ommd，與 SA-206 預期不符，確認 task mismatch defect 仍存在。

## 備註
純新增腳本，位於 scripts/py/（符合 scripts.md 新腳本位置規定），標準庫，python3 -I，不含金鑰或憑證。
