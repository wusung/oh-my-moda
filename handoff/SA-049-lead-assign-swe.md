**Task ID:** SA-049
**From:** coordinator
**To:** lead
**Assignee:** lead
**Background:** SA-049 Replay user messages acceptance failed (see docs/acceptance/SA-049.md). Conditions #1 and #3 not met: replay not working for normal input and large input.
**Scope:** Lead to assign a swe-N instance to redo SA-049 implementation of --replay-user-messages flag per REQ-049.
**Acceptance Criteria:** swe-N must implement flag so that stdin is replayed to stdout when flag is present, without breaking existing functionality. Must pass unit tests, QA self-review, platform deployment, and PM acceptance.
**Artifact Location:** N/A
**Steps:**
1. Lead assigns swe-N: create tab and worktree for swe-N (e.g., swe-1042) targeting SA-049.
   - Bash: herdr tab create --workspace wD --label swe-1042 --cwd /home/ubuntu/Workspace/oh-my-moda/oh-my-moda
   - Note pane ID from response, then run: herdr pane run <pane_id> "moda"
   - In swe-N worktree: git -C /home/ubuntu/Workspace/oh-my-moda worktree add -b SA-049-swe-1042 /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-1042/oh-my-moda main && cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-049-swe-1042/oh-my-moda && pwd
2. swe-N reads REQ-049: /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-049-replay-user-messages.md
3. swe-N implements --replay-user-messages in crates/oh-my-moda-cli/src/main.rs (argument parsing and stdin forwarding).
4. swe-N runs cargo test --workspace to verify.
5. swe-N writes test report: docs/test-reports/SA-049.md
6. swe-N writes QA report: docs/qa/SA-049.md
7. swe-N merges to main after rebase and test pass, cleans worktree.
8. swe-N creates release handoff: handoff/SA-049-swe-<N>-release.md and prompts platform to deploy.
9. Platform deploys and reports DEPLOY PASS.
10. PM performs acceptance per REQ-049.
**Notes:**
- Ensure all Bash commands are executed and outputs captured.
- Edit must be preceded by Read of same file, old_string copied verbatim.
- When claiming completion, provide actual tool outputs (git log -1, git diff --stat, herdr agent prompt JSON, ls).