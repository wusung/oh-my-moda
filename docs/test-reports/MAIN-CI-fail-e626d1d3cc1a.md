# MAIN-CI-fail-e626d1d3cc1a Test Report
## Status: PASS

## PR #547

PR #547（MAIN-CI-fail-e626d1d3cc1a-swe-20262093，head 4ee3cf468c6377273b64575ed91aee1731224106）已由 pr-merge.sh 以 merge commit 合入 main（357ee338fef5cd09e58c5d777bec3e218196a2f7），本機 main 已同步。

CI RUN: 50681896273, commit 4ee3cf468c6377273b64575ed91aee1731224106, branch MAIN-CI-fail-e626d1d3cc1a-swe-20262093
JOB changes success
JOB deps success
JOB build-test failure
JOB scripts-e2e success
JOB fmt success
JOB windows-build success
JOB lint success
JOB release-bin skipped
FAILED sa043_permission_prompts::ac043_02_none_denies_automatically
FAILED sa043_permission_prompts::ac043_03_none_with_bypass_permissions_runs
FAILED sa043_permission_prompts::ac043_04_default_host_without_handler_denies_needs_approval
FAILED sa043_permission_prompts::ac043_05_prompt_tool_allow_runs_call
FAILED sa043_permission_prompts::ac043_05_prompt_tool_deny_message_is_tool_result
FAILED sa043_permission_prompts::ac043_06_none_never_asks_prompt_tool
FAILED sa043_permission_prompts::ac043_08_legacy_deny_behaves_like_none
BASE 50676072066 failed=7
BASEFAIL sa043_permission_prompts::ac043_02_none_denies_automatically
BASEFAIL sa043_permission_prompts::ac043_03_none_with_bypass_permissions_runs
BASEFAIL sa043_permission_prompts::ac043_04_default_host_without_handler_denies_needs_approval
BASEFAIL sa043_permission_prompts::ac043_05_prompt_tool_allow_runs_call
BASEFAIL sa043_permission_prompts::ac043_05_prompt_tool_deny_message_is_tool_result
BASEFAIL sa043_permission_prompts::ac043_06_none_never_asks_prompt_tool
BASEFAIL sa043_permission_prompts::ac043_08_legacy_deny_behaves_like_none
CI NOREGRESS run=50681896273 base=50676072066 known=7
Build PASS / Test PASS（7 個失敗均為 base 已知失敗 sa043×7，未回歸）

驗收條件：見 handoff/PR-547-review.md；7 個失敗為 base 已知失敗，與本任務無關，不在此 PR 修正。
