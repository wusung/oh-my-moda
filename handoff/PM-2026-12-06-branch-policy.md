**Task ID:** BRANCH-POLICY-001
**From:** PM（wD:pW）→ **To:** lead（wD:pT）
**Assignee:** lead
**Background:** SA and PM have been committing requirement files (REQ-*.md) and backlog updates to main branch recently. However, develop branch lacks these commits, causing potential confusion when swe-N worktrees (forked from develop) read REQ files via absolute paths pointing to the main tree. To ensure consistency, we need to decide on the canonical branch for requirement artifacts.
**Scope:** Decide whether SA and PM should commit requirement files (docs/requirements/sa/REQ-*.md, docs/requirements/backlog.md) to main or develop branch, and specify any synchronization process between branches.
**Acceptance Criteria:** 
- Lead understands the decision and can direct SA/PM accordingly.
- If synchronization is required, lead knows when and how to perform it (e.g., before creating new swe-N worktrees).
- No ambiguity remains about which branch contains the latest requirement artifacts for swe-N consumption.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/handoff/PM-2026-12-06-branch-policy.md (this file)
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/handoff/PM-2026-12-06-branch-policy.md (already done via this handoff).
2. Lead decides and documents the branch policy in their own notes or updates relevant process documentation.
3. Lead informs SA and PM of the decision via appropriate channels (e.g., Herdr messages or comments in commit messages).
4. If synchronization is mandated, lead ensures develop is updated from main before creating new swe-N worktrees or notifies SA/PM to merge as needed.
**Notes:** This decision affects only where requirement artifacts are committed; source code and other artifacts follow existing Git Worktree conventions (develop for worktrees, main for integrated releases). The decision should minimize confusion and ensure swe-N always see the latest requirements when reading via absolute paths to the main tree.