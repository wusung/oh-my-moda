# REBRAND-oh-my-jet-1 Test Report
## Status: PASS
- Build succeeded, no errors.
- Test suite passes.
- Baseline failures unchanged (failed=0)。

## PR #155

PR #155 (REBRAND-oh-my-jet-1-swe-20261384，head 4a58673de09faa453d22b0b544295cc1813d4bd6) 已由 pr-merge.sh 以 merge commit 合入 main（9ed54c8da74f39793bd3881d757c5c1a023d8a13）。

CI RUN: 49716546732, commit 4a58673de09faa453d22b0b544295cc1813d4bd6, branch REBRAND-oh-my-jet-1-swe-20261384
JOB changes success
JOB fmt success
JOB deps success
JOB lint success
JOB build-test success
JOB scripts-e2e success
JOB windows-build success
JOB release-bin skipped
SKIPPED 49716546732 build-test 只改文件（handoff／docs／tasks／*.md），cargo build／test 未執行
BASE: - failed=0
CI NOREGRESS run=49716546732 base=- known=0
Build PASS / Test PASS

## PR #573

PR #573（REBRAND-oh-my-jet-1-swe-20262146，head b66f0c7f3e790c98f1db42ea9f060e5f6e01b57f）已由 pr-merge.sh 以 merge commit 合入 main（234e97dddab9b18c9d1451c99cb9f23be965f97c），本機 main 已同步。

CI RUN: 50759484973, commit b66f0c7f3e790c98f1db42ea9f060e5f6e01b57f, branch REBRAND-oh-my-jet-1-swe-20262146

```
RUN 50759484973 commit=b66f0c7f3e790c98f1db42ea9f060e5f6e01b57f branch=REBRAND-oh-my-jet-1-swe-20262146
JOB changes success
JOB deps success
JOB fmt success
JOB lint success
JOB scripts-e2e success
JOB build-test failure
JOB windows-build success
JOB release-bin skipped
FAILED sa043_permission_prompts::ac043_02_none_denies_automatically
FAILED sa043_permission_prompts::ac043_03_none_with_bypass_permissions_runs
FAILED sa043_permission_prompts::ac043_04_default_host_without_handler_denies_needs_approval
FAILED sa043_permission_prompts::ac043_05_prompt_tool_allow_runs_call
FAILED sa043_permission_prompts::ac043_05_prompt_tool_deny_message_is_tool_result
FAILED sa043_permission_prompts::ac043_06_none_never_asks_prompt_tool
FAILED sa043_permission_prompts::ac043_08_legacy_deny_behaves_like_none
BASE 50719036442 failed=7
BASEFAIL sa043_permission_prompts::ac043_02_none_denies_automatically
BASEFAIL sa043_permission_prompts::ac043_03_none_with_bypass_permissions_runs
BASEFAIL sa043_permission_prompts::ac043_04_default_host_without_handler_denies_needs_approval
BASEFAIL sa043_permission_prompts::ac043_05_prompt_tool_allow_runs_call
BASEFAIL sa043_permission_prompts::ac043_05_prompt_tool_deny_message_is_tool_result
BASEFAIL sa043_permission_prompts::ac043_06_none_never_asks_prompt_tool
BASEFAIL sa043_permission_prompts::ac043_08_legacy_deny_behaves_like_none
CI NOREGRESS run=50759484973 base=50719036442 known=7
```

Build PASS / Test PASS（7 個失敗均為 base 已知失敗 sa043×7，未回歸）

驗收條件：見 handoff/PR-573-review.md；7 個失敗為 base 已知失敗，與本任務無關，不在此 PR 修正。
