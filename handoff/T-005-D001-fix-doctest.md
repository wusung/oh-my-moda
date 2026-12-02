**Task ID:** T-005-D001-fix-doctest
**From:** lead-2
**To:** swe
**Assignee:** swe-9
**Background:** T-005 verification revealed a doctest failure in `oh-my-omda-skills` crate due to missing `MODA_API_KEY`. The doctest at line 21 of `crates/oh-my-omda-skills/src/lib.rs` panics when the environment variable is not set, causing `cargo test --workspace` to fail.
**Scope:** Fix the doctest to not require `MODA_API_KEY` by either providing a mock, skipping the test when the variable is absent, or using a #[cfg] attribute. Only modify `crates/oh-my-omda-skills/src/lib.rs`.
**Acceptance Criteria:**
- `cargo build --workspace` exits with code 0.
- `cargo test --workspace` exits with code 0 (all tests pass, including the previously failing doctest).
**Artifact Location:** crates/oh-my-omda-skills/src/lib.rs
**Notes:**
- Before making changes, back up the specified file to `/home/ubuntu/Workspace/oh-my-moda/handoff/backup/T-005-D001/`.
- We are not to change any other files.
- We are to use the herdr mechanism to assign this to swe-9.