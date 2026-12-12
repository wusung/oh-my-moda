**Task ID:** FIX-LOOP-TEST-FAILURES-001
**From:** triage
**To:** swe (wD:pM0)
**Background:** 出版 v0.2.0-rc.1 失敗於 cargo test 失敗（8 個測試失敗），經核實為 loop_ 及 interactive 測試失敗，屬既知問題（環境變數警告導致斷言失敗）。為釋放 swe 名額，已預empt swe-1333（SA-016）：備份 WIP diff 至 handoff/backup/FIX-LOOP-TEST-FAILURES-001/swe-1333-wip.diff，並已建立合併單 handoff/SA-016-merge-platform.md 待平台驗證。
**Scope:** 修復 8 個失敗的測試：
- loop_::tests::test_max_iterations_env_override_and_progress_summary
- loop_::tests::test_no_progress_aborts_on_repeated_identical_tool_calls
- loop_::tests::test_no_progress_limit_env_override
- ac200_07_user_mode_keeps_y_n_prompt (d023_interactive_tool_rendering.rs:282)
- sa012_error_max_turns (sa012_output_format.rs:524)
- ac154_01_pretyped_line_echoed_once_and_answered (sa154_interactive_rendering.rs)
- ac154_03_block_structure_and_exactly_once (sa154_interactive_rendering.rs)
- ac154_multi_line_pretype_in_order (sa154_interactive_rendering.rs)
**Steps:** 1. 在 worktree /home/ubuntu/Workspace/oh-my-moda-wt/FIX-LOOP-TEST-FAILURES-001-swe-1344/oh-my-moda 中執行修復。 2. 修復後執行 cargo test --workspace 驗證所有測試通過。 3. 提交變更並建立合併單 handoff/FIX-LOOP-TEST-FAILURES-001-merge-platform.md。 4. 等待平台批次驗證結果。
**Acceptance Criteria:** cargo test --workspace 所有測試通過，並成功建立合併單。