**Task ID:** SA-049
**From:** lead
**To:** swe-1041
**Assignee:** swe-1041 (wD:pAC)
**Background:** SA-049 Replay user messages acceptance failed (see docs/acceptance/SA-049.md). Conditions #1 and #3 not met: replay not working for normal input and large input.
**Scope:** swe-1041 to redo implementation of --replay-user-messages flag per REQ-049 in its current worktree.
**Acceptance Criteria:** Implementation must cause stdin to be replayed to stdout when flag is present, without breaking existing functionality. Must pass unit tests, QA self-report, and await platform deployment and PM acceptance.
**Artifact Location:** N/A
**Steps:**
1. Ensure you are in your worktree: Bash: pwd (should show /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-1041/oh-my-moda). If not, switch worktree: git -C /home/ubuntu/Workspace/oh-my-moda worktree prune; git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b SA-049-swe-1041 /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-1041/oh-my-moda main && cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-1041/oh-my-moda.
2. Read REQ-049: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-049-replay-user-messages.md
3. Read current main.rs to see argument parsing: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/src/main.rs (first 20 lines).
4. Edit main.rs to add --replay-user-messages flag and implement stdin forwarding when flag is set. (Read then Edit, copying old_string from same Read output.)
5. Run cargo test --workspace and capture output.
6. Write test report: /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-1041/oh-my-moda/docs/test-reports/SA-049.md with results.
7. Write QA self-report: /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-1041/oh-my-moda/docs/qa/SA-049.md (checklist ✅/❌).
8. If tests pass, prepare for merge: rebase main, test again, then notify lead to merge and deploy.
9. After platform deployment and PM acceptance, clean worktree.
**Notes:**
- Each Bash command must be executed and actual output captured.
- Edit must be preceded by Read of same file in same turn; old_string copied verbatim (no line numbers).
- When claiming completion, provide actual tool outputs (git log -1, git diff --stat, herdr agent prompt JSON, ls).