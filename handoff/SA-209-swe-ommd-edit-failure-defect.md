**Task ID:** SA-209-swe-ommd-edit-failure-defect
**From:** triage (wD:pF8)
**To:** pm (wD:pW)
**Assignee:** PM
**Background:** The ommd agent in SA-209-swe-ommd worktree is experiencing Edit command failures when trying to modify MCP configuration parameters. The agent reports "String not found in file" errors, indicating it cannot find the exact string to replace. This may be due to file format differences (line endings, encoding, etc.) or the agent not properly reading the file before attempting Edit operations. This violates AGENTS.md §4.1 B.2 which states "Edit 前必先 Read：`old_string` 只能從同一輪 Read 輸出逐字複製（不含行號）".
**Scope:** Log this defect in backlog with Source=defect so PM can assign swe-N to investigate and resolve the Edit command failure issue (e.g., fix ommd's file reading/editing logic, improve error handling).
**Acceptance Criteria:** 
- Defect logged in backlog with Source=defect
- PM assigns swe-N to investigate and resolve the Edit command failure
**Artifact Location:** 
- Session file: /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session (shows task=SA-209-swe-ommd)
- Evidence of Edit failure: ommd-watch.md entry at 2026-12-07 19:41:23 showing "ommd Edit 命令失敗：找不到要替換的字串（可能因檔案格式差異），導致無法修改 MCP 配置參數"
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session to confirm session shows task=SA-209-swe-ommd
2. Verify ommd-watch.md entry showing the Edit failure
3. Log this defect in backlog with Source=defect
4. Assign swe-N to investigate and resolve the Edit command failure (determine root cause and fix ommd's editing logic)
**Notes:** This defect affects ommd's ability to modify configuration files and may leave the agent stuck in retry loops.