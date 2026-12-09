**Task ID:** FIX-HANDOFF-LOCATION-001
**From:** triage (wD:pF8)
**To:** swe-N
**Assignee:** swe-ommd (the agent currently working on D-025-swe-ommd, tab wD:tCZ)
**Background:** The ommd agent is writing handoff files to worktree-internal handoff/ directories (e.g., /home/ubuntu/Workspace/oh-my-moda-wt/D-025-swe-ommd/oh-my-moda/handoff/) instead of the repository root handoff/ directory, violating AGENTS.md §4.1 B.7 and the handoff mechanism which requires handoff files to be stored in the project root handoff/ directory. This is the same defect as SA-060-swe-ommd-handoff-location-defect.
**Scope:** Fix the ommd agent's handoff file placement logic to ensure all handoff files are written to the repository root handoff/ directory rather than worktree-internal directories.
**Acceptance Criteria:** 
- All handoff files are written to /home/ubuntu/Workspace/oh-my-moda/handoff/ directory
- No handoff files are written to worktree-internal handoff/ directories
- Handoff mechanism functions correctly with files in the correct location
- Compliance with AGENTS.md §4.1 B.7
**Artifact Location:** 
- ommd source code: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/handoff_writer.rs
- ommd source code: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/src/file_path_resolver.rs
- Repository root handoff directory: /home/ubuntu/Workspace/oh-my-moda/handoff/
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
**Notes:** 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。