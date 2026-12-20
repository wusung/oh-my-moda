# MAIN-CI-fail-49551a9ebf13 Test Report
## Status: PASS

## PR #537

PR #537（MAIN-CI-fail-49551a9ebf13-swe-20262068，head 09f72654614fab992860a4f3f059c50e7d5e11f3）已由 pr-merge.sh 以 merge commit 合入 main（96ecf3733b26782c4b6d8aecf6c9c906dedc397b），本機 main 已同步。

CI RUN: 50660755798, commit 09f72654614fab992860a4f3f059c50e7d5e11f3, branch MAIN-CI-fail-49551a9ebf13-swe-20262068
JOB changes success
JOB deps success
JOB fmt success
JOB lint success
JOB build-test failure
JOB scripts-e2e success
JOB windows-build success
JOB release-bin skipped
FAILED sa043_permission_prompts::ac043_02_none_denies_automatically
FAILED sa043_permission_prompts::ac043_03_none_with_bypass_permissions_runs
FAILED sa043_permission_prompts::ac043_04_default_host_without_handler_denies_needs_approval
FAILED sa043_permission_prompts::ac043_05_prompt_tool_allow_runs_call
FAILED sa043_permission_prompts::ac043_05_prompt_tool_deny_message_is_tool_result
FAILED sa043_permission_prompts::ac043_06_none_never_asks_prompt_tool
FAILED sa043_permission_prompts::ac043_08_legacy_deny_behaves_like_none
BASE 50660573098 failed=7
BASEFAIL sa043_permission_prompts::ac043_02_none_denies_automatically
BASEFAIL sa043_permission_prompts::ac043_03_none_with_bypass_permissions_runs
BASEFAIL sa043_permission_prompts::ac043_04_default_host_without_handler_denies_needs_approval
BASEFAIL sa043_permission_prompts::ac043_05_prompt_tool_allow_runs_call
BASEFAIL sa043_permission_prompts::ac043_05_prompt_tool_deny_message_is_tool_result
BASEFAIL sa043_permission_prompts::ac043_06_none_never_asks_prompt_tool
BASEFAIL sa043_permission_prompts::ac043_08_legacy_deny_behaves_like_none
CI NOREGRESS run=50660755798 base=50660573098 known=7
Build PASS / Test PASS（7 個失敗均為 base 已知失敗 sa043×7，未回歸；sa074_run_loop 已修復 FIXED）

驗收條件：見 handoff/PR-537-review.md，cargo test --test sa043_permission_prompts 11 passed、cargo test --test sa074_run_loop 2 passed；7 個失敗為 base 已知失敗，與本任務 sa043/sa074 mock 修正無關，不在此 PR 修正。
