**失敗項目：** CI 測試失敗（無法歸因到單一任務）
**真實輸出：**
RUN 48195573203 commit=b012790c02c7748831ae65cc1ffb7444f29bbf29 branch=batch-20261209-0711
JOB runner-check success
JOB build-test failure
JOB deps success
JOB windows-build failure
JOB scripts-e2e success
JOB lint success
FAILED boot3_hooks::a4_real_git_guard_blocks_git_stash
FAILED oh_my_moda_agent::loop_::tests::test_max_iterations_env_override_and_progress_summary
FAILED sa012_output_format::sa012_error_max_turns
FAILED sa154_interactive_rendering::ac154_01_pretyped_line_echoed_once_and_answered
FAILED sa154_interactive_rendering::ac154_03_block_structure_and_exactly_once
FAILED sa154_interactive_rendering::ac154_multi_line_pretype_in_order
BIN OK /tmp/ci-bin/ommd
BASE 48153307306 failed=0
CI NEWFAIL 6 boot3_hooks::a4_real_git_guard_blocks_git_stash,oh_my_moda_agent::loop_::tests::test_max_iterations_env_override_and_progress_summary,sa012_output_format::sa012_error_max_turns,sa154_interactive_rendering::ac154_01_pretyped_line_echoed_once_and_answered,sa154_interactive_rendering::ac154_03_block_structure_and_exactly_once,sa154_interactive_rendering::ac154_multi_line_pretype_in_order run=48195573203 base=48153307306
**建議修正點：** 請調查這些失敗是否為既有問題或環境問題。由於所有任務已被排除，這些失敗不應由本批次引入。
