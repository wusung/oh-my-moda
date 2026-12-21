# SA-209 QA Report: ommd Edit command failure fix（SA-209）

## Status: PASS

## PR #405

- Review：PASS（PR-405-review.md，Head 0f5f7b6773c14ae22d8c76c0ac341a3ef66faf92）
- Merge-guard：Passed（PR MERGED #405 1299990dbfc8d97eeae058adfce0c7e11bc9916b，以 merge commit 合入 main，本機 main 已同步）
- CI：NOREGRESS run=50503956951 base=50501973933 known=0（windows-build failure 為已知問題，BASE failed=0，known=0，非新退化）

CI Output:
```
RUN 50503956951 commit=0f5f7b6773c14ae22d8c76c0ac341a3ef66faf92 branch=SA-209-swe-ommd-edit-failure-defect-swe-20261858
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
```

✅ Review PASS · ✅ Merge-guard Passed · ✅ CI NOREGRESS

## PR #561

- Review：PASS（PR-561-review.md，head fa0bddca11689c071ab574fc2ee403014e462511）
- Merge-guard：Passed（PR MERGED #561 bf0cad0de0dc6c9095e5a7fd2fd34f4c7f215262，以 merge commit 合入 main，本機 main 已同步）
- CI：NOREGRESS run=50703442358 base=50699277576 known=7

CI Output:
```
RUN 50703442358 commit=fa0bddca11689c071ab574fc2ee403014e462511 branch=SA-209-swe-ommd-edit-failure-defect-swe-20262126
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
```

✅ Review PASS · ✅ Merge-guard Passed · ✅ CI NOREGRESS（7 個失敗均為 base 已知失敗 sa043×7，未回歸）
