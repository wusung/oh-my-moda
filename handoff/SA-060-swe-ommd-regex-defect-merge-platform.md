**Task ID:** SA-060-swe-ommd-regex-defect
**PR:** #185 https://github.com/wusung/oh-my-moda/pull/185
**分支：** SA-060-swe-ommd-regex-defect-qa
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-regex-defect-qa
**Head：** 195640adb9a2022304d7eed546e1aca437d6eb34
**標題：** 驗收實測 SA-060-swe-ommd-regex-defect: PASS（qa）
**開立：** task_pr.py 2026-12-15 17:15:30（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: SA-060-swe-ommd-regex-defect
分支: SA-060-swe-ommd-regex-defect-qa
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd-regex-defect-qa
Head: 195640ad 驗收實測 SA-060-swe-ommd-regex-defect: PASS（qa）
git log main..HEAD:
195640ad 驗收實測 SA-060-swe-ommd-regex-defect: PASS（qa）

改了哪些檔與原因：
- oh-my-moda/tests/acceptance/SA-060-swe-ommd-regex-defect.sh：新增 SA-060-swe-ommd-regex-defect 驗收腳本，在沙盒 /home/ubuntu/Workspace/ommd-sandbox/20261215-171228 以 moda_env.py 真實執行，全部 PASS/SKIP。
- oh-my-moda/docs/acceptance/SA-060-swe-ommd-regex-defect.md：末尾追加 ## 重驗 段，結尾 QA 實測：PASS（待 PM 判定）。

驗收條件：
- 條件 1：程式碼已修改並 commit（訊息含 Task ID SA-060-swe-ommd-regex-defect，SHA 700b49c5）✅
- 條件 2：以 task_pr.py 開 task PR，寫 PR 紀錄 handoff/SA-060-swe-ommd-regex-defect-merge-platform.md ✅
- 條件 3：未在本機編譯；不合併、不寫測試報告／QA、不移除 worktree ⏭
- 條件 4：--（空條件）⏭

**純文件：** 是
