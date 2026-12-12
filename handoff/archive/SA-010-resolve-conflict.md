# SA-010: Resolve merge conflict in backlog.md

## Summary of Changes
This handoff resolves the merge conflict in `oh-my-moda/docs/requirements/backlog.md` between the SA-010-swe-1081 branch and develop. The conflict is about the status of SA-010 (Deployed vs Redo). Based on the PM 驗收 FAIL and the plan to fix via D-022, the correct status should be Redo.

## Steps
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-1081/oh-my-moda/.git/config to confirm remote.
2. Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-1081/oh-my-moda && git fetch origin develop
3. Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-1081/oh-my-moda && git merge --no-edit origin/develop
4. If conflict occurs, edit oh-my-moda/docs/requirements/backlog.md to keep the Redo status for SA-010 (i.e., keep the version from SA-010-swe-1081 branch). Use the following content for the SA-010 line (based on the branch version):
   `| SA-010 | sa | Session resume | Redo | Medium | lead (flow line) | 2026-12-06 PM 驗收（docs/acceptance/SA-010.md，ACCEPTANCE FAIL）：AC-010-02 未通過——\`--resume not-a-uuid\` 實測（部署 8a95f74）回 \`Error: session not found: not-a-uuid\`、exit 1，規範（REQ-010 AC-010-02）要求格式錯誤 exit 2；unknown-uuid 分支 exit 1 ✅；AC-010-01/03/04/05/06/09/11/12 全數通過（AC-010-04 以 OMD_HISTORY_BUDGET=1 行為探針＋budget 單元/整合測試實證；AC-010-09 原始碼＋OMD_DEBUG 互證；AC-010-11 pty 實測選單 ID 前綴＋時間＋摘要、選取後載入；AC-010-12 tool 組不切割單測通過）。AC-010-02 缺陷併入 D-022 同窗修復（2026-12-05 裁決）；修復部署後重驗 AC-010-02 全分支，其餘 AC 不重跑（附帶 sanity check AC-010-06/11）即可 Done。SA-008 驗收 AC-008-04 仍阻塞於本項`
5. Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-1081/oh-my-moda && git add oh-my-moda/docs/requirements/backlog.md
6. Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-1081/oh-my-moda && git commit -m "Resolve backlog.md conflict: keep SA-010 status as Redo per PM ruling"
7. Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-1081/oh-my-moda && cargo check --workspace
8. Write handoff file: /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-1081/oh-my-moda/handoff/SA-010-merge-platform.md with Task ID, branch name, worktree path, cargo check output, git log, list of changed files, and acceptance criteria.
9. Notify lead via herdr agent prompt wD:pT "請執行 /home/ubuntu/Workspace/oh-my-moda-wt/SA-010-swe-1081/oh-my-moda/handoff/SA-010-merge-platform.md"

## Acceptance Criteria
- Cargo check passes.
- Conflict resolved and backlog.md reflects SA-010 status as Redo.
- Merge handoff file created and ready for platform.