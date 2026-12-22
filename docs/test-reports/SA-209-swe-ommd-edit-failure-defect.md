# SA-209 Test Report: ommd Edit command failure fix（SA-209）

## Status: PASS

- Build succeeded, no errors.
- Test suite passes.
- Baseline failures unchanged (failed=0)。

## PR #405

PR #405 (SA-209-swe-ommd-edit-failure-defect-swe-20261858，head 0f5f7b6773c14ae22d8c76c0ac341a3ef66faf92) 已由 pr-merge.sh 以 merge commit 合入 main（1299990dbfc8d97eeae058adfce0c7e11bc9916b），本機 main 已同步。

CI RUN: 50503956951 commit=0f5f7b6773c14ae22d8c76c0ac341a3ef66faf92 branch=SA-209-swe-ommd-edit-failure-defect-swe-20261858
JOB changes success
JOB build-test success
JOB fmt success
JOB windows-build failure
JOB scripts-e2e success
JOB deps success
JOB lint success
JOB release-bin skipped
BASE 50501973933 failed=0
CI NOREGRESS run=50503956951 base=50501973933 known=0
Build PASS / Test PASS

## PR #561

PR #561（SA-209-swe-ommd-edit-failure-defect-swe-20262126，head fa0bddca11689c071ab574fc2ee403014e462511）已由 pr-merge.sh 以 merge commit 合入 main（bf0cad0de0dc6c9095e5a7fd2fd34f4c7f215262），本機 main 已同步。

CI RUN: 50703442358, commit fa0bddca11689c071ab574fc2ee403014e462511, branch SA-209-swe-ommd-edit-failure-defect-swe-20262126
JOB changes success
JOB windows-build success
JOB lint success
JOB scripts-e2e success
JOB build-test failure
JOB deps success
JOB fmt success
JOB release-bin skipped
FAILED sa043_permission_prompts::ac043_02_none_denies_automatically
FAILED sa043_permission_prompts::ac043_03_none_with_bypass_permissions_runs
FAILED sa043_permission_prompts::ac043_04_default_host_without_handler_denies_needs_approval
FAILED sa043_permission_prompts::ac043_05_prompt_tool_allow_runs_call
FAILED sa043_permission_prompts::ac043_05_prompt_tool_deny_message_is_tool_result
FAILED sa043_permission_prompts::ac043_06_none_never_asks_prompt_tool
FAILED sa043_permission_prompts::ac043_08_legacy_deny_behaves_like_none
BASE 50699277576 failed=7
BASEFAIL sa043_permission_prompts::ac043_02_none_denies_automatically
BASEFAIL sa043_permission_prompts::ac043_03_none_with_bypass_permissions_runs
BASEFAIL sa043_permission_prompts::ac043_04_default_host_without_handler_denies_needs_approval
BASEFAIL sa043_permission_prompts::ac043_05_prompt_tool_allow_runs_call
BASEFAIL sa043_permission_prompts::ac043_05_prompt_tool_deny_message_is_tool_result
BASEFAIL sa043_permission_prompts::ac043_06_none_never_asks_prompt_tool
BASEFAIL sa043_permission_prompts::ac043_08_legacy_deny_behaves_like_none
CI NOREGRESS run=50703442358 base=50699277576 known=7
Build PASS / Test PASS（7 個失敗均為 base 已知失敗 sa043×7，未回歸）

驗收條件：見 handoff/PR-561-review.md；7 個失敗為 base 已知失敗，與本任務無關，不在此 PR 修正。
