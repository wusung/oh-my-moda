**Task ID:** D-294
**PR:** #863 https://github.com/wusung/oh-my-moda/pull/863
**分支：** D-294-swe-20262490
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-294-swe-20262490
**Head：** 32dda8aaf311f6570b3e6df856caf5bdd97ff9c3
**標題：** D-294 工具執行期間排入的一般訊息與工具結果併入同一則 user 請求（FR-308-10）
**開立：** task_pr.py 2026-12-27 00:38:18（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-294（defect，Highest，PR 檢查沒過修正）
分支：D-294-swe-20262490
Worktree：/home/ubuntu/Workspace/oh-my-moda-wt/D-294-swe-20262490/oh-my-moda
派工單：/home/ubuntu/Workspace/oh-my-moda/handoff/D-294-swe-20262493.md
驗退紀錄：/home/ubuntu/Workspace/oh-my-moda/handoff/D-294-verify-fail.md
改動檔：
- crates/oh-my-moda-agent/src/loop_/tests.rs：D-294 單元測試 test_mid_turn_messages_merged_with_tool_result 修正。將測試權限模式由 DontAsk 改為 BypassPermissions，避免非唯讀工具 TestTool 被 DontAsk 預設拒絕，使工具能真正執行並回傳工具結果；將斷言從 "permission denied" 改為檢查真實工具結果內容 "Processed: hello"，正確驗證 FR-308-10 工具結果與中斷訊息（m1、m2）併入同一則 user 請求並合併為單一 user 訊息。
- docs/notes/swe/D-294.md：新增本輪修正筆記（退回項目、根因、教訓）。
git log --oneline main..HEAD：
32dda8aaf D-294: 修正 mid-turn 訊息測試斷言，改驗證真實工具結果內容（FR-308-10）
78a2c92f7 fix: D-294 工具執行期間排入的一般訊息與工具結果併入同一則 user 請求（FR-308-10）
驗收條件：
- cargo check --workspace --tests 已通過。
- cargo test -p oh-my-moda-agent --lib：agent lib 測試全綠（含新增 D-294 測試）。
- cargo test --workspace --no-fail-fast：CI 最終判定；本機 agent lib 全綠，CLI/model 整合測試 d089_thinking/d149_prompt_typeahead/d106_default_retry/d115_redirect_key_guard 為與本改動無關的預先存在失敗。
- qa 重跑 tests/acceptance/D-198.sh 的 #11（AC-308-11）與 #14（AC-308-14）：需重驗。
不合併、不直接執行 gh；僅開 task PR，待 merge-guard/CI/review 後由 platform 合併。
🤖 Generated with [Claude Code](https://claude.com/claude-code)
