**Task ID:** SA-119-PROMPT-HOOK-MODEL-ALIAS
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found an uncovered changelog item: Claude Code 2.1.330 (2026-11-20) "Changed prompt hooks to accept model aliases such as `haiku` or `sonnet` in their `model` field" (Changed section). No existing REQ covers prompt-hook model selection.
**Scope:** Add the new REQ-119-prompt-hook-model-alias.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-119-prompt-hook-model-alias.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-119-prompt-hook-model-alias.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05), verbatim line quoted in the REQ. Alias table, case-sensitivity, and cross-provider alias mapping are listed as open questions, not invented; FR-119-02 assumes main-session alias semantics are inherited. Note: oh-my-moda may not yet implement prompt-type hooks — the REQ flags this as a scheduling dependency. Suggested milestone M2.
