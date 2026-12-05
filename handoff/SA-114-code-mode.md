**Task ID:** SA-114-CODE-MODE
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found that Claude Code's Code Mode (experimental; v2.1.323+, docs at https://code.claude.com/docs/en/code-mode, fetched 2026-12-05) has no coverage in the SA requirements set. Code Mode lets Claude write one piece of JavaScript executed by a `REPL` tool, collapsing many tool calls into one step, gated by `CLAUDE_CODE_EXPERIMENTAL_CODE_MODE=1` with strict provider/model/surface requirements and managed-settings opt-out.
**Scope:** Add the new REQ-114-code-mode.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-114-code-mode.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-114-code-mode.md
   2. Add it to the backlog with appropriate priority (suggested M3 — experimental, restricted availability)
**Notes:** Source is the official documentation page (fetched 2026-12-05). Code Mode is experimental and may change or be removed; the REQ records requirements and marks unstable details (REPL payload schema, classifier criteria, hook interaction edge cases) as open questions. Requires newer models (Opus 5.5 / Sonnet 5.5 / Haiku 5.5 / Fable 5.2) — verify provider availability before scheduling implementation.
