CI 結果顯示失敗，無法歸因到單一任務：
RUN 48052945204 commit=c9e3c81d3be9dbda7ab68da92c2e52edeb558af5 branch=batch-20261208-1944
JOB runner-check success
JOB lint success
JOB build-test failure
JOB windows-build failure
JOB deps success
JOB scripts-e2e failure
FAILED boot3_hooks::a4_real_git_guard_blocks_git_stash
FAILED oh_my_moda_agent::loop_::tests::test_max_iterations_env_override_and_progress_summary
FAILED sa012_output_format::sa012_error_max_turns
FAILED sa154_interactive_rendering::ac154_01_pretyped_line_echoed_once_and_answered
FAILED sa154_interactive_rendering::ac154_03_block_structure_and_exactly_once
FAILED sa154_interactive_rendering::ac154_multi_line_pretype_in_order

失敗包含 baseline 測試（loop、sa012、sa154）與 build-test、windows-build、scripts-e2e，無法歸因到 SA-061、SEMVER、SA-062 以外的任務。