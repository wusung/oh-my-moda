**Task ID:** D-294
**PR:** #863 https://github.com/wusung/oh-my-moda/pull/863
**分支：** D-294-swe-20262490
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-294-swe-20262490
**Head：** 39a33706658f8eeb076cd410f3e9bd6c8930cf9b
**標題：** D-294: 工具執行期間排入的一般訊息與工具結果併入同一則 user 請求（FR-308-10）
**開立：** task_pr.py 2026-12-27 07:54:23（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
Task ID: D-294
Branch: D-294-swe-20262490
Worktree: /home/ubuntu/Workspace/oh-my-moda-wt/D-294-swe-20262490
Dispatch: /home/ubuntu/Workspace/oh-my-moda/handoff/D-294-swe-20262490.md

Commits:
32dda8aaf D-294: 修正 mid-turn 訊息測試斷言，改驗證真實工具結果內容（FR-308-10）
e70272091 D-294: 拆分 mid-turn 測試至 tests_d294.rs，修正 module_lint tests.rs 行數超標（FR-308-10）
f5d03b673 D-294: 將 mid-turn 訊息測試移至獨立模組 tests_d294.rs，修正模組路徑與 async_trait import

Changed files:
- crates/oh-my-moda-agent/src/loop_.rs — 新增 #[cfg(test)] mod tests_d294;
- crates/oh-my-moda-agent/src/loop_/tests.rs — 移除 mod tests_d294;，TestTool 改為 pub(super)
- crates/oh-my-moda-agent/src/loop_/tests_d294.rs (new) — test_mid_turn_messages_merged_with_tool_result 與 CapturingMidTurnModel

驗證結果（真實輸出）：
- cargo check -p oh-my-moda-agent --tests：Finished（編譯通過，僅既有警告）
- cargo test -p oh-my-moda-agent --lib loop_::tests_d294：test result: ok. 1 passed; 0 failed
- cargo test -p oh-my-moda-agent --lib：test result: ok. 753 passed; 0 failed; 1 ignored
- python3 -I scripts/py/module_lint.py：MODULE-LINT OK 1105（baseline 不變）

已知既有失敗（非本任務）：d114_git_matrix（D-286），於 PR 說明列出，不修。
TASKPR OPEN
