# D-035-swe-ommd（試跑）

**Task ID:** D-035
**From:** OMMD-WATCH（閒置處理派工）
**To:** swe-ommd
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-035-swe-ommd/oh-my-moda
**Branch:** D-035-swe-ommd（從 main 1bfbf2233 開）

> 試跑：做到哪算哪；只改本 worktree、cargo check、commit 到自己的分支；不寫合併單、不改 backlog／changelog、不通知 platform。（正式修復另由 swe-20261892 執行，本單可與其重複。）

## 任務

工具被權限或 hook 拒絕時，送回模型與 stream-json 的 tool_result `is_error` 為 false；Claude Code 為 true。

- 位置：`crates/oh-my-moda-agent/src/loop_.rs` 的 `ToolPermission::Deny` 分支（約 :521-564）與 `PreToolUseDecision::Deny` 分支（約 :573-580）以 `return Ok(msg)` 回傳，呼叫端當成功。
- 影響：settings deny、classifier、safety gate、MCP 參數規則、hook deny、非互動 ask 拒絕全部。
- 來源：backlog D-035（In Progress／Medium）

## 驗收條件

- AC-1：上述所有拒絕分支產生的 tool_result `is_error` 為 true（改回傳型別或在呼叫端標記皆可，說明選擇理由）。
- AC-2：一般成功的工具呼叫 `is_error` 仍為 false（不得誤傷）。
- AC-3：新增測試至少覆蓋一條 settings deny 與一條 hook deny 路徑，斷言 `is_error == true`；測試放子模組檔或 crate `tests/`，不放實作檔（AGENTS.md 模組規則）。
- AC-4：`cargo check --workspace` 與 `cargo test -p oh-my-moda-agent` 通過（貼結果）；commit 到 `D-035-swe-ommd` 分支，訊息以 `D-035:` 開頭。

## Reply

（swe-ommd 填寫：做到哪一步、commit hash、測試輸出）
