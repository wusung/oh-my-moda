# MAIN-CI QA Report
## Status: PASS

## PR #534

- Review：PASS（PR-534-review.md，Head 09b458dcac16dccb6680e32644c21e0897398f10）
- Merge-guard：Passed（PR MERGED #534 96c62d76654c20099c854696652ec15d2738e312，以 merge commit 合入 main，本機 main 已同步）
- CI：NOREGRESS run=50645447096 base=50643806608 known=8

CI Output:
```
RUN 50645447096 commit=09b458dcac16dccb6680e32644c21e0897398f10 branch=MAIN-CI-fail-904d240601a1-sa043-sa074
JOB changes success
JOB build-test failure
JOB windows-build success
JOB lint success
JOB scripts-e2e success
JOB fmt success
JOB deps success
JOB release-bin skipped
FAILED sa043_permission_prompts::ac043_02_none_denies_automatically
FAILED sa043_permission_prompts::ac043_03_none_with_bypass_permissions_runs
FAILED sa043_permission_prompts::ac043_04_default_host_without_handler_denies_needs_approval
FAILED sa043_permission_prompts::ac043_05_prompt_tool_allow_runs_call
FAILED sa043_permission_prompts::ac043_05_prompt_tool_deny_message_is_tool_result
FAILED sa043_permission_prompts::ac043_06_none_never_asks_prompt_tool
FAILED sa043_permission_prompts::ac043_08_legacy_deny_behaves_like_none
FIXED sa074_run_loop::ac016_01_run_with_print_sends_initial_prompt_then_exit_rc0
BASE 50643806608 failed=8
BASEFAIL sa043_permission_prompts::ac043_02_none_denies_automatically
BASEFAIL sa043_permission_prompts::ac043_03_none_with_bypass_permissions_runs
BASEFAIL sa043_permission_prompts::ac043_04_default_host_without_handler_denies_needs_approval
BASEFAIL sa043_permission_prompts::ac043_05_prompt_tool_allow_runs_call
BASEFAIL sa043_permission_prompts::ac043_05_prompt_tool_deny_message_is_tool_result
BASEFAIL sa043_permission_prompts::ac043_06_none_never_asks_prompt_tool
BASEFAIL sa043_permission_prompts::ac043_08_legacy_deny_behaves_like_none
BASEFAIL sa074_run_loop::ac016_01_run_with_print_sends_initial_prompt_then_exit_rc0
CI NOREGRESS run=50645447096 base=50643806608 known=8
```

✅ Review PASS · ✅ Merge-guard Passed · ✅ CI NOREGRESS（8 個失敗均為 base 已知失敗，未回歸；sa074_run_loop 1 個已修復）
