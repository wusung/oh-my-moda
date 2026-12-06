**Task ID:** SA-016
**Branch:** SA-016-swe-1092
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-016-swe-1092
**Handoff:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-016-swe-1092/handoff/SA-016-swe-1092.md
**cargo check:**
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `crossterm`
warning: unused dependency `markdown`
 --> crates/oh-my-moda-ui/Cargo.toml:9:1
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.15s
**git log:** d811db5 SA-016: Resolve merge conflict by incorporating debug and teleport fields
236bd58 SA-016: Fix comment indentation
6c0e09a SA-016: Fix merge conflict by removing duplicate test field
30542f6 SA-016: Fixed merge conflict by restoring allowed_tools and disallowed_tools options while adding debug functionality
0a50224 SA-016: Verified merge conflict resolution - confirmed allowed_tools and disallowed_tools fields are properly restored in main.rs
18e42a1 SA-016: Resolve merge conflict by restoring allowed_tools and disallowed_tools options while keeping debug functionality
2b669ba SA-016: Remove duplicate debug_enabled assignment
ce5dade SA-016: Implement debug mode with --debug/-d and --debug-file options
**Changes:**
- Resolved merge conflict by incorporating both debug fields (--debug, --debug-file) and teleport field (--teleport) from develop branch.
- Kept debug handling logic before command match.
- Kept teleport logic inside Run command as per develop.
- Ensured allowed_tools and disallowed_tools fields are present.
**Acceptance Criteria:**
- AC-016-01: `claude --debug --print "test"` enables debug mode and shows extra information
- AC-016-02: `claude --debug=hooks,mcp --print "test"` shows only hooks and mcp category debug messages
- AC-016-03: `claude --debug='!hooks,!mcp' --print "test"` excludes hooks and mcp category debug messages
- AC-016-04: `claude --debug-file /tmp/debug.log --print "test"` writes debug log to /tmp/debug.log
- AC-016-05: `claude --debug-file /tmp/debug.log --print "test"` implicitly enables debug mode
- AC-016-06: System provides command to show current debug mode status and filter settings