**Task ID:** SA-121-PLUGIN-INSTALL-JSON-STATUS
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found an uncovered changelog item: Claude Code 2.1.330 (2026-11-20) "Added `commandPrinted` to `claude plugin install --json` results, true when the plugin's install command wrote to stderr, and `commandFailed` when it exited with an error, was killed or timed out" (Added section). No existing REQ covers the `plugin install --json` result schema; REQ-063 covers the `plugin` subcommand surface only.
**Scope:** Add the new REQ-121-plugin-install-json-status.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-121-plugin-install-json-status.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-121-plugin-install-json-status.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05), verbatim line quoted in the REQ. Install-command declaration site, exit-code interaction, and timeout source are listed as open questions, not invented. Suggested milestone M2.
