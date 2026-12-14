**Task ID:** SA-206-swe-ommd-task-mismatch-defect（PR 檢查沒過，修正）
**From:** 推進器（swe-fix-start.sh，自動）
**To:** swe-20261293
**Background:** SA-206-swe-ommd-task-mismatch-defect 的 task PR 檢查沒過（merge-guard／CI／review，合入 main 前擋下）：/home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-ommd-task-mismatch-defect-verify-fail.md。原 dev-N 交接後已關 tab，由你接手修正；PR 保持開著，重推後同一張 PR 更新、重新 review。
**分支／worktree（沿用，不另開）：** SA-206-swe-ommd-task-mismatch-defect-swe-20261291 ／ /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261291
**需求釐清結論（PM，有則以此為準）：** （無：失敗分類為實作缺陷，依退回檔修正）
**範圍規則：** 只修本任務的問題；退回檔或驗收檔註明「屬其他任務／阻塞於其他 REQ／等其他任務部署後補驗」的條件**不實作**，在 PR 說明逐條說明未做的原因。
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. Read /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-ommd-task-mismatch-defect-verify-fail.md，找出失敗項目與建議修正點；Read PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-ommd-task-mismatch-defect-merge-platform.md 的驗收條件。
3. 在 /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261291 修正（用 Edit／Write 工具改 /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261291 底下的絕對路徑，先 Read 再 Edit）；不在本機編譯（cargo 閘門擋 build／check／test，一律由 GitHub Actions 判定），改完直接 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261291 commit -m "SA-206-swe-ommd-task-mismatch-defect: <修正說明>" -- <檔案…>`。
4. 重推：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open SA-206-swe-ommd-task-mismatch-defect --body-file - <<'EOF'` …PR 說明… `EOF`（Task ID、分支 SA-206-swe-ommd-task-mismatch-defect-swe-20261291、worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261291、本次修正與原因、`git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261291 log --oneline main..HEAD`、驗收條件；不帶 --body-file 則沿用原說明），看最後一行 TASKPR OPEN（腳本推分支、更新同一張 PR、改寫 PR 紀錄 /home/ubuntu/Workspace/oh-my-moda/handoff/SA-206-swe-ommd-task-mismatch-defect-merge-platform.md）。與 main 衝突：先 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-206-swe-ommd-task-mismatch-defect-swe-20261291 merge main` 解衝突（不要 rebase）。
5. TASKPR OPEN 後本輪結束：不跑 cargo test、不合併、不移除 worktree、不直接執行 gh、不 prompt platform；推進器之後會關本 tab。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow，流程規則正本：/home/ubuntu/Workspace/oh-my-moda/.claude/skills/oh-my-moda-workflow/reference/lifecycle.md §1、handoff.md §4.1）；不送 coordinator。
