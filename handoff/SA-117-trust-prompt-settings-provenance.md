**Task ID:** SA-117-TRUST-PROMPT-SETTINGS-PROVENANCE
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found two related uncovered changelog items: (1) Claude Code 2.1.329 (2026-11-19): "Added a trust dialog warning that says where a folder's hooks are declared"; (2) Claude Code 2.1.330 (2026-11-20): "Improved the folder trust prompt, at launch and in `/cd`, to name the project settings files Claude Code will load; at launch it also marks files that run commands" and "Improved the folder trust prompt to say why Claude Code exited". No existing REQ covers the folder-trust prompt's settings-file provenance.
**Scope:** Add the new REQ-117-trust-prompt-settings-provenance.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-117-trust-prompt-settings-provenance.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-117-trust-prompt-settings-provenance.md
   2. Add it to the backlog with appropriate priority
**Notes:** Sources are the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05), verbatim lines quoted in the REQ. The VS Code-specific decline-to-re-open control from 2.1.329 is explicitly out of scope. Undefined semantics (exact settings-file list, what counts as "runs commands", non-interactive behavior) are listed as open questions, not invented. Suggested milestone M2 (security-relevant trust flow).
