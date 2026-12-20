# MAIN-CI-fail-b3edeebdc874 測試報告

## PR #513

PR #513（MAIN-CI-fail-b3edeebdc874-swe-20262007，head d4996a03df4720d28ac1f0f8f577277976e09122）已由 pr-merge.sh 以 merge commit 合入 main（7cd62c69148407d83e2265e41d7818415d7ac66a）。只改整合測試（補 `OMMD_MODEL=moda`），不改實作。

`bash scripts/ci-result.sh --pr 513 --timeout 0 --baseline $(git merge-base 7cd62c691484^1 d4996a03df47)`：

```
RUN 50607558207 commit=d4996a03df4720d28ac1f0f8f577277976e09122 branch=MAIN-CI-fail-b3edeebdc874-swe-20262007
JOB changes success
JOB build-test failure
JOB fmt success
JOB deps success
JOB scripts-e2e success
JOB windows-build success
JOB lint success
JOB release-bin skipped
FAILED d060_max_tokens::a_cli_default_is_32000
FAILED d060_max_tokens::b_cli_claude_code_max_output_tokens
FAILED d060_max_tokens::d_cli_flag_wins_over_both_env_vars
FAILED d060_max_tokens::f_moda_claude_code_max_output_tokens_used
FAILED d060_max_tokens::f_moda_default_is_32000
BASE 50605635429 failed=18
BASEFAIL（18 個：d057_print_permission_mode 4、d060_max_tokens 5、sa104_background_flow 1、sa133_unchecked_action 5、sa202 2、sa202_interactive_tools 1）
FIXED d057_print_permission_mode::d057_print_accept_edits_allows_write
FIXED d057_print_permission_mode::d057_print_auto_mode_goes_through_classifier
FIXED d057_print_permission_mode::d057_print_plan_mode_refuses_write
FIXED d057_print_permission_mode::d057_print_without_mode_denies_write
FIXED sa104_background_flow::bg_session_records_output_and_attach_resumes
FIXED sa133_unchecked_action::sa133_a_json_unchecked_action_fails_run
FIXED sa133_unchecked_action::sa133_a_stream_json_unchecked_action_fails_run
FIXED sa133_unchecked_action::sa133_a_text_unchecked_action_exit_1_with_signal
FIXED sa133_unchecked_action::sa133_b_env_opt_out_restores_previous_behavior
FIXED sa133_unchecked_action::sa133_c_auto_mode_off_does_not_trigger
FIXED sa202::ac202_01_tools_line_printed_once_per_turn_and_sorted
FIXED sa202::ac202_03_04_print_mode_system_has_base_then_agents_md_then_append
FIXED sa202_interactive_tools::ac202_01_interactive_and_print_print_same_tools_line
CI NOREGRESS run=50607558207 base=50605635429 known=18
```

- Build PASS（windows-build success）。
- Test NOREGRESS：13 個 FIXED（本單目標 9＋D-057 追加 4 全數轉綠）；剩 5 個 `d060_max_tokens` 為 base 已知失敗，依分工由 D-060 Redo（PR #514）處理。
