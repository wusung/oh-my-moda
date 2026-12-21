**Task ID:** D-077
**PR:** #559 https://github.com/wusung/oh-my-moda/pull/559
**分支：** D-077-swe-20262117
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-077-swe-20262117
**Head：** 6c9cfb8dd6ab5e70651c6e2c679e79ac875c184b
**標題：** 歷史注入保留 assistant 角色（anthropic／moda 路徑，試跑）
**開立：** task_pr.py 2026-12-21 08:07:49（取代合併單：不進 platform 批次；推進器開 review tab 審查，pr-merge.sh 以 gh pr merge 合併）

<!-- task_pr.py：以下為 PR 說明 -->
**Task ID:** D-077
**分支:** D-077-swe-20262117
**Worktree:** /home/ubuntu/Workspace/oh-my-moda-wt/D-077-swe-20262117
**交接單路徑:** /home/ubuntu/Workspace/oh-my-moda-wt/D-077-swe-20262117/handoff/D-077-swe-20262117.md
**git log --oneline main..HEAD:**
6c9cfb8dd D-077: assistant_text 單元測試（試跑）
2a3c47fab D-077: moda 路徑保留歷史訊息角色（試跑）
28bf87ff2 D-077: 歷史注入保留 assistant 角色（anthropic 路徑，試跑）
**改動檔與原因:**
- crates/oh-my-moda-agent/src/history/assistant_text.rs（新）：ASSISTANT_TEXT_PREFIX 哨兵與 mark/strip/plain_role，plain_role 判斷順序為 TRUNCATION → assistant 前綴 → first_with_system → user，讓注入歷史的 assistant 純文字在 OpenAI 格式化時路由為 assistant channel。
- crates/oh-my-moda-agent/src/history/assistant_text/tests.rs（新）：mark/strip 來回一致、strip 一般文字回 None、plain_role 四種情形、to_generation 角色標記斷言。
- crates/oh-my-moda-agent/src/history.rs：註冊 `pub mod assistant_text;`；Assistant 無 tool_calls 時以 `assistant_text::mark(text)` 產生 Generation.text，有 tool_calls 時不變。
- crates/oh-my-moda-agent/src/loop_.rs：format_messages_for_openai else 分支以 `assistant_text::plain_role` 取得 (role, content)，保持 let mut；後續 TOOL_CALL_ID / TOOL_CALL_ERROR 判斷照舊、仍可覆寫成 tool。
- crates/oh-my-moda-model/src/moda/messages.rs（新）：`prompt_messages(prompt)`，非 JSON 陣列/空陣列回單一 user；陣列逐則複製，role == "tool" 移除 is_error，其餘欄位原樣保留。
- crates/oh-my-moda-model/src/moda/messages/tests.rs（新）：plain text、陣列角色順序、tool 訊息移除 is_error 且保留 tool_call_id、[] 與物件皆回單一 user。
- crates/oh-my-moda-model/src/moda.rs：註冊 `mod messages;`；generate 改用 `messages::prompt_messages(prompt)`。
- scripts/module-baseline.json：loop_.rs 基線 1184 → 1180（`--write-baseline`）。
**驗收條件:**
- `--resume`／`-c` 與互動模式第 2 回合起，注入歷史中 assistant 的純文字回覆保留 assistant 角色，不再被送成 user。
- anthropic 路徑：roles 為 user, assistant, user，不併入相鄰 user；請求不含 `\u0000` 哨兵。
- moda 路徑：messages 直接展開為訊息陣列，角色與 tool_call_id 配對保留，不再整串包成單一 user；移除 ommd 內部 is_error 欄位。
- `cargo check -p oh-my-moda-agent --tests` 與 `-p oh-my-moda-model --tests` 均 Finished；`module_lint` OK 503；`loop_.rs` 1180 行（≤1266）；`moda::messages` 5 測試、`history::assistant_text` 8 測試皆通過。

**已合入：** PR #559 84b5ab1c309e63666789b1927b4f4b4e515ad56c（pr_merge.py）

**已合入：** PR #559 84b5ab1c309e63666789b1927b4f4b4e515ad56c（pr_merge.py）
