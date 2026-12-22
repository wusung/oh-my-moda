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

## PR #588

- Review：PASS（PR-588-review.md，Head d39669712cafede7b1d6367bcf74e0863dff2a05）
- Merge-guard：Passed（PR MERGED #588 3ef15cb2b2731906b7e72c374eba21e670445540，以 merge commit 合入 main，本機 main 已同步）
- CI：NOREGRESS run=50953850734 base=50942750325 known=2

CI Output:
```
RUN 50953850734 commit=d39669712cafede7b1d6367bcf74e0863dff2a05 branch=MAIN-CI-fail-7beca136c054-revert
JOB changes success
JOB scripts-e2e success
JOB lint success
JOB fmt success
JOB build-test success
JOB deps success
JOB windows-build success
JOB release-bin skipped
BASE 50942750325 failed=2
BASEFAIL sa012_output_format::sa012_json_error_unreachable_endpoint
BASEFAIL sa012_output_format::sa012_stdin_prompt_when_no_positional
FIXED sa012_output_format::sa012_json_error_unreachable_endpoint
FIXED sa012_output_format::sa012_stdin_prompt_when_no_positional
CI NOREGRESS run=50953850734 base=50942750325 known=2
```

✅ Review PASS · ✅ Merge-guard Passed · ✅ CI NOREGRESS（2 個失敗均為 base 已知失敗 sa012×2，在 PR 中 FIXED，未回歸）

PR #588 為 PR #587（D-093 plugin install marketplace 查無則 exit 1）的完整 revert，diff 3 檔 1 新增／78 刪除，恢復「從市場來源註冊」既有行為。sa012 不呼叫 plugin install，本機重複執行 5 次全 Pass，評估為 PR #587 引入的並行時序／資源干擾，revert 後 CI 恢復綠燈。

對應測試報告：docs/test-reports/MAIN-CI.md
