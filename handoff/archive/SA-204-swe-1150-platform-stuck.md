**Task ID:** SA-204-swe-1150
**From:** swe
**To:** lead
**Assignee:** lead
**Background:** The swe role is attempting to run `cargo check --workspace` but is blocked by the cargo-limit due to two slots being held by batch processes. Upon inspection, the batch worktree for batch-20261208-0835 appears to have been deleted (the process is still running but its cwd points to a deleted directory), and the batch worktree for batch-20261208-1107 is running `ommd --interactive` instead of executing the batch steps (cargo test). This suggests the platform batch processes are stuck.
**Scope:** Investigate and resolve the stuck platform batch processes to free up cargo slots for swe roles.
**Acceptance Criteria:** Cargo slots are freed and swe role can run `cargo check --workspace`.
**Artifact Location:** N/A
**Steps:** 
1. Read /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261208-0835/oh-my-moda (note: directory may be deleted)
2. Read /home/ubuntu/Workspace/oh-my-moda-wt/batch-20261208-1107/oh-my-moda/Cargo.toml to confirm it's a valid worktree
3. Check the status of the ommd interactive processes and determine if they are waiting for input
4. If the batch processes are stuck, notify platform role to restart the batch
5. Wait for cargo slots to be freed
**Notes:** This is an infrastructure issue affecting swe role's ability to proceed.