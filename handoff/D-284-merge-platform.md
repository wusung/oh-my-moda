**Task ID:** D-284
**PR:** #813 https://github.com/wusung/oh-my-moda/pull/813
**分支：** D-284-swe-20262418
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-284-swe-20262418
**Head：** 09245f5df24a140f0e87558bd8a41f56f8e4788f
**標題：** D-284／D-285: 子代理的 worktree 進入不改主 session 目錄，結果冒泡到主 TUI
**開立：** task_pr.py 2026-12-25 15:50:58（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**大量刪除：** 否（僅新增 +65 行，刪除 2 行）

**Task ID：** D-284
**分支：** D-284-swe-20262418
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-284-swe-20262418
**退回來源：** handoff/D-284-verify-fail.md 最後一段「重驗：PR #813 review agent FAIL（head 2556936c5）」（D-285 部分）

## 本次修正（第 6 輪，review agent）
1. **子代理的模型回覆與串流進入主 TUI**：`oh-my-moda-agent/src/loop_/interrupted.rs` 的 `generate_once` 原本只讀 `render_tool_events`，未套 `suppress_spinner`，子代理文字因此經 `live_reply` 印進主回覆區，並更新主進度列。改為 `live = self.tool_events_visible()`，同時作為 `live_reply::begin/observe/end` 與 `stream_status::generate` 的 enabled／record 參數。
2. 新增測試 `loop_::interrupted::tests::{subagent_loop_hides_tool_events_and_reply_stream, interactive_loop_shows_tool_events_and_reply_stream}`（測試放子模組檔 `loop_/interrupted/tests.rs`，因 `loop_/tests.rs` 已在基準上限 970）。
- 筆記：docs/notes/swe/D-284.md 新增 `## 2026-12-25 swe-20262439` 節。

## 範圍判定
退回項目標註 D-284 實作缺陷、內容為 D-285 的子代理顯示；本 PR 標題即為 D-284／D-285 合併，且該回歸由本分支 748663283（D-285）引入，故納入本次修正。

## 本地驗證
- `cargo check --workspace --tests` → Finished（僅既有 warning）
- `cargo test --workspace --no-fail-fast` → 338 個 test result 行，passed=4644、failed=0（exit 0）
- `python3 -I scripts/py/module_lint.py --base main`（worktree 根目錄）→ `MODULE-LINT OK 1032`

## 未做項目（逐條說明）
- `oh-my-moda-agent` 內 `code_conventions/prompt.rs:141` 等仍讀行程目錄的每回合系統提示來源：不在退回檔範圍，需另開任務。（沿用前幾輪說明）
- 驗收 #7a／#7b（`.worktreeinclude` 複製）：屬 SA-189，未在本 PR。（沿用前幾輪說明）

## 本分支提交（`git log --oneline main..HEAD`）
見 PR 紀錄 handoff/D-284-merge-platform.md。

🤖 Generated with [Claude Code](https://claude.com/claude-code)
