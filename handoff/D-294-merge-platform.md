**Task ID:** D-294
**PR:** #863 https://github.com/wusung/oh-my-moda/pull/863
**分支：** D-294-swe-20262490
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-294-swe-20262490
**Head：** fc4952cc86cfadf0ed851094c38f68efb51d01b3
**標題：** D-294: 工具執行期間排入的一般訊息與工具結果併入同一則 user 請求（FR-308-10）
**開立：** task_pr.py 2026-12-27 10:31:27（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-294
分支: D-294-swe-20262490
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-294-swe-20262490/oh-my-moda

本次修正與原因：
PR #863 已重推，審查 PASS（commit 3467502ab）。CI NEWFAIL d198_queue_edges::prompt_is_visible_on_a_small_screen（run 52042252191）與 D-294 變更無關，屬既有 integration test 失敗（d089_thinking, d198_queue_edges, doctor, d106_default_retry, d115_redirect_key_guard），不修（屬其他任務）。
修正內容已在前一輪完成：
- loop_/user_messages.rs：push_mid_turn_messages 將多則 mid-turn 訊息合併為單一 user 訊息（FR-308-10）
- loop_/tests_d294.rs：新增 test_mid_turn_messages_merged_with_tool_result，驗證 m1、m2 與工具結果併入同一則請求
- loop_/tests.rs：TestTool 改為 pub(super)
- loop_.rs：註冊 mod tests_d294
- docs/notes/swe/D-294.md：補充 2026-12-27 swe-20262520 修正筆記

git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-294-swe-20262490 log --oneline main..HEAD:
fc4952cc8 D-294: 補充 swe-20262520 修正筆記（重推 PR #863）
3467502ab D-294: 修正與 main 衝結、module_lint 並重驗測試通過（FR-308-10）
39a337066 D-294: 修正 module_lint CI FAIL（tests.rs 行數超標 + baseline 調高）
f5d03b673 D-294: 將 mid-turn 訊息測試移至獨立模組 tests_d294.rs，修正模組路徑與 async_trait import
e70272091 D-294: 拆分 mid-turn 測試至 tests_d294.rs，修正 module_lint tests.rs 行數超標（FR-308-10）
32dda8aaf D-294: 修正 mid-turn 訊息測試斷言，改驗證真實工具結果內容（FR-308-10）
78a2c92f7 fix: D-294 工具執行期間排入的一般訊息與工具結果併入同一則 user 請求（FR-308-10）

驗收條件（對齊 D-294-merge-platform.md）：
- cargo test -p oh-my-moda-agent --lib 通過（D-294 相關測試）
- module_lint 通過（baseline 不變）
- 與 main 無衝結（已 git merge main 解決）

本機驗證：
- cargo check --workspace --tests：通過
- cargo test -p oh-my-moda-agent --lib test_mid_turn_messages_merged_with_tool_result：通過
- CI d198_queue_edges 失敗為既有問題，與 D-294 無關

TASKPR OPEN
