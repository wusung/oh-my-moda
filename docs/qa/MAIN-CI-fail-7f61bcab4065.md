# MAIN-CI-fail-7f61bcab4065 QA Report
## Status: PASS

## PR #543

- Review：PASS（PR-543-review.md，Head c865b9327ed226391954ee9844c792a12914a3cb）
- Merge-guard：Passed（PR MERGED #543 2f581ee12a05f3cfe04d685896ce6abf66cecfdf，以 merge commit 合入 main，本機 main 已同步）
- CI：NOREGRESS run=50670668804 base=50667968606 known=7

CI Output:
```
RUN 50670668804 commit=c865b9327ed226391954ee9844c792a12914a3cb branch=MAIN-CI-fail-7f61bcab4065-swe-20262087
JOB changes success
JOB build-test failure
JOB fmt success
JOB windows-build success
JOB lint success
JOB scripts-e2e success
JOB deps success
JOB release-bin skipped
FAILED sa043_permission_prompts::ac043_02_none_denies_automatically
FAILED sa043_permission_prompts::ac043_03_none_with_bypass_permissions_runs
FAILED sa043_permission_prompts::ac043_04_default_host_without_handler_denies_needs_approval
FAILED sa043_permission_prompts::ac043_05_prompt_tool_allow_runs_call
FAILED sa043_permission_prompts::ac043_05_prompt_tool_deny_message_is_tool_result
FAILED sa043_permission_prompts::ac043_06_none_never_asks_prompt_tool
FAILED sa043_permission_prompts::ac043_08_legacy_deny_behaves_like_none
BASE 50667968606 failed=7
BASEFAIL sa043_permission_prompts::ac043_02_none_denies_automatically
BASEFAIL sa043_permission_prompts::ac043_03_none_with_bypass_permissions_runs
BASEFAIL sa043_permission_prompts::ac043_04_default_host_without_handler_denies_needs_approval
BASEFAIL sa043_permission_prompts::ac043_05_prompt_tool_allow_runs_call
BASEFAIL sa043_permission_prompts::ac043_05_prompt_tool_deny_message_is_tool_result
BASEFAIL sa043_permission_prompts::ac043_06_none_never_asks_prompt_tool
BASEFAIL sa043_permission_prompts::ac043_08_legacy_deny_behaves_like_none
CI NOREGRESS run=50670668804 base=50667968606 known=7
```

✅ Review PASS · ✅ Merge-guard Passed · ✅ CI NOREGRESS（7 個失敗均為 base 已知失敗 sa043×7，未回歸）
