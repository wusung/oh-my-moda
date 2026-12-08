CI 結果顯示失敗，無法歸因到單一任務：
RUN 48049196722 commit=d26f77d19c6c863d0756cc01a10b02e51085a2dd branch=batch-20261208-1921
JOB runner-check success
JOB windows-build failure
JOB lint success
JOB scripts-e2e failure
JOB build-test failure
JOB deps success
FAILED boot3_hooks::a4_real_git_guard_blocks_git_stash
FAILED oh_my_moda_agent::loop_::tests::test_max_iterations_env_override_and_progress_summary
FAILED sa012_output_format::sa012_error_max_turns
FAILED sa154_interactive_rendering::ac154_01_pretyped_line_echoed_once_and_answered
FAILED sa154_interactive_rendering::ac154_03_block_structure_and_exactly_once
FAILED sa154_interactive_rendering::ac154_multi_line_pretype_in_order
BIN OK /home/ubuntu/.cache/oh-my-moda/ci-bin/batch-20261208-1921/ommd
CI FAIL 48049196722 job=scripts-e2e

失敗包含 baseline 測試（loop、sa012、sa154）與 scripts-e2e、windows-build，無法歸因到 SA-061 或 SEMVER 以外的任務。