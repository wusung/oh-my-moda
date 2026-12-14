**Task ID:** D-025-swe-ommd
**From:** ommd-watch (monitoring)
**To:** swe-N
**Assignee:** swe-N (the agent currently working on D-025-swe-ommd)
**Background:** The ommd agent is writing handoff files to worktree-internal handoff/ directories (e.g., /home/ubuntu/Workspace/oh-my-moda-wt/D-025-swe-ommd/oh-my-moda/handoff/) instead of the repository root handoff/ directory, violating AGENTS.md §4.1 B.7 and the handoff mechanism which requires handoff files to be stored in the project root handoff/ directory. This is evidenced by ommd-watch.md records showing handoff files being placed in incorrect locations.
**Scope:** Fix the ommd agent's handoff file placement logic to ensure all handoff files are written to the repository root handoff/ directory rather than worktree-internal directories.
**Acceptance Criteria:** 
- All handoff files are written to /home/ubuntu/Workspace/oh-my-moda/handoff/ directory
- No handoff files are written to worktree-internal handoff/ directories
- Handoff mechanism functions correctly with files in the correct location
- Compliance with AGENTS.md §4.1 B.7
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda-wt/D-025-swe-ommd/oh-my-moda
**Steps:** 
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/handoff_writer.rs to understand how ommd determines where to write handoff files
2. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/file_path_resolver.rs to understand how ommd resolves file paths
3. Identify why ommd is using worktree-relative paths instead of repository-root absolute paths for handoff files
4. Fix the handoff file placement logic to always use the repository root handoff/ directory:
   - Determine repository root location regardless of current worktree
   - Construct absolute path to /home/ubuntu/Workspace/oh-my-moda/handoff/ for all handoff files
   - Ensure directory exists before writing files
5. Test by triggering ommd to generate handoff files and verifying they appear in the correct location
6. Verify that the push mechanism (which commits handoff/ files every 5 minutes) now correctly detects and processes the handoff files
7. Verify fix by checking that OMMD-WATCH no longer reports handoff file placement issues
8. Report findings back to triage via herdr agent prompt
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