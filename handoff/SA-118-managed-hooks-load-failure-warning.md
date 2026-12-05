**Task ID:** SA-118-MANAGED-HOOKS-LOAD-FAILURE-WARNING
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found an uncovered changelog item: Claude Code 2.1.329 (2026-11-19) "Added a warning in the conversation, in Claude Desktop and other non-interactive hosts, when hooks in managed settings fail to load". No existing REQ covers surfacing managed-settings hook load failures.
**Scope:** Add the new REQ-118-managed-hooks-load-failure-warning.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-118-managed-hooks-load-failure-warning.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-118-managed-hooks-load-failure-warning.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05), verbatim line quoted in the REQ. FR-118-08 (extending the same warning to user/project-layer hooks) is an explicit consistency extension flagged for PM裁示, not taken from the changelog. Non-interactive output channel, fail-closed option, and aggregation granularity are open questions, not invented. Suggested milestone M2.
