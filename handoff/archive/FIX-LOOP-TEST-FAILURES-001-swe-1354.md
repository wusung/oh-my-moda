**Task ID:** FIX-LOOP-TEST-FAILURES-001
**From:** coordinator（使用者 2026-12-09 授權直接派工：lead 4 次未依「出版阻斷單搶佔 swe 名額」派出本單）
**To:** swe-1354
**Background:** v0.2.0 rc.1 唯一阻斷：release/v0.2.0 上 8 個測試失敗（證據 /home/ubuntu/Workspace/oh-my-moda/docs/coordination/release-last-v0.2.0.log；原單 handoff/FIX-LOOP-TEST-FAILURES-001.md）。前一位 swe（swe-1344）留下未 commit 的半成品（loop_.rs、sa012_output_format.rs、sa154_interactive_rendering.rs），且誤交了沒有 commit 的合併單；半成品已備份 handoff/backup/FIX-LOOP-TEST-FAILURES-001/。搶佔 swe-1353（SA-016 重複實例、context 用滿停擺、工作樹乾淨）。
**分支／worktree（沿用）：** RELEASE-v0.2.0-fix-loop-tests ／ /home/ubuntu/Workspace/oh-my-moda-wt/FIX-LOOP-TEST-FAILURES-001-swe-1341
**失敗測試（release-last-v0.2.0.log）：**
- loop_::tests::test_max_iterations_env_override_and_progress_summary（loop_.rs:2081）
- loop_::tests::test_no_progress_aborts_on_repeated_identical_tool_calls（loop_.rs:2068）
- loop_::tests::test_no_progress_limit_env_override（loop_.rs:2105）
- ac200_07_user_mode_keeps_y_n_prompt（tests/d023_interactive_tool_rendering.rs:282）
- sa012_error_max_turns（tests/sa012_output_format.rs:524）
- ac154_01_pretyped_line_echoed_once_and_answered、ac154_03_block_structure_and_exactly_once、ac154_multi_line_pretype_in_order（tests/sa154_interactive_rendering.rs）
**Steps:**
1. Read /home/ubuntu/Workspace/oh-my-moda/AGENTS.md，回覆 hash 與行數。
2. 在 docs/coordination/release-last-v0.2.0.log 找每個測試的 panic 訊息，判定根因（程式缺陷或測試預期過時）；`git -C /home/ubuntu/Workspace/oh-my-moda-wt/FIX-LOOP-TEST-FAILURES-001-swe-1341 diff` 檢視前任半成品，正確的保留、錯的捨棄。
3. 在 /home/ubuntu/Workspace/oh-my-moda-wt/FIX-LOOP-TEST-FAILURES-001-swe-1341 修正（Edit 前先 Read）。本單是修測試失敗，**允許只跑上列失敗測試**驗證（經 cargo 包裝，同時最多 2 個）：`cd /home/ubuntu/Workspace/oh-my-moda-wt/FIX-LOOP-TEST-FAILURES-001-swe-1341/oh-my-moda && cargo test -p oh-my-moda-agent --lib loop_::tests 2>&1 | tail -15`、`cargo test -p oh-my-moda-cli --test sa012_output_format --test sa154_interactive_rendering --test d023_interactive_tool_rendering 2>&1 | tail -25`。全部通過、`cargo check --workspace` 通過後 `git -C /home/ubuntu/Workspace/oh-my-moda-wt/FIX-LOOP-TEST-FAILURES-001-swe-1341 commit -m "FIX-LOOP-TEST-FAILURES-001: <修正說明>" -- <檔案…>`。
4. 用 Write 重寫 handoff/FIX-LOOP-TEST-FAILURES-001-merge-platform.md（Task ID、分支、worktree、每個測試的根因與修法、上述測試輸出最後幾行、cargo check 最後 5 行、`git -C /home/ubuntu/Workspace/oh-my-moda-wt/FIX-LOOP-TEST-FAILURES-001-swe-1341 log --oneline main..HEAD`）。**沒有 commit 不得交合併單。**
5. 寫完合併單本輪結束：不合併、不移除 worktree、不 prompt platform。
**Notes:** 不要載入其他 skill（例外：專案 skill oh-my-moda-workflow）；卡住超過 30 分鐘或需要裁決時寫 Reply 並 prompt triage（wD:pF8）。
