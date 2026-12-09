**Task ID:** SA-062-swe-1131
**Branch:** SA-062-swe-1131
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-062-swe-1131
**Original handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-062-swe-1131.md
**cargo check output:**
  |
  help: consider removing the dependency on `markdown`
  warning: `oh-my-moda-ui` (manifest) generated 4 warnings
      Finished `dev` profile [unoptimized + debuginfo] target(s) in 1.16s
**Git commits (main..HEAD):**
70d01ebe SA-062-swe-1131: Resolved merge conflict by adding verification comment for discover function being public
420eb54b Fix SA-062: verified no .rs files outside crates/, merge-guard passes, cargo check succeeds
a28fc1f9 Fix SA-062: verified no .rs files outside crates/, merge-guard passes, cargo check succeeds
044ae52a Fix SA-062: make plugin::discover public to resolve compilation error
7b983bc9 Merge branch 'develop' into SA-062-swe-1131
**Changed files and reasons:**
- oh-my-moda/crates/oh-my-moda-agent/src/plugin.rs: Added verification comment to resolve merge conflict where discover function was already public but missing confirmation comment
**Acceptance Criteria (from original handoff):**
- AC-062-01: `ommd agents` must list all background sessions, including session ID, name (if any), status (running/stopped), creation time, and working directory.
- AC-062-02: `ommd logs <id|name>` must output the recent terminal output of the specified background session without changing its state.
- AC-062-03: `ommd stop <id>` (alias `kill`) must stop the specified background session; after stopping, the session's conversation history must be preserved and可用 via `ommd attach <id>` or `ommd --resume <id>`.
- AC-062-04: `ommd rm <id>` must remove the background session (only when safe) - delete the session entry and its worktree; conversation history must be preserved and still可用 via `--resume`.
- AC-062-05: `ommd respawn [id]` must restart the specified background session with the current ommd version; `--all` must restart all background sessions.
- AC-062-06: All subcommands must output a clear error message and exit with a non-zero code when the specified `<id|name>` is not found.