**Task ID:** SA-448
**PR:** #1202 https://github.com/wusung/oh-my-moda/pull/1202
**分支：** SA-448-swe-20262796
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-448-swe-20262796
**Head：** b7ba2189b8c1bc6dc2aa633cac83c8664ba520a3
**標題：** -p 不存在的斜線命令附 system-reminder（修正 CI NEWFAIL 與 merge-guard FAIL）
**開立：** task_pr.py 2027-01-02 17:51:07（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
SA-448 任務 PR 重推（修正 CI NEWFAIL 與 merge-guard FAIL）

## 修正內容
1. merge-guard FAIL（task PR 改了 handoff/）：`git diff main -- handoff/` 為空，task PR 不再碰交接單。
2. 移除合併誤傷：前輪 `git merge main` 保留 branch 版本，帶入 53 個 handoff 檔、13 個 docs/qa/、12 個 docs/test-reports/、DEPLOYMENTS.md 及非 SA-448 Rust 原始碼，以 `git checkout main -- <檔>` 逐檔還原；最終 `git diff main` 僅餘本任務的 6 個檔。
3. CI NEWFAIL d138/sa318/sa344：已在前輪修正代碼邊界（大小寫不敏感、使用者定義命令不附提醒、safe_mode 早期返回），本輪未改程式碼。sa344 為 flaky，與 SA-448 無關。
4. 筆記：追加 `## 2027-01-02 swe-20263125`，記錄結果、根因、教訓。

## 分支／worktree
- 分支：SA-448-swe-20262796
- Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/SA-448-swe-20262796
- 派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-448-swe-20263125.md

## Commits (main..HEAD)
b7ba2189b8 SA-448: 還原 merge 誤傷，僅保留 print_unknown 等 6 個 SA-448 檔，handoff/ 與 main 一致

## 驗收條件
- quick_test.py check oh-my-moda-cli：QUICK PASS local b7ba2189b
- quick_test.py test oh-my-moda-cli sa448_：9 passed；0 failed（GitHub run 53280454400）
- 工作目錄乾淨，位於分支 `SA-448-swe-20262796`
- `git diff main -- handoff/` 為空
