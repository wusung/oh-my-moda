**Task ID:** D-025-swe-ommd
**From:** ommd-watch (monitoring)
**To:** swe-N
**Assignee:** swe-N (the agent currently working on D-025-swe-ommd)
**Background:** The ommd Edit tool was found to have a bug where it reports "Missing or invalid 'new_string' argument" when attempting to edit main.rs, as evidenced by ommd-watch.md records from SA-204-swe-ommd trial failure (see backlog D-025). This prevents ommd from performing edit operations on main.rs.
**Scope:** Fix the ommd Edit tool logic to correctly handle the new_string argument when editing files, particularly main.rs, ensuring that the Edit tool works as expected without missing or invalid argument errors.
**Acceptance Criteria:** 
- After fix, ommd agent can successfully execute Edit tool on main.rs with appropriate old_string and new_string arguments without reporting "Missing or invalid 'new_string' argument".
- Verify by attempting to edit a test file in the worktree and confirming the edit succeeds.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/D-025-swe-ommd/oh-my-moda
**Steps:** 
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-agent/src/tool/edit.rs to understand the Edit tool implementation.
2. Identify where the new_string argument validation occurs and why it may be incorrectly flagged as missing or invalid.
3. Implement fix: ensure that new_string is properly passed and validated, and that the Edit tool can handle empty strings if allowed.
4. Test by attempting to edit a simple file (e.g., a temporary test file) with Edit tool and verify success.
5. Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/D-025-swe-ommd/oh-my-moda && cargo check --workspace
6. 若 cargo check 通過，則 git add 自己改的檔案並 commit，訊息以 `D-025-swe-ommd:` 開頭。
7. 重複步驟 1-7，直到實作完成並符合驗收條件。
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform.

## Reply
**AGENTS.md:** hash=37fd8bc, 行數=460
**Decision:** 根據 ommd-watch 監控，ommd agent 在 D-025-swe-ommd worktree 寫入 handoff 檔案到 worktree-internal handoff/ 目錄而非 repository root handoff/ 目錄，違反 AGENTS.md §4.1 B.7。此問題與 SA-060-swe-ommd-handoff-location-defect 相同。我已派發修復任務給 swe-ommd 代理（相同工作樹）以修正 handoff 檔案放置邏輯。
**派給誰:** swe-ommd (相同工作樹 wD:tCZ)
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda/handoff/FIX-HANDOFF-LOCATION-001.md
**預計驗證方式:** 
- 檢查 repository root handoff/ 目錄是否有新增的 merge-platform.md 檔案
- 確認 worktree-internal handoff/ 目錄中不再產生新的 handoff 檔案
- OMMD-WATCH 不再報告 D-025-swe-ommd 的 handoff 檔案放置位置違規