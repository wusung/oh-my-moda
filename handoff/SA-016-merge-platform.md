**Task ID:** SA-016
**Branch:** SA-016-swe-1092
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-016-swe-1092
**Handoff:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-016-swe-1092/handoff/SA-016-swe-1092.md
**cargo check:**
warning: unused dependency `markdown`
 --> crates/oh-my-moda-ui/Cargo.toml:9:1
  |
9 | markdown = { workspace = true }
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.20s
**git log:** 18e42a1 SA-016: Resolve merge conflict by restoring allowed_tools and disallowed_tools options while keeping debug functionality
2b669ba SA-016: Remove duplicate debug_enabled assignment
ce5dade SA-016: Implement debug mode with --debug/-d and --debug-file options
**Changes:**
- Added `--debug` or `-d` option to enable debug mode (FR-016-01)
- Added `--debug [filter]` option to enable debug mode with category filtering (FR-016-02)
- Added support for include/exclude filter syntax like `hooks,mcp` or `!hooks,!mcp` (FR-016-03)
- Added `--debug-file <path>` option to write debug log to specified file (FR-016-04)
- Made `--debug-file` implicitly enable debug mode (FR-016-05)
- Added debug mode status display showing enabled/disabled state, filter, and file (FR-016-06)
- Restored `allowed_tools` and `disallowed_tools` command line options that were accidentally removed during conflict resolution
**Acceptance Criteria:**
- AC-016-01: `claude --debug --print "test"` enables debug mode and shows extra information
- AC-016-02: `claude --debug=hooks,mcp --print "test"` shows only hooks and mcp category debug messages
- AC-016-03: `claude --debug='!hooks,!mcp' --print "test"` excludes hooks and mcp category debug messages
- AC-016-04: `claude --debug-file /tmp/debug.log --print "test"` writes debug log to /tmp/debug.log
- AC-016-05: `claude --debug-file /tmp/debug.log --print "test"` implicitly enables debug mode
- AC-016-06: System provides command to show current debug mode status and filter settings