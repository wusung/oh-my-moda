**Task ID:** INTEGRATE-fail-8cb5941
**From:** triage
**To:** swe-N
**Assignee:** swe-N (to be assigned by lead)
**Background:** The d018_* tests (d018_echo_restored_after_session_exit, d018_per_key_echo_visible_before_enter, d018_pretyped_input_not_double_echoed, d018_backspace_edits_line) are failing on develop branch (commit 0aaacb7). Specifically, d018_pretyped_input_not_double_echoed expects exactly one model call but receives zero, and d018_backspace_edits_line reports that the prompt never appears. These failures block publication as they are part of the release validation.
**Scope:** Investigate and fix the regression causing the d018_* test failures in the agentic loop and pty session handling.
**Acceptance Criteria:** All d018_* tests pass on develop branch.
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/tests/d018_input_echo.rs
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/tests/d018_input_echo.rs to understand the test expectations.
2. Run the failing tests individually to observe the exact failure:
   <bash>
   cd /home/ubuntu/Workspace/oh-my-moda-wt/develop/oh-my-moda && cargo test d018_pretyped_input_not_double_echoed -- --nocapture
   </bash>
   <bash>
   cd /home/ubuntu/Workspace/oh-my-moda-wt/develop/oh-my-moda && cargo test d018_backspace_edits_line -- --nocapture
   </bash>
3. Examine the PtySession implementation and the mock server interaction to identify why pre‑typed input is not being forwarded to the model and why the prompt may not be appearing.
4. Apply fixes to the agentic loop, pty handling, or mock setup as needed.
5. Verify that all d018_* tests pass:
   <bash>
   cd /home/ubuntu/Workspace/oh-my-moda-wt/develop/oh-my-moda && cargo test d018_echo_restored_after_session_exit d018_per_key_echo_visible_before_enter d018_pretyped_input_not_double_echoed d018_backspace_edits_line --quiet
   </bash>
6. Commit the changes to a new swe branch and create a merge platform handoff file.
**Notes:** Do not load any skill. Follow the standard swe‑N workflow: improve code, run `cargo check --workspace`, commit, write handoff/<TaskID>-merge-platform.md, and submit to platform.