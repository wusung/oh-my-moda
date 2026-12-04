**Task ID:** T-002
**From:** coordinator (wD:p12)
**To:** pm
**Assignee:** pm (wD:pW)
**Background:** 使用者需求：「寫一個 proposal 關於 oh my moda，要做一個對標 Claude Code 的 oh my moda」。專案 oh-my-moda 以 Rust 實作 `ommd` CLI，接 moda 模型（OpenAI 相容 /chat/completions）。AGENTS.md 指出近期目標是 self-hosting：讓 ommd 取代各角色 tab 中的 `moda`。
**已知現況（coordinator 已實測，可直接引用）：**
- `cargo build --workspace` 失敗：crates/oh-my-moda-cli/src/main.rs `agent` 未宣告 mut。
- agentic loop 未把工具定義傳給模型（generate(prompt, None)）；工具參數讀 `function.args`，OpenAI 相容格式應為 `function.arguments`（JSON 字串）。
- 訊息未分 role、無 tool_call_id；`--run` 只跑寫死 prompt，無互動 REPL；streaming 未實作；ui/hooks crate 未接入 CLI。
**Scope:** 撰寫 proposal 文件（需求面），不寫 code、不做技術設計細節（技術設計屬 lead）。
**Proposal 必須包含：**
1. 問題陳述與動機（為何要做對標 Claude Code 的 ommd）
2. 目標與非目標（明確列出不做什麼）
3. 目標使用者與使用情境（含本專案多角色 Herdr 工作流的 self-hosting 情境）
4. 功能對標矩陣：Claude Code 核心能力（互動 REPL、工具呼叫 Read/Edit/Write/Bash/Grep/Glob、權限模式、hooks、skills、subagents、MCP、streaming、context 壓縮、session 續接、設定檔）× 優先級（Must/Should/Could/Won't）× 對應里程碑
5. 里程碑：M0 可編譯、M1 工具呼叫可用、M2 互動 REPL（可 self-hosting 取代 moda）、M3 之後擴充；每個里程碑附可量測的驗收標準
6. 風險與相依（模型能力、API 相容性等）
7. 待 lead 決策的開放問題清單
**Acceptance Criteria:**
- 1–7 節皆存在；每個 Must 項目都有可量測的驗收標準。
- 繁體中文（台灣用語）撰寫。
**Artifact Location:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/proposal-oh-my-moda.md
**Reply:** /home/ubuntu/Workspace/oh-my-moda/oh-my-moda/docs/requirements/proposal-oh-my-moda.md
1. 問題陳述與動機：闡述開發對標 Claude Code 的 ommd 的必要性與現有限制。
2. 目標與非目標：明確 ommd 的開發目標及不納入範圍的項目。
3. 目標使用者與使用情境：描述 oh-my-moda 專案成員在 Herdr 工作流中使用 ommd 的場景。
4. 功能對標矩陣：列出 Claude Code 核心能力、優先級、對應里程碑及說明。
5. 里程碑：定義 M0 至 M3 的目標與可量測的驗收標準。
6. 風險與相依：分析模型能力、API 相容性等風險及相依項目。
7. 待 lead 決策的開放問題清單：列出需要 lead 決策的未解決議題。