**Task ID:** SA-112-SESSION-TASKS
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found a Claude Code changelog feature missing from the SA requirements table: `/tasks` in 2.1.329 (2026-11-19) was extended to list this session's scheduled tasks, `/loop` wakeups, the goal and this conversation's forks, with `x` stopping one after confirmation.
**Scope:** Add the new REQ-112-session-tasks.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-112-session-tasks.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-112-session-tasks.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05). The changelog does not document the full field layout/ordering of the extended `/tasks` list; the REQ fixes only the minimum (type identification, live state, `x` stop with confirmation) and lists the rest as open questions instead of inventing semantics.
