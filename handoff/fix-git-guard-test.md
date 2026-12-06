**Task ID:** T-XXXX (to be assigned by swe)
**From:** lead
**To:** swe
**Assignee:** swe-N (to be determined)
**Background:** The integration test for develop branch is failing due to a4_real_git_guard_blocks_git_stash test in boot3_hooks.rs. The test is not properly blocking git stash command because of a mismatch in environment variable checking.
**Scope:** Fix the test in crates/oh-my-moda-cli/tests/boot3_hooks.rs line 435 to use ANTHROPIC_BASE_URL instead of OMMD_BASE_URL in the mock command.
**Acceptance Criteria:** 
- The test a4_real_git_guard_blocks_git_stash should pass
- All other boot3_hooks tests should continue to pass
- cargo test --workspace should pass
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/crates/oh-my-moda-cli/tests/boot3_hooks.rs line 435
2. Edit 同檔：將 `OMMD_BASE_URL=http://127.0.0.1:4000 bash /home/ubuntu/Workspace/oh-my-moda/scripts/hooks/git-guard.sh` 變更為 `ANTHROPIC_BASE_URL=http://127.0.0.1:4000 bash /home/ubuntu/Workspace/oh-my-moda/scripts/hooks/git-guard.sh`
3. Bash：cd /home/ubuntu/Workspace/oh-my-moda/oh-my-moda && cargo test --test boot3_hooks
4. Bash：cd /home/ubuntu/Workspace/oh-my-moda/oh-my-moda && cargo test --workspace
**Notes:** 
- This fixes the environment variable name mismatch in the test
- The git-guard.sh hook correctly checks for ANTHROPIC_BASE_URL as per coordinator.md and other hook scripts
- Do not load any skill; lead 不自己改程式碼（§8.3）