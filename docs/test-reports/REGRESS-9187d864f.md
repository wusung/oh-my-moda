# REGRESS-9187d864f Test Report
## Status: PASS

## PR #538

PR #538（REGRESS-9187d864f-rel-swe，head f0e5a5c64dbcb882af83fb05fc13c4d9ebe223d2）已由 pr-merge.sh 以 merge commit 合入 main（18c6bf3ff89f3e98ad9e8bdc44b572531d646f64），本機 main 已同步。

CI RUN: 50656485845, commit f0e5a5c64dbcb882af83fb05fc13c4d9ebe223d2, branch REGRESS-9187d864f-rel-swe
JOB changes success
JOB build-test failure
JOB fmt success
JOB deps success
JOB scripts-e2e success
JOB lint success
JOB windows-build success
JOB release-bin skipped
FAILED sa043_permission_prompts::ac043_02_none_denies_automatically
FAILED sa043_permission_prompts::ac043_03_none_with_bypass_permissions_runs
FAILED sa043_permission_prompts::ac043_04_default_host_without_handler_denies_needs_approval
FAILED sa043_permission_prompts::ac043_05_prompt_tool_allow_runs_call
FAILED sa043_permission_prompts::ac043_05_prompt_tool_deny_message_is_tool_result
FAILED sa043_permission_prompts::ac043_06_none_never_asks_prompt_tool
FAILED sa043_permission_prompts::ac043_08_legacy_deny_behaves_like_none
FAILED sa074_run_loop::ac016_01_run_with_print_sends_initial_prompt_then_exit_rc0
BASE 50650051425 failed=8
BASEFAIL sa043_permission_prompts::ac043_02_none_denies_automatically
BASEFAIL sa043_permission_prompts::ac043_03_none_with_bypass_permissions_runs
BASEFAIL sa043_permission_prompts::ac043_04_default_host_without_handler_denies_needs_approval
BASEFAIL sa043_permission_prompts::ac043_05_prompt_tool_allow_runs_call
BASEFAIL sa043_permission_prompts::ac043_05_prompt_tool_deny_message_is_tool_result
BASEFAIL sa043_permission_prompts::ac043_06_none_never_asks_prompt_tool
BASEFAIL sa043_permission_prompts::ac043_08_legacy_deny_behaves_like_none
BASEFAIL sa074_run_loop::ac016_01_run_with_print_sends_initial_prompt_then_exit_rc0
CI NOREGRESS run=50656485845 base=50650051425 known=8
Build PASS / Test PASS（8 個失敗均為 base 已知失敗，未回歸）

驗收條件：見 handoff/PR-538-review.md；slash_commands lib 測試 5/5 通過；sa203_redo_plan_toggle 9/9 通過；D-033/SA-100/SA-117/SA-131 驗收腳本需以 moda_env.py 沙盒黑箱實測（本工作區無模型端點，無法在此執行）。
