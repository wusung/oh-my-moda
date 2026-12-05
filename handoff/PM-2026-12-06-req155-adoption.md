**Task ID:** REQ-155
**From:** SA
**To:** Lead
**Assignee:** Lead
**Background:** SA identified need to correct REQ-030 hooks.md description and align system prompt snapshot and dynamic sections exclusion with Claude Code 2.1.337.
**Scope:** Review REQ-155-system-prompt-snapshot.md to determine if ommd should adopt this Claude Code feature.
**Acceptance Criteria:** 
- Feature aligns with Claude Code behaviour as described in changelog and CLI reference
- Implementation would close gap between ommd and Claude Code
- Corrects erroneous description in REQ-030-hooks.md
- No conflicts with moda platform-specific needs
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-155-system-prompt-snapshot.md
**Steps:** 
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-155-system-prompt-snapshot.md
2. Confirm feature description matches Claude Code 2.1.337 changelog and CLI reference
3. Determine adoption decision based on product principle "與 Claude Code 不一致時以 Claude Code 為目標"
**Notes:** This feature is already logged in backlog as SA-155 in Pending state. Adoption decision is to implement as described since it aligns with Claude Code and corrects REQ-030.