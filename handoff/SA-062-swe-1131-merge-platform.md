**Task ID:** SA-062
**Branch:** SA-062-swe-1131
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-062-swe-1131
**Original handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-062-swe-1131.md
**cargo check output (last 5 lines):**
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.16s
**Git commits (develop..HEAD):**
1a44385 SA-062: Implement background session management subcommands
**Changed files and reasons:**
1. crates/oh-my-moda-agent/src/session.rs
   - Updated SessionCommands enum to match the requirements from REQ-062 (Agents, Attach, Logs, Stop, Kill, Rm, Respawn with id and all flags).
   - Removed unused import of Settings.
2. crates/oh-my-moda-cli/src/main.rs
   - Updated session command handling to use the new SessionCommands enum.
   - Changed Agents command to list sessions with agent_type.
   - Updated Attach, Logs, Stop, Kill, Rm to lookup sessions by UUID or name.
   - Updated Respawn to handle id and all flags.
3. main.rs
   - Updated to use the new SessionCommands enum.
   - Updated the Respawn command handling to match the new structure.
**Acceptance Criteria (from original handoff):**
- AC-062-01: `ommd agents` must list all background sessions, including session ID, name (if any), status (running/stopped), creation time, and working directory.
- AC-062-02: `ommd logs <id|name>` must output the recent terminal output of the specified background session without changing its state.
- AC-062-03: `ommd stop <id>` (alias `kill`) must stop the specified background session; after stopping, the session's conversation history must be preserved and可用 via `ommd attach <id>` or `ommd --resume <id>`.
- AC-062-04: `ommd rm <id>` must remove the background session (only when safe) - delete the session entry and its worktree; conversation history must be preserved and still可用 via `--resume`.
- AC-062-05: `ommd respawn [id]` must restart the specified background session with the current ommd version; `--all` must restart all background sessions.
- AC-062-06: All subcommands must output a clear error message and exit with a non-zero code when the specified `<id|name>` is not found.