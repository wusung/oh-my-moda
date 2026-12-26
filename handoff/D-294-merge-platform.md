**Task ID:** D-294
**PR:** #863 https://github.com/wusung/oh-my-moda/pull/863
**分支：** D-294-swe-20262490
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-294-swe-20262490
**Head：** 78a2c92f76e50e130459f3441837b5e1e35e23e1
**標題：** D-294 工具執行期間排入的一般訊息與工具結果併入同一則 user 請求（FR-308-10）
**開立：** task_pr.py 2026-12-26 23:24:15（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-294（defect，Highest）
分支：D-294-swe-20262490
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-294-swe-20262490/oh-my-moda
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-294-swe-20262490.md
改動檔：
- crates/oh-my-moda-agent/src/loop_/user_messages.rs：push_mid_turn_messages 將工具執行期間排入的多則一般訊息合併為單一 user 訊息，與工具結果併入同一則 user 請求（FR-308-10）；不再拆成多則獨立 user 訊息，避免多回合與多列完成摘要。
- crates/oh-my-moda-agent/src/loop_/tests.rs：新增 D-294 單元測試 test_mid_turn_messages_merged_with_tool_result，驗證 m1、m2 與工具結果併入同一則請求且合併為單一 user 訊息。
git log --oneline main..HEAD：
78a2c92f7 fix: D-294 工具執行期間排入的一般訊息與工具結果併入同一則 user 請求（FR-308-10）
驗收條件：
- cargo check --workspace --tests 已通過。
- cargo test -p oh-my-moda-agent --lib：753 passed（含新增 D-294 測試）。
- cargo test --workspace --no-fail-fast：CI 最終判定（本機已跑 agent lib 測試全綠；d114_git_matrix 既知失敗由 D-286 追蹤）。
- qa 重跑 tests/acceptance/D-198.sh 的 #11（AC-308-11）與 #14（AC-308-14）：需重驗。
不合併、不直接執行 gh；僅開 task PR，待 merge-guard/CI/review 後由 platform 合併。
🤖 Generated with [Claude Code](https://claude.com/claude-code)
