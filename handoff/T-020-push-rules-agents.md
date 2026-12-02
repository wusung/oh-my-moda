**Task ID:** T-020
**From:** Lead (flow line)
**To:** qa-1
**Assignee:** qa-1
**Background:** Need to document the push mechanism (workflow) in AGENTS.md as per backlog item T-014.
**Scope:** 
- Add a section describing the push mechanism: PM updates backlog → prompt lead/lead-2 → lead assigns/verifies → SA self-driven notifies PM → PM sorts → prompts lead.
- Include the SA self-driven rule: SA works independently on Claude Code features, upon completing a requirement (REQ-xxxx.md) must notify PM via Herdr agent prompt, provide verification evidence, wait for PM to acknowledge and sort backlog, not proceed to next SA item without PM acknowledgment.
**Acceptance Criteria:** 
- AGENTS.md updated with clear description of push mechanism and SA self-driven rule.
- The added content is placed in an appropriate location (e.g., after existing sections).
**Artifact Location:** 
- File to edit: /home/ubuntu/Workspace/oh-my-moda/AGENTS.md
**Notes:** 
- Follow prevention rules: backup before editing, interrupt with esc, check damage, redispatch via handoff if needed. (原 T-014，因撞號改編)
- Do not edit any other files.
- After editing, confirm receipt and completion via Herdr agent prompt to lead pane (wD:pT) with Task ID.