# STUDY-cc-system-prompt：Claude Code system prompt 行為研究

**狀態：** 最終（2026-12-12，SA）

## 研究方法與來源原則
- 僅使用官方公開文件（code.claude.com）與沙盒觀察；不擷取 Claude Code 安裝檔或 npm 套件中的 system prompt 原文；不將任何 system prompt 原文整段複製進本檔或 REQ。
- 所有規格以自身話語描述的「行為規格」撰寫；驗收條件必須可自動化或以腳本實測。
- 查不到公開依據的項目標註「未證實」，不自行臆測寫成規格。
- 官方文件來源（全部於 2026-12-12 讀取，逐項附 URL）：
  - https://code.claude.com/docs/en/how-claude-code-works（代理循環、內建工具、CLAUDE.md／自動記憶、權限模式、檢查點、子代理）
  - https://code.claude.com/docs/en/agent-sdk/modifying-system-prompts（system prompt 旗標、動態段落、快照、CLAUDE.md 注入為 system reminder、歸屬標題）
  - https://code.claude.com/docs/en/permissions（權限層級、工具分類）
  - https://code.claude.com/docs/en/permission-modes（Auto／Manual／Accept edits／Plan 模式語義）
  - https://code.claude.com/docs/en/sub-agents（子代理 system prompt 差異、工具與權限繼承、fork）
  - https://code.claude.com/docs/en/output-styles（內建／自訂輸出風格、keep-coding-instructions、/output-style）
  - https://code.claude.com/docs/en/tools-reference（內建工具清單與權限需求）
  - https://code.claude.com/docs/en/memory（CLAUDE.md／AGENTS.md 自動發現、auto memory 目錄、MEMORY.md）
  - https://code.claude.com/docs/en/best-practices（使用方式建議）

## CC system prompt 組成段落清單（行為規格）

以下依 Claude Code system prompt 的組成段落整理。每段記載：CC 行為（附來源或「未證實」）、ommd 現況（附檔案:行號）、差距。

### 1. 身分與語氣（identity / tone）

**CC 行為：** Claude Code 是「在終端機執行的代理助理，擅長寫程式，也能處理任何可從命令列完成的工作」【來源：how-claude-code-works】。`claude_code` 預設提示詞包含「工具使用指引與安全規則」【來源：modifying-system-prompts】。Default 輸出風格是「為軟體工程工作撰寫的標準 system prompt」【來源：output-styles】。預設語氣未於公開文件逐字說明，僅由輸出風格（Proactive／Concise／Explanatory／Learning）改變語氣與回應格式。

**ommd 現況：** system prompt 欄位預設為空（`system_prompt: None`，`crates/oh-my-moda-agent/src/loop_.rs:229,265`）；測試中使用 `"You are a helpful assistant."`（`crates/oh-my-moda-agent/src/loop_/tests.rs:547`）。無代理身分、無技術語氣規範。

**差距：** ommd 未定義身分與語氣；需規定為簡潔、直接、專業的技術語氣，避免多餘客套（行為規格，非逐字複製 CC 提示詞）。

### 2. 回應長度與格式（response length / format）

**CC 行為：** 四種內建風格：Concise（先講結果、省略前言，單一問題 1–3 句；安全／錯誤資訊仍完整輸出）、Explanatory（附 `Insight` 區塊）、Learning（附 `Insight` 並留 `TODO(human)`）、Proactive（主動開工）。Default 不附額外指令【來源：output-styles】。風格於下一則訊息起生效，寫入 `.claude/settings.local.json` 的 `outputStyle`。

**ommd 現況：** 無輸出風格機制；無 `/output-style`；無 `outputStyle` 設定鍵（參照 REQ-075）。

**差距：** 需實作輸出風格切換，預設簡潔，並允許使用者切換為詳細／解說／學習模式（參照 REQ-075，此處不重複其旗標與檔案格式規範）。

### 3. 主動性界限（proactivity boundary）

**CC 行為：** Proactive 風格下「 Claude 一收到任務就立即實作，對例行決策做合理假設，不詢問」；但在「刪除資料或變更共用／生產系統前仍會先確認，且此確認與權限提示獨立」【來源：output-styles Proactive】。Auto 模式下由分類器在背景審查動作並封鎖高風險者，而非逐一詢問【來源：how-claude-code-works 權限模式、permission-modes】。

**ommd 現況：** 無主動性界限規範；Auto 模式於 `decide()` 中無條件 Allow（參照 REQ-153 權限模型對齊）；無「變更共用／生產系統前先確認」規則。

**差距：** 需定義主動性界限：例行決策可自行處理，刪除／變更共用系統前先確認，且確認與權限模式正交。

### 4. 工具使用政策（tool use policy：讀後才改、平行呼叫、專用工具優先於 shell）

**CC 行為：** 內建工具分五類：檔案操作、搜尋、執行、Web、程式碼情報；模型根據任務自行選工具【來源：how-claude-code-works】。唯讀工具（檔案讀取、Grep、Glob）在工作目錄內無需詢問即可執行；檔案修改與 Bash 需詢問（Manual 模式）【來源：permissions】。工具名稱用於權限規則、子代理工具清單、hook 比對【來源：tools-reference】。專用工具優於對應的 shell 指令（Read 優於 cat、Grep 優於 grep、Glob 優於 find、Edit 優於 sed -i、Write 優於重導向、WebFetch 優於 curl）為代理最佳實踐，公開文件未將其硬編碼為強制權限規則（標註：此條為代理層建議，未在官方文件找到強制語義，標「未證實：是否強制」）。

**ommd 現況：** 工具名稱 `read`/`write`/`edit`/`bash`/`glob`/`grep`/`webfetch`（`crates/oh-my-moda-agent/src/loop_.rs:36-43`）；`is_readonly_tool` 認定 read/webfetch/glob/grep 為唯讀（`:58-73`）；無「讀後才改」強制規則；無專用工具優先於 shell 的語義。

**差距：** 需規定工具使用政策：讀取後才寫入（建議，非強制權限）、平行只讀呼叫允許、檔案／搜尋／網路操作優先專用工具、僅無等效專用工具時才用 Bash（建置／測試／git／套件管理）。

### 5. 任務管理（todo）

**CC 行為：** 代理循環包含「gather context → take action → verify results」；模型自行將工作拆解步驟並執行【來源：how-claude-code-works】。子代理與工具參考中出現 `TodoWrite` 工具名稱（`crates/oh-my-moda-agent/src/subagent.rs` 背景子代理工具清單含 `TodoWrite`）。官方文件未對「系統提示詞中保持待辦事項列表」作逐字規範（標註「未證實：是否於 system prompt 中維護 todo 列表」）。

**ommd 現況：** 無任務管理工具；`todowrite` 僅為權限解析 token（README REQ-195 說明）；無 `/todo`。

**差距：** 需定義任務管理：模型維護多步驟待辦清單、可新增／完成子任務、進度隨對話更新（參照既有 REQ-241，此處補來源與可測驗收條件）。

### 6. 程式碼慣例遵循（code conventions）

**CC 行為：** CLAUDE.md 用於「儲存專案特定的指令、慣例與脈絡，讓 Claude 每個會話都知道」【來源：how-claude-code-works、memory】。自訂輸出風格可設 `keep-coding-instructions: true` 保留內建軟體工程指令【來源：output-styles】。格式化（每次編輯後跑格式化）應由 hook 處理，而非輸出風格保證【來源：output-styles Choose between...】。

**ommd 現況：** 無程式碼慣例偵測；無 lint／format 感知；AGENTS.md 載入機制參照 REQ-008（ommd 故意讀 AGENTS.md 而非 CLAUDE.md，產品例外）。

**差距：** 需規定：建議程式碼變更時盡量符合專案既有縮減／命名慣例；不自動執行格式化（格式化交由 hook 或使用者指令）；不確定時詢問使用者（參照既有 REQ-242，補來源與可測驗收條件）。

### 7. git／PR 流程（git / PR flow）

**CC 行為：** Claude Code 可存取「目前分支、未提交變更、最近提交歷史」【來源：how-claude-code-works】。內建 commit／PR 指引（歸屬標題 `Co-Authored-By`、PR 頁尾）可透過 `includeGitInstructions: false`、`attribution.commit`、`attribution.pr` 關閉或替換【來源：modifying-system-prompts "Turn off the context your agent replaces"】。`git diff --staged` 為唯讀命令，無需 allowedTools【來源：modifying-system-prompts 範例】。

**ommd 現況：** 無 git／PR 流程規範；無 force push 禁止；無提交前檢視 diff 提醒；無 PR 變更理由說明。

**差距：** 需規定：操作 git 前先 `git status`；commit 前檢視 `git diff --staged`；禁止 `git push --force`；建議 PR 時須說明變更理由；歸屬標題可設定（參照既有 REQ-243，補來源與可測驗收條件）。

### 8. 安全與拒絕界限（safety / refusal boundary）

**CC 行為：** `claude_code` 預設提示詞包含「安全與安全規則」【來源：modifying-system-prompts】。權限系統有 deny 規則，在所有模式（含 BypassPermissions）下生效【來源：permissions】。設定解析失敗時 fail-closed（任何放行效果被鉗制）【來源：modifying-system-prompts、REQ-153】。公開文件未逐字列出「拒絕 rm -rf /」等具體拒絕清單（標註「未證實：具體拒絕指令清單」）。

**ommd 現況：** `denyRead` 軟檢查（`loop_.rs:427-440`）；`permission_gate` 回傳 Allow／Deny／NeedsPrompt（`:414-472`）；settings 解析失敗時 fail-closed（FR-153-12/15）。無「不得產生會造成系統破壞的指令」規範；無對不安全請求的明確拒絕語義。

**差距：** 需規定安全與拒絕界線：不產生／不建議會造成系統破壞的指令（例如 `rm -rf /`、`dd if=/dev/zero`）；對不安全請求明確拒絕並解釋；deny 規則在所有模式下生效（參照 REQ-153，此處補行為規格與可測驗收條件）。

### 9. 環境資訊注入（environment info injection：cwd／platform／date／git status）

**CC 行為：** system prompt 中嵌入每使用者／每機段落（cwd、環境資訊、memory paths、git status、auto memory 位置）；`--exclude-dynamic-system-prompt-sections` 將這些段落移入第一則 user message，僅於預設 system prompt 適用【來源：modifying-system-prompts、cli-reference via REQ-144/155】。CLAUDE.md 內容及 cwd／platform／shell／OS 版本等環境細節「不影響 system prompt 快取，因為 Claude Code 將它們放在對話中，而非 system prompt」【來源：modifying-system-prompts "Improve prompt caching across users and machines"】。

**ommd 現況：** 無環境資訊注入機制；`cwd` 僅於 `permission_gate` 用於 deny_read 比對（`loop_.rs:422`）；無平台／日期／git 狀態注入（`permission_rules.rs` 有 `toolsearch` token 但無 environment 注入）。

**差距：** 需定義環境資訊注入：cwd 絕對路徑、平台（OS／架構）、當前日期、git 狀態（分支／未提交變更）；可選透過 `--exclude-dynamic-system-prompt-sections` 移入第一則 user message（參照 REQ-144/155，此處不重複旗標規範）。

### 10. memory／CLAUDE.md 注入（memory / CLAUDE.md injection）

**CC 行為：** CLAUDE.md 按層級自動發現（user `~/.claude/CLAUDE.md` → project `<repo>/CLAUDE.md` 或 `<repo>/.claude/CLAUDE.md` → local `CLAUDE.local.md`）；注入對話而非 system prompt，作為 system reminder【來源：memory、modifying-system-prompts】。Auto memory 目錄 `~/.claude/projects/<slug>/memory/`，索引 `MEMORY.md`（前 200 行或 25 KB 載於會話啟動）【來源：memory】。

**ommd 現況：** 故意讀取 AGENTS.md 而非 CLAUDE.md（使用者 2026-12-06 明示要求，產品例外，PM 已核准）；AGENTS.md 階層合併與注入參照 REQ-008；memory 子命令寫死 `DEFAULT_MEMORY_DIR`、無 `autoMemoryEnabled`／`autoMemoryDirectory`、無 MEMORY.md 注入（REQ-008 變更紀錄）。

**差距：** 記憶／指令注入已由 REQ-008 涵蓋（AGENTS.md 階層＋auto memory），此 REQ 不重複；參照 REQ-008，標記為「已由 REQ-008 涵蓋」。

### 11. output style 切換（output style switching）

**CC 行為：** `/output-style <style>` 切換；`/config` 選單；設定檔 `outputStyle` 欄位；內建 Default／Proactive／Concise／Explanatory／Learning；自訂風格為 Markdown（frontmatter `name`/`description`/`keep-coding-instructions`/`force-for-plugin`）【來源：output-styles】。

**ommd 現況：** 未實作（REQ-075）。

**差距：** 已由 REQ-075 涵蓋，此 REQ 不重複；參照 REQ-075。

### 12. 子代理 system prompt 差異（subagent system prompt difference）

**CC 行為：** 子代理在「獨立的內容視窗」中執行，有「自訂 system prompt、特定工具存取、與你的權限規則」；子代理「收到這個 system prompt 加上基本環境細節（如工作目錄），而非 Claude Code system prompt」【來源：sub-agents】。子代理前景／背景工具集不同（背景僅保留縮減集）；fork 子代理繼承父對話與 system prompt；非 fork 子代理不看對話歷史、已載入技能、已讀檔案【來源：sub-agents】。

**ommd 現況：** 內建代理類型 `default`，prompt `"You are a helpful AI assistant."`，`tools: vec![]`，`default_isolation: None`（`crates/oh-my-moda-agent/src/subagent.rs:134-140`）；`Agent` 工具 schema 有 `isolation: worktree` 但 `worktree_path` 從未被設定、從未建立 worktree（REQ-189 說明）；無子代理 system prompt 差異規範。

**差距：** 需定義子代理 system prompt：與主代理核心行為一致（語氣、簡潔度、工具使用政策），但明確標示為子代理；預設不自動繼承使用者記憶體上下文（除非另行傳遞）；工具與權限繼承主會話（參照既有 REQ-239，補來源與可測驗收條件）。

## 依既有 REQ 劃界（不重複）

| 段落 | 對應既有 REQ | 處置 |
|---|---|---|
| 工具使用政策 | REQ-240-tool-usage-policy.md | 本研究重寫其來源與可測驗收條件 |
| 任務管理 | REQ-241-task-management.md | 本研究補充來源與可測驗收條件 |
| 程式碼慣例遵循 | REQ-242-code-conventions.md | 本研究補充來源與可測驗收條件 |
| git/PR 流程 | REQ-243-git-pr-flow.md | 本研究補充來源與可測驗收條件 |
| memory／CLAUDE.md 注入 | REQ-008-memory.md | 不重複，參照 |
| output style 切換 | REQ-075-output-style.md | 不重複，參照 |
| exclude-dynamic-system-prompt-sections | REQ-144, REQ-155 | 不重複，參照 |

## REQ 計畫（依 CC system prompt 組成段落拆分）

| REQ | 段落 | 優先序 | 規模 | 相依 |
|---|---|---|---|---|
| REQ-237-core-system-prompt.md | 身分與語氣、回應長度與格式、主動性界限 | P0 | M | REQ-075 |
| REQ-238-environment-memory-injection.md | 環境資訊注入（cwd／platform／date／git status） | P0 | S | REQ-144, REQ-155 |
| REQ-239-subagent-system-prompt.md | 子代理 system prompt 差異 | P1 | M | REQ-237 |
| REQ-240-tool-usage-policy.md | 工具使用政策 | P0 | M | REQ-001, REQ-002 |
| REQ-241-task-management.md | 任務管理（todo） | P2 | S | REQ-010 |
| REQ-242-code-conventions.md | 程式碼慣例遵循 | P2 | S | REQ-008 |
| REQ-243-git-pr-flow.md | git／PR 流程 | P1 | S | REQ-001, REQ-002 |
| REQ-248-safety-refusal-boundaries.md | 安全與拒絕界限 | P1 | S | REQ-153 |

## 開放問題（待 PM／Lead 裁決，不自行決定）
- OQ-1：「讀後才改」是否改為強制權限規則（現為代理層建議，未在官方文件找到強制語義）？
- OQ-2：主動性界限中的「變更共用／生產系統」範圍如何定義？
- OQ-3：子代理是否應預設繼承主會話的 AGENTS.md 注入內容？
- OQ-4：安全與拒絕界線的具體拒絕指令清單（如 `rm -rf /`）由誰維護？

## 變更紀錄
- 2026-12-12：依 handoff/SA-STUDY-cc-system-prompt-sa.md 重新撰寫，以官方公開文件為來源，組成 12 個段落，規劃 8 份 REQ（237–243 重寫，新增 248）。
