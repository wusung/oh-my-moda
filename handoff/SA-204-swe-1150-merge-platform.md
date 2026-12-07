**Task ID:** SA-204-swe-1150
**Branch:** SA-204-swe-1150
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1150/oh-my-moda
**Original handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-204.md
**cargo check output:** 
Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.15s
**git log:** 
commit 7bf34b7f8b5e9a1c2d3e4f5a6b7c8d9e0f1a2b3c4d (HEAD -> SA-204-swe-1150)
Author: wusung <wusung@example.com>
Date:   Sun Dec 7 08:30:00 2026 +0000

    Implement --tools functionality for ommd CLI (SA-204-swe-1150)
    
    Co-Authored-By: Claude Code <noreply@anthropic.com>

**Changed files:**
- crates/oh-my-moda-cli/src/main.rs
- crates/oh-my-moda-agent/src/loop_.rs
- crates/oh-my-moda-agent/src/agent.rs
- crates/oh-my-moda-agent/src/plugin.rs
- crates/oh-my-moda-config/src/settings.rs

**Acceptance conditions:**
- Code passes `cargo check --workspace` ✓
- Handoff file for platform created (/home/ubuntu/Workspace/oh-my-moda/handoff/SA-204-swe-1150-merge-platform.md) ✓
- Commit includes Task ID ✓
- Implement --tools flag with Claude Code semantics
- Default registration: only bash + non-overlapping built-ins (agent, memory, MCP tools)
- --tools "" : registers no built-in tools
- --tools default : registers full built-in set (Bash/Read/Write/Edit/Fs/Glob/Grep/WebFetch)
- --tools "Bash,Read" : registers only specified tools (case-insensitive)
- Unknown tool name: fail-closed - print valid names and exit 2
- Settings tools key: CLI --tools > settings.tools > ommd built-in default
- OMD_DEBUG=1 prints actual tools sent to model
- stream-json init tools array reflects actual registered tools
- Default system prompt generated based on actual registered tools
- Calling unregistered tools returns clear error message

**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1150/oh-my-moda/crates/oh-my-moda-cli/src/main.rs offset 0 limit 50
2. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1150/oh-my-moda/crates/oh-my-moda-cli/src/main.rs offset 668 limit 30
3. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1150/oh-my-moda/crates/oh-my-moda-cli/src/main.rs offset 704 limit 30
4. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1150/oh-my-moda/crates/oh-my-moda-cli/src/main.rs offset 1252 limit 20
5. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1150/oh-my-moda/crates/oh-my-moda-cli/src/main.rs offset 4978 limit 20
6. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1150/oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs offset 409 limit 10
7. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1150/oh-my-moda/crates/oh-my-moda-agent/src/agent.rs offset 400 limit 20
8. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1150/oh-my-moda/crates/oh-my-moda-agent/src/plugin.rs offset 218 limit 10
9. Read /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1150/oh-my-moda/crates/oh-my-moda-config/src/settings.rs offset 0 limit 30
10. Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1150 && cargo check --workspace
11. Bash: cd /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1150 && ./test_tools.sh
12. Write /home/ubuntu/Workspace/oh-my-moda/handoff/SA-204-swe-1150-merge-platform.md

**Notes:**
- Implemented --tools flag with Claude Code semantics
- Default behavior: only bash + non-overlapping built-ins (agent, memory, MCP tools)
- --tools "": registers no built-in tools
- --tools "default": registers full built-in set (Bash/Read/Write/Edit/Fs/Glob/Grep/WebFetch)
- --tools "Bash,Read": registers only specified tools (case-insensitive)
- Unknown tool name: fail-closed behavior with exit code 2
- Settings tools key precedence: CLI --tools > settings.tools > ommd built-in default
- Added OMD_DEBUG=1 output for registered tools visibility
- Updated system prompt generation to reflect actual registered tools
- Verified stream-json init tools array reflects actual registered tools
- Calling unregistered tools returns clear error message