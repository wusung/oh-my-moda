**Task ID:** TASKPR-SA-048-backlog-status-correction-pr-fail
**From:** pr-merge.sh（自動產生）
**To:** triage（wD:pF8）
**Background:** 任務分支 `SA-048-backlog-status-correction` 經 PR 合入連續 3 次失敗：PR #158 已合入 GitHub（684515079670），本機 main 同步失敗：主 working tree 未提交改動擋住本機 main 同步（error: Your local changes to the following files would be overwritten by merge: oh-my-moda/docs/requirements/backlog.md Please commit your changes or stash them before you merge. Aborting）：請 triage 清理。
**Steps:**
1. Bash `tail -40 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/patrol.log | grep '\[pr\]'` 與 `bash /home/ubuntu/Workspace/oh-my-moda/scripts/pr-merge.sh --status SA-048-backlog-status-correction`，貼真實輸出。
2. 查明原因（gh 登入、網路、GitHub 分支保護、合併衝突）；排除後由推進器重跑（不要自行 gh pr merge／create）。
3. 結論寫在本單 Reply。

## Reply
**AGENTS.md:** hash=3cbf2f27603cae4259ab311e2f4ccb32238142563147b715ed016fc538237ead, 行數=45
**Decision:** PR #158 (SA-048-backlog-status-correction) 已合入 GitHub (68451507)，PR 本身成功。本機 main 落後 origin/main（GitHub 有 68451507 Merge pull request #158、64b7bf0b backlog: SA-048、SA-216 改回 In Progress，本地無）。主 working tree 未提交改動（oh-my-moda/docs/requirements/backlog.md，`git status --short` 顯示 M）擋住 `git merge`（would be overwritten by merge）。根因非 gh 登入／網路／GitHub 分支保護／合併衝突，而是主 tree 未提交改動。此為技術做法／檔案處置，由 triage 自行裁決（決策權同 lead），不上報使用者（不涉及權限、破壞性不可逆操作、碰遠端、資源上限或合約成本）。需由 lead 指派具體 swe，將 backlog.md 的未提交改動搬回對應 worktree，開 task PR 合併後執行 main_sync 同步；triage 不自行改程式碼（TRIAGE-procedure §10）。
**派給誰:** lead（指派具體 swe 清理主 tree backlog.md 未提交改動，搬回其 worktree；開 task PR；然後執行 main_sync 同步）
**不需修:** 否（本機 main 仍需同步 origin/main；backlog.md 未提交改動必須清理才能 merge）
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/TASKPR-SA-048-backlog-status-correction-pr-fail-triage.md（待 lead 指派 swe 後，由該 swe 新建對應 task 交接單）
**預計驗證方式:**
- 確認 oh-my-moda/docs/requirements/backlog.md 的未提交改動已搬回對應 swe worktree（主 tree `git status --short -- oh-my-moda/docs/requirements/backlog.md` 為空）
- 確認該 swe 執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/task_pr.py open <TaskID>` 開 task PR
- 確認 review 通過後 PR 合併，本機 main 與 origin/main 同步（執行 `python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/main_sync.py --root /home/ubuntu/Workspace/oh-my-moda` 最後一行為 `MAIN-SYNC OK …`）
- 確認 PR #158 的變更（SA-048、SA-216 backlog 狀態）已反映在本機 main
