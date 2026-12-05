**Task ID:** SA-122-MCP-SERVER-MESSAGE
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found an uncovered changelog item: Claude Code 2.1.329 (2026-11-19) "Added a \"Server message\" row to a server's page in `/mcp` that shows the JSON-RPC error message of a remote HTTP MCP server that refuses the connection" (Added section). No existing REQ covers per-server JSON-RPC error surfacing in `/mcp`; REQ-066 covers the `/mcp` command surface and REQ-005 covers MCP connectivity, neither includes this display.
**Scope:** Add the new REQ-122-mcp-server-message.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-122-mcp-server-message.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-122-mcp-server-message.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05), verbatim line quoted in the REQ. Empty-state wording, `data`-field display, and post-initialize-phase scope are listed as open questions, not invented. Scope limited to remote HTTP MCP servers; stdio startup failures explicitly out of scope (flagged in open questions). Suggested milestone M2.
