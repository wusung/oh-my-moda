**Task ID:** SA-060-swe-ommd-handoff-location-defect
**From:** Lead (Architecture Lead)
**To:** swe-N (Software Engineer)
**Assignee:** swe-ommd (the agent currently working on SA-060-swe-ommd)
**Background:** The swe-ommd agent is writing handoff files to worktree-internal handoff/ directories instead of the repository root handoff/ directory, violating AGENTS.md §4.1 B.7. Investigation by swe-2 confirmed this defect exists.
**Scope:** Fix the ommd agent's handoff file placement logic so it writes handoff files to the repository root handoff/ directory rather than worktree-internal handoff/ directories.
**Acceptance Criteria:** 
- ommd agent writes handoff files to /home/ubuntu/Workspace/oh-my-moda/handoff/ (repository root) instead of worktree-internal handoff/ directories
- Verify fix by checking that new handoff files appear in repository root handoff/ directory after ommd completes work
- Ensure no regression in ommd's core functionality
**Artifact Location:** 
- Swe-ommd worktree: /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd/oh-my-moda
- Repository root handoff directory: /home/ubuntu/Workspace/oh-my-moda/handoff/
- Session file: /home/ubuntu/Workspace/oh-my-moda/docs/coordination/.swe-ommd-session
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-agent/src/tool/mod.rs to understand the Tool trait and how tools are registered
2. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/src/main.rs to find where handoff files are written
3. Identify the code responsible for determining handoff file location
4. Modify the logic to write handoff files to repository root handoff/ directory instead of worktree-internal handoff/ directory
5. Ensure the change works correctly with the git worktree isolation mechanism used by swe-N agents
6. Run `cargo check --workspace` in the swe-ommd worktree to verify no compilation errors
7. Commit changes to the swe-ommd worktree branch
8. Write handoff file to handoff/SA-060-swe-ommd-handoff-location-defect-merge-platform.md with:
   - Task ID and branch name
   - Worktree path
   - cargo check output
   - Git log showing changes
   - Description of fix and why it resolves the handoff location defect
**Notes:**
- The swe-ommd agent is currently working in worktree /home/ubuntu/Workspace/oh-my-moda-wt/SA-060-swe-ommd/oh-my-moda
- The repository root is /home/ubuntu/Workspace/oh-my-moda
- Handoff files should be written to /home/ubuntu/Workspace/oh-my-moda/handoff/ per AGENTS.md §4.1 B.7
- This fix should not affect ommd's core functionality, only where it writes handoff files
- After fixing, the ommd agent should continue to work on its current SA-060-swe-ommd task