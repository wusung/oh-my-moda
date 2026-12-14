**Task ID:** SA-212
**Branch:** SA-212-swe-1168
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/SA-212-swe-1168
**Cargo check output (last 5 lines):**
  | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  |
help: consider removing the dependency on `markdown`
warning: `oh-my-moda-ui` (manifest) generated 4 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.33s
**Git log (main..HEAD):**
ee1af9f SA-212-swe-1168: Add clarifying comment about OMMD_REMOTE_KEY behavior
8e9e815 SA-212: Implement remote control client feature
**Changes:**
- Modified crates/oh-my-moda-cli/src/remote_control.rs to add clarifying comment about OMMD_REMOTE_KEY behavior when not set
**Reasoning:**
The remote control client feature was already partially implemented with the CLI argument present in main.rs. The only missing piece was to handle the case when OMMD_REMOTE_KEY is not set, which should not prevent the client from attempting to connect (the server will then reject unauthorized clients). This change adds a clarifying comment to make the intent more explicit in the code.