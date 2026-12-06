**Task ID:** REQ-149
**From:** SA
**To:** Lead
**Assignee:** Lead
**Background:** SA patrol identified missing feature: Claude Code 2.1.251 added PreModelSwitch/PostModelSwitch hook events and SessionStart resume hooks now receive session staleness and estimated re-cache cost.
**Scope:** Review REQ-149-model-switch-hooks.md to determine if ommd should adopt this Claude Code feature.
**Acceptance Criteria:** 
- Feature aligns with Claude Code behaviour as described in changelog
- Implementation would close gap between ommd and Claude Code
- No conflicts with moda platform-specific needs
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-149-model-switch-hooks.md
**Steps:** 
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-149-model-switch-hooks.md
2. Confirm feature description matches Claude Code 2.1.251 changelog
3. Determine adoption decision based on product principle "與 Claude Code 不一致時以 Claude Code 為目標"
**Notes:** This feature is already logged in backlog as SA-150 in Pending state. Adoption decision is to implement as described since it aligns with Claude Code.