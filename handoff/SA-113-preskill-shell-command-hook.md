**Task ID:** SA-113-PRESKILL-SHELL-COMMAND-HOOK
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found a Claude Code changelog feature missing from the SA requirements table: 2.1.332 (2026-11-25) adds a `PreSkillShellCommand` hook event that can refuse a skill or command's inline shell commands as it loads; on 2.1.331 and older, a settings file naming it opens a dialog at start.
**Scope:** Add the new REQ-113-preskill-shell-command-hook.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-113-preskill-shell-command-hook.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-113-preskill-shell-command-hook.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05). The changelog does not publish the payload field names or decision protocol; the REQ specifies fail-closed semantics as the default and lists protocol details as open questions instead of inventing them.
