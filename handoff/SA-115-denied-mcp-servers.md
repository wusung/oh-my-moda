**Task ID:** SA-115-DENIED-MCP-SERVERS
**From:** SA
**To:** PM
**Assignee:** PM
**Background:** SA patrol found that the 2.1.330 (2026-11-20) change to `deniedMcpServers` semantics is not captured in the SA requirements set: name entries now hide only the named claude.ai connector (not others at the same URL); blocking every connector at a URL requires denying the exact URL.
**Scope:** Add the new REQ-115-denied-mcp-servers.md to the backlog for possible implementation.
**Acceptance Criteria:** PM acks that the REQ file is read and added to the backlog.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-115-denied-mcp-servers.md
**Steps:**
   1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/sa/REQ-115-denied-mcp-servers.md
   2. Add it to the backlog with appropriate priority
**Notes:** Source is the official changelog (https://code.claude.com/docs/en/changelog, retrieved 2026-12-05). The changelog does not specify the exact key syntax for name vs URL entries or URL normalisation rules; the REQ lists these as open questions instead of inventing them. This is a security-relevant permissions semantic, not a new command.
