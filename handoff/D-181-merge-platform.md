**Task ID:** D-181
**PR:** #687 https://github.com/wusung/oh-my-moda/pull/687
**分支：** D-181-swe-20262299
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-181-swe-20262299
**Head：** f55441bd0761cb2cce4ef98039e64f1793d1eb34
**標題：** D-181: 過濾助手文字的終端控制字元（含 D-091）
**開立：** task_pr.py 2026-12-23 10:40:32（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-181（含 D-091）
**分支：** D-181-swe-20262299
**Worktree：** /home/ubuntu/Workspace/oh-my-moda-wt/D-181-swe-20262299
**交接單：** /home/ubuntu/Workspace/oh-my-moda/handoff/D-181-swe-20262299.md

## 問題
模型回覆中的終端控制序列會原樣送到終端，可以改標題、清除畫面、寫入剪貼簿（OSC 52）。`/resume`、`/copy` 選單與 ultrareview 的信任錯誤訊息也原樣印出不可信文字；MCP Server message 漏濾 C1（D-091）。

## 改動
- **過濾器：** 新增 `terminal_text.rs`，整段移除 CSI、OSC、DCS 等序列與其他控制字元，序列切在任何位置結果都相同。只在該輸出是終端時作用；導向檔案、JSON、會話紀錄、`/copy` 內容維持原文。
- **套用位置：** 互動回答、工具呼叫前的中間文字、`-p`、recap、背景審查通知、ultrareview 報告、`/goal` 理由、`ommd logs`／`attach`、subagent 輸出。
- **選單與提示：** `/copy` 與信任錯誤訊息用 `prompt_text()`；`/resume` 用新增的 `prompt_line()`，固定一個 session 一行。
- **D-091：** `sanitize_terminal()` 改用 `is_terminal_control()`。
- **工具標頭（PM 追加）：** 隱形與控制字元的寫法與核准提示一致。零寬連接符也會轉換，所以組合 emoji 在標頭會顯示 `\u{200d}`，與核准提示相同。
- **D-180 測試（lead 追加）：** `subagent_prompt_is_safe` 原本把工具名寫成 `agent`，沒有測到 subagent；改用 `Agent`，並斷言模型請求由 subagent 送出。

## 驗收
- OSC 0、OSC 52、清除畫面、CR、BS、C1：互動與 `-p` 在 pty 上各測，終端收不到來自模型的序列。
- 序列切開、導向檔案時位元組不變、中文與 emoji（含零寬連接符）在助手文字中不變。
- 修正前 `d181_terminal_text` 9 例中 8 例失敗；現在 10 例全過（後來加了工具標頭一例）。

## 測試
- 併入 main 後：`cargo check --workspace --tests` 通過；cli 1277 passed、1 failed；agent 705 passed、1 failed（不含 doc test）。兩個失敗是已知偶發（`ac2_ac3_busy_layout_and_typing`、`output_is_unchanged_without_rules`），單獨重跑各 3 次都通過。
- 完整 workspace 測試（併 main 與改工具標頭之前）：2752 passed、0 failed。最新版本的完整測試由 CI 判定。

## 未處理
slash command 輸出（含 ommd 自己的控制序列，不能整段過濾）、錯誤訊息中的端點文字等，列在交接單 Reply。

## Commits
- f55441bd0 Merge branch 'main' into D-181-swe-20262299
- 02428e6cd D-181: 過濾助手文字的終端控制字元（含 D-091）

🤖 Generated with [Claude Code](https://claude.com/claude-code)

**已合入：** PR #687 a89239f4cdcbd34162030286676c1e5cc6d6ae82（pr_merge.py）
