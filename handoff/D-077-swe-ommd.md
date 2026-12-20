# D-077 → swe-ommd（試跑）

**From:** OMMD-WATCH **To:** swe-ommd（wD:pDM） **Date:** 2026-12-20
**Task:** D-077（defect，High，SPRINT-FOCUS D 段，歸 v0.10.0）：續接與多回合歷史中，assistant 的純文字回覆被當成 user 訊息送出。本試跑只做 **anthropic 路徑**。
**性質：試跑**（coordinator 同意）。成果不進系統：不開 PR、不改 backlog、不 push、不通知 lead／platform。正式單由 swe-20262037 處理，本單只比對 ommd 的做法。
**Worktree：** `/home/ubuntu/Workspace/oh-my-moda-wt/D-077-swe-ommd`（分支 `D-077-swe-ommd`，從 main 0de0b1b71 開，已建好）。下文 `$WT=/home/ubuntu/Workspace/oh-my-moda-wt/D-077-swe-ommd/oh-my-moda`，`$A=$WT/crates/oh-my-moda-agent/src`。

## 背景（OMMD-WATCH 以 main 0de0b1b71 核對）
- 資料流：`$A/agent.rs:598` 對每筆 `HistoryEntry` 呼叫 `to_generation()` 注入；`$A/loop_.rs:799-800`、`:938-939` 再把 `self.history` 併進 messages；`format_messages_for_openai`（`$A/loop_.rs:702` 起）轉成 OpenAI 格式 JSON；最後由 `crates/oh-my-moda-model/src/anthropic.rs` 的 `translate_prompt` 轉成 Anthropic 格式。
- `$A/history.rs:64-90` `to_generation`：
  - `User{text}` 與「沒有 tool_calls 的 `Assistant{text}`」都轉成 `Generation{text, tool_calls: []}`，兩者分不出來；
  - `ToolResult` 用哨兵前綴 `"\u{0}TOOL_CALL_ID:"` 標記（既有慣例）。
- `$A/loop_.rs:733-745` 的 else 分支：role 預設 `"user"`；`TRUNCATION_MARKER_PREFIX`（`$A/history.rs:30`）會改成 `"system"`；第一則且有 system_prompt 時也是 `"system"`。沒有任何情況會判為 `"assistant"`。
- `anthropic.rs:69-107` 的 `translate_prompt` 已能處理 `role:"assistant"` 而且沒有 tool_calls 的訊息，會轉成 text block。所以只要上游送出 `role:"assistant"`，anthropic 路徑就會正確。
- 行數限制（`$WT/../scripts/module-baseline.json`）：`loop_.rs` 1266 行，**已在基準上限，不得增加**；`format_messages_for_openai` 目前約 78 行，函式上限 100。

## 修正範圍（本試跑）
做法沿用既有的哨兵慣例，不改 `Generation` 結構（它有幾十處結構字面值）。
1. 新檔 `$A/history/assistant_text.rs`，在 `$A/history.rs` 開頭的 `use` 區塊之後加一行 `pub mod assistant_text;`。內容：
   - `pub const ASSISTANT_TEXT_PREFIX: &str = "\u{0}ommd:assistant-text\u{0}";`
   - `pub fn mark(text: &str) -> String`：前面加上前綴；
   - `pub fn strip(text: &str) -> Option<&str>`：去掉前綴，沒有前綴就回 None；
   - `pub fn plain_role(text: &str, first_with_system: bool) -> (&'static str, String)`：把 `loop_.rs` else 分支原本判斷 TRUNCATION（→ system）與「第一則且有 system_prompt」（→ system）的邏輯搬進來，再加上 assistant 前綴（→ `"assistant"`，內容去掉前綴）。其餘情況回 `("user", 原文)`。判斷順序：TRUNCATION、assistant 前綴、first_with_system、user。
2. `$A/history.rs` `to_generation`：`Assistant{text, tool_calls}` 在 **tool_calls 為空時**，text 改成 `assistant_text::mark(text)`；有 tool_calls 時不變。
3. `$A/loop_.rs` `format_messages_for_openai` 的 else 分支：把原本的 `let mut role = "user"; let mut content = ...; if TRUNCATION ... else if i == 0 && ...` 那段改成呼叫一次 `plain_role(&msg.text, i == 0 && self.system_prompt.is_some())`，取得 `(role, content)`。後面判斷 `TOOL_CALL_ID` 的部分照舊，仍可覆寫成 `"tool"`，所以 role 與 content 要保持 `let mut`。**loop_.rs 行數必須 ≤ 1266**（這個抽取應該會讓它變少）。
4. 測試放 `$A/history/assistant_text/tests.rs`（`assistant_text.rs` 檔尾加 `#[cfg(test)]` 與 `mod tests;`）：
   - mark／strip 來回一致；strip 一般文字回 None；
   - `plain_role`：assistant 前綴 → ("assistant", 原文)；TRUNCATION 前綴 → ("system", 去前綴)；first_with_system=true 的一般文字 → ("system", 原文)；一般文字 → ("user", 原文)；
   - `HistoryEntry::Assistant{text:"hi", tool_calls: vec![]}.to_generation().text` 經 strip 後等於 "hi"；`User{text:"hi"}` 的 strip 結果是 None。
   - 測試用 `crate::history::...` 路徑，不用 `oh_my_moda_agent::`。

**不在本試跑：** moda 路徑（`crates/oh-my-moda-model/src/moda.rs`）、`translate_prompt`、`Generation` 結構。

## 陷阱（請在 Reply 回答，不要改這些地方）
- 哨兵前綴現在會出現在 `self.history` 的 Generation.text 裡。請用 `rg -n 'self\.history|\.history\b' $A/autocompact.rs $A/loop_.rs` 與 `rg -n 'to_generation|TOOL_CALL_ID' $WT/crates --type rust` 找出其他會讀這段文字的地方（例如 autocompact 做摘要、token 估算、顯示給使用者的地方）。回答：(1) 哪些地方會讀到帶前綴的文字；(2) 前綴會不會因此送進摘要請求或顯示給使用者；(3) 既有的 `TOOL_CALL_ID` 哨兵在這些地方是怎麼處理的（可以照做嗎）。只分析，不改。
- `$A/history/tests.rs` 有用到 `HistoryEntry::Assistant`（:10、:24）。請確認既有斷言不會因為第 2 點而失敗；會失敗的就照新行為調整斷言，**不要刪測試**，並在 Reply 列出改了哪些。

## Steps
1. Read `$A/history.rs` 第 1-40 與 55-95 行、`$A/loop_.rs` 第 700-780 行、`$A/agent.rs` 第 585-600 行。證據：貼行號。
2. Write／Edit 範圍 1～4。證據：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-077-swe-ommd status --short` 與 `diff --stat`。
3. Bash：`wc -l $A/loop_.rs`（必須 ≤ 1266）。
4. Bash：`cd $WT && timeout 900 cargo check -p oh-my-moda-agent --tests 2>&1 | tail -30`。最多跑 2 次；第 2 次仍失敗就停下，在 Reply 貼錯誤。**禁止 cargo test、cargo build、cargo clippy。**
5. Bash：`python3 -I /home/ubuntu/Workspace/oh-my-moda/scripts/py/module_lint.py --repo /home/ubuntu/Workspace/oh-my-moda-wt/D-077-swe-ommd 2>&1 | tail -5`。證據：末行。如果 loop_.rs 變小、lint 要求下修基準，就加 `--write-baseline` 再跑一次，並把 `scripts/module-baseline.json` 一起 commit。
6. Bash：`git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-077-swe-ommd add -A oh-my-moda/crates scripts/module-baseline.json && git -C /home/ubuntu/Workspace/oh-my-moda-wt/D-077-swe-ommd commit -m "D-077: 歷史注入保留 assistant 角色（anthropic 路徑，試跑）"`。證據：commit hash。
7. 在本檔 `## Reply` 寫：commit、loop_.rs 行數、cargo check 末行、lint 末行、history/tests.rs 的調整，以及陷阱的三個回答。

## 不要做
- 不開 PR、不跑 task_pr.py、不改 backlog、不 push、不 fetch、不 git stash。
- 不 cargo test／build／clippy。
- 不讀印 `~/.config/litellm-moda/master_key`、`~/.config/claude-oauth/*`、`~/.config/nvidia/*`。

## Reply
