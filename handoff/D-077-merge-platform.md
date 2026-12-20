**Task ID:** D-077
**PR:** #521 https://github.com/wusung/oh-my-moda/pull/521
**分支：** D-077-swe-20262037
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-077-swe-20262037
**Head：** ff0b1b0cd6336febb876f4c567c5434816ecfc31
**標題：** D-077: 歷史注入保留 user／assistant 角色
**開立：** task_pr.py 2026-12-20 22:51:31（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
## 問題
`--resume`／`-c` 與互動模式第 2 回合起，注入歷史中 assistant 的純文字回覆被送成 user：
- `Generation` 沒有角色欄位；`HistoryEntry::to_generation` 把 `Assistant{text, tool_calls=[]}` 轉成與 User 無法區分的 Generation。
- `format_messages_for_openai` 只以 tool_calls 是否為空判斷 assistant，其餘預設 `user`；anthropic `translate_prompt` 再把相鄰 user 併成一則（qa 證據 D-008：messages=1、user×5 text block）。
- moda（`ModaModel`）更嚴重：整串 OpenAI messages JSON 被包成**單一 user 訊息**的 content，角色與 tool_call_id 配對全部遺失。

## 做法與理由
- **哨兵前綴，不改 `Generation` 結構**：既有協定已用 text 前綴區分特殊訊息（`TRUNCATION_MARKER_PREFIX` → system、`\0TOOL_CALL_ID:` → tool）。新增 `ASSISTANT_TEXT_PREFIX`，`to_generation` 對純文字 assistant 加上前綴，`format_messages_for_openai` 經新函式 `plain_role` 剝除並送 `role: "assistant"`。給 `Generation` 加 `role` 欄位需改 72 處 struct literal（多為測試檔），衝突面大；哨兵方案只動 3 個既有檔、各數行。
- 注入路徑只有一條（recorder snapshot → `to_generation` → `loop_.history`，`agent.rs:587-625`），resume 與互動第 2 回合都經過它，一處修正兩情境都生效。
- anthropic `translate_prompt` 已正確處理 `role: "assistant"`，不需改動（函式行數不變）。
- moda：新檔 `moda/messages.rs::prompt_messages` 將 prompt 解析為訊息陣列直接當 `messages`（移除 ommd 內部欄位 `is_error`）；非訊息陣列（一般文字 prompt）維持單一 user 訊息。

## 改動檔
- 新：`crates/oh-my-moda-agent/src/history/messages.rs`（＋`messages/tests.rs`）
- 新：`crates/oh-my-moda-model/src/moda/messages.rs`（＋`messages/tests.rs`）
- 新：`crates/oh-my-moda-agent/tests/d077_history_roles.rs`
- 改：`history.rs`（+6：`pub mod messages;`、純文字 assistant 分支）、`loop_.rs`（-6：改呼叫 `plain_role`）、`moda.rs`（`mod messages;`、改呼叫 `prompt_messages`）
- `scripts/module-baseline.json`：loop_.rs 1266 → 1260

## 測試
整合測試以真的 `AnthropicModel`／`ModaModel` 打 127.0.0.1 stub，檢查送出的 request body（另檢查 body 不含 `\u0000` 哨兵）：
- AC1a `ac1a_resume_plain_text_anthropic`／`ac1a_resume_plain_text_moda`：resume「user→assistant 純文字」後送新 prompt → `user, assistant, user`
- AC1b `ac1b_interactive_second_turn_anthropic`／`ac1b_interactive_second_turn_moda`：同 recorder 第 2 回合 → `user, assistant, user`
- AC2 `ac2_tool_history_anthropic`：`user, assistant(tool_use c1), user(tool_result c1，僅 1 block), assistant(a1), user(q2，僅 1 block)`
- AC2 `ac2_tool_history_moda`：`user, assistant(tool_calls c1), tool(tool_call_id c1), assistant(a1), user(q2)`
- 單元：`history::messages::tests::*`（3）、`moda::messages::tests::*`（3）
- 反證：暫時停用 `to_generation` 修正分支，d077 6 項全部 FAILED；還原後 6 passed。

## cargo 輸出摘要
- `cargo check --workspace --tests`：`Finished dev profile`（無 error）
- `cargo test --workspace --no-fail-fast`：passed 1718、failed 18。18 項失敗（cli `d057_print_permission_mode`×4、`d060_max_tokens`×3、`sa104_background_flow`×1、`sa133_unchecked_action`×5、`sa202`×2、`sa202_interactive_tools`×1；model `d060_max_tokens::f_moda_*`×2）原因皆為 `no model configured`，以 `git archive 60c6d2653` 的 base 原始碼重跑同一組測試**失敗完全相同**，屬既有問題、與本 PR 無關。
- `d077_history_roles`：6 passed。

## module_lint
`MODULE-LINT OK 456`（loop_.rs SHRINK 1266 → 1260，已下修基準；`run`／`run_streaming`／`translate_prompt` 行數未增加）

🤖 Generated with [Claude Code](https://claude.com/claude-code)
