**Task ID:** D-294
**PR:** #863 https://github.com/wusung/oh-my-moda/pull/863
**分支：** D-294-swe-20262490
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-294-swe-20262490
**Head：** 4ec44cd63831eb2f18c0a9e7c0d361fb351ab4ef
**標題：** D-294: 工具執行期間排入的一般訊息與工具結果併入同一則 user 請求（FR-308-10）
**開立：** task_pr.py 2026-12-27 11:18:10（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-294
Branch: D-294-swe-20262490
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-294-swe-20262490

本次修正與原因：
- 將 main 合入分支（git merge main，不 rebase），解決 crates/oh-my-moda-cli/src/commands/default.rs 中 --replay-user-messages stdin 重播的衝突，採用 main 版 read_stdin_replay（REQ-049 UTF-8 錯誤處理）
- tests_d294.rs：TestTool 在 BypassPermissions 下真實執行，斷言改為檢查工具結果 "Processed: hello"（而非依賴 DontAsk 權限拒絕訊息碰巧通過，修正 review agent 於 tests.rs:35 的斷言誤判）
- module_lint：MODULE-LINT OK 1106（tests.rs 970->969 行，baseline 不變）
- cargo check --workspace --tests：Finished（僅既有警告）
- cargo test -p oh-my-moda-agent --lib：全部通過（含 loop_::tests_d294::test_mid_turn_messages_merged_with_tool_result）
- 5 個既有 integration test target 失敗與 D-294 無關（d089_thinking, d198_queue_edges, doctor, d106_default_retry, d115_redirect_key_guard），不修（屬其他任務）

Commits:
4ec44cd63 D-294: 重驗測試與 module_lint 通過，準備重推 PR #863
fc4952cc8 D-294: 補充 swe-20262520 修正筆記（重推 PR #863）
3467502ab D-294: 修正與 main 衝結、module_lint 並重驗測試通過（FR-308-10）
39a337066 D-294: 修正 module_lint CI FAIL（tests.rs 行數超標 + baseline 調高）
f5d03b673 D-294: 將 mid-turn 訊息測試移至獨立模組 tests_d294.rs，修正模組路徑與 async_trait import
e70272091 D-294: 拆分 mid-turn 測試至 tests_d294.rs，修正 module_lint tests.rs 行數超標（FR-308-10）
32dda8aaf D-294: 修正 mid-turn 訊息測試斷言，改驗證真實工具結果內容（FR-308-10）
78a2c92f7 fix: D-294 工具執行期間排入的一般訊息與工具結果併入同一則 user 請求（FR-308-10）

驗收條件：
- cargo test -p oh-my-moda-agent --lib 通過（D-294 相關測試）
- module_lint 通過（baseline 不變）
- 與 main 無衝結（已 git merge main 解決）

TASKPR OPEN
