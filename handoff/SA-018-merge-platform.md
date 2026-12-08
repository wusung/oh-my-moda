**Task ID:** SA-018
**Branch:** SA-018-swe-1204
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-018-swe-1204
**Original handoff:** /home/ubuntu/Workspace/oh-my-moda/handoff/SA-018-swe-1204.md
**cargo check last 5 lines:**
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
  help: consider removing the dependency on `markdown`
  warning: `oh-my-moda-ui` (manifest) generated 4 warnings
      Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.21s
**git -C /home/ubuntu/Workspace/oh-my-moda-wt/SA-018-swe-1204 log --oneline main..HEAD:**
617ed3c SA-018: Remove unused copy_dir function
af92013 SA-018: Fix --verbose flag implementation by adding tracing-based logging controlled by verbose flag

**Changes made:**
1. Added `use tracing;` and `use tracing_subscriber;` imports
2. Added tracing initialization in `async_main` function that sets logging level to TRACE when `--verbose` flag is used, otherwise INFO
3. Fixed unused variable warnings by prefixing unused variables with underscore (`_history_recorder`, `_plugin_spec`, `_project`, `_worktree_display`)
4. Removed unused import `use oh_my_moda_agent::skills;` and `use std::path::PathBuf;`
5. Removed unused `copy_dir` function (lines 86-110 in the original file)

**Acceptance conditions (from REQ-018-verbose.md):**
- When `--verbose` flag is provided, the application should output detailed diagnostic information
- When `--verbose` flag is not provided, the application should output only essential information
- The `--verbose` flag should be properly parsed and recognized by the CLI
- The verbose mode should not break existing functionality