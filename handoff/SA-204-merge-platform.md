**Task ID:** SA-204
**Branch:** SA-204-swe-1150
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1150/oh-my-moda
**Original handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-204-swe-1150.md
**cargo check last 5 lines output:**
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    help: consider removing the dependency on `tracing-subscriber`
    warning: `oh-my-moda-agent` (manifest) generated 2 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.33s
**git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-204-swe-1150 log --oneline main..HEAD**
c5585fa7 SA-204-swe-1150: Update merge platform handoff with cargo check output and commit log
5b9f8c2a SA-204: 修正編譯錯誤（memory.rs for loop 語法錯誤、缺少 tracing 依賴）
f2cf2193 SA-204-swe-1150: 修正編譯錯誤（context/with_context 用法、? 運算子優先順序、迭代器模式）
e0164499 SA-204: Remove unused crossterm dependency causing CI build failure
791c8fed SA-204: Clean up merge conflict backup files for main.rs
dda9c467 SA-204: 修正 merge conflict 并在 loop_.rs 與 main.rs 中正確實作 --tools 功能
9f4a5c90 SA-204-swe-1150: Update handoff file after resolving merge conflicts
eb3c1fe4 SA-204-swe-1150: No changes needed; merge conflicts already resolved in previous commits
1816f2d8 SA-204-swe-1150: Fix merge conflict by restoring version parameter and proper parse_tools implementation
62747e56 SA-204-swe-1150: Fix merge conflict by using register_effective_tools and remove duplicate code
5c5fe764 Implement --tools functionality for ommd CLI (SA-204-swe-1150) Co-Authored-By: Claude Code <noreply@anthropic.com>
**Changed files and reasons:**
- oh-my-moda/crates/oh-my-moda-agent/src/lib.rs: Updated to export tool registration functions for --tools flag.
- oh-my-moda/crates/oh-my-moda-agent/src/loop_.rs: Implemented register_effective_tools function and resolved merge conflicts.
- oh-my-moda/crates/oh-my-moda-agent/src/tool_render.rs: Minor updates to support tool rendering with --tools flag.
- oh-my-moda/crates/oh-my-moda-cli/Cargo.toml: Removed unused crossterm dependency and corrected dependency specifications.
- oh-my-moda/crates/oh-my-moda-cli/src/main.rs: Implemented --tools flag with Claude Code semantics, fixed merge conflicts, and refactored tool registration logic.
- oh-my-moda/crates/oh-my-moda-cli/src/memory.rs: Fixed for loop syntax error and added missing tracing dependency for verbose flag.
- oh-my-moda/crates/oh-my-moda-cli/src/render.rs: Updated rendering functions to support --tools flag.
- oh-my-moda/crates/oh-my-moda-cli/src/startup.rs: Minor updates related to startup and tool registration.
- oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs: Updated tests for hook functionality with --tools flag.
- oh-my-moda/crates/oh-my-moda-cli/tests/sa154_interactive_rendering.rs: Updated tests for interactive rendering with --tools flag.
- oh-my-moda/crates/oh-my-moda-ui/Cargo.toml: Removed unused crossterm dependency.
**Acceptance conditions:**
- Code passes `cargo check --workspace` ✓
- Handoff file for platform created (`/home/ubuntu/Workspace/oh-my-moda/handoff/SA-204-merge-platform.md`) ✓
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