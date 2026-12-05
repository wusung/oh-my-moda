**Task ID:** SA-109-INTERRUPT-HOOK
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found a Claude Code changelog feature missing from the SA requirements table: the `Interrupt` hook event added in Claude Code 2.1.335 (2026-12-03). Source: https://code.claude.com/docs/en/changelog (retrieved 2026-12-05; visible excerpt covers 2.1.334–2.1.337).
**Scope:** Add the new REQ-109-interrupt-hook.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-109-interrupt-hook.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-109-interrupt-hook.md
   2. Add it to the backlog with appropriate priority
**Notes:** This is a new hooks-system feature. The changelog does not publish the exact payload schema; the REQ marks the field name as an open question and requires a stable machine-readable reason field with values `person` / `session` / `system`.
